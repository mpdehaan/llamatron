// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The MIDI files llamatron writes, byte for
//! byte as the mido library writes them: events at ticks, 480 to a quarter note, sorted by tick and then kind, each track's
//! messages with the gaps between them as delta times, running status kept between channel messages.
//!
//! The clip tree writes a file per clip; the song is one file of type 1, a tempo track and a track per unmuted track, its
//! scenes laid end to end; the stems are a file per unmuted track, each the song's length; the General MIDI file is the song
//! with each track on a channel of its own and a program change giving it its instrument's sound.

use llamatron_engine::clip::FinishedClip;
use llamatron_engine::error::Rendered;
use llamatron_engine::realizer::grid::{ExportedScene, ExportedSong, ExportedTrack};
use llamatron_engine::song_events::{
    clip_events, conductor_events, file_row_starts, tempo_event, tempos_in, ticks,
    time_signature_event, track_events, Keyswitches, SongEvent, SongEventKind, TICKS_PER_BEAT,
};
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_midi::{midi_file, DRUM_CHANNEL, MELODIC_CHANNELS, PAN_CONTROL, PROGRAM_CHANGE};
use llamatron_model::constants::characters;
use llamatron_model::file::constants::file_format;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::export_kinds;

const SINGLE_TRACK_FILE: u16 = 0;
const MULTI_TRACK_FILE: u16 = 1;
/// The velocity mido gives a note off that names none.
const NOTE_OFF_VELOCITY: u8 = 64;
/// Latin-1's end, past which a character is written as a question mark.
const LATIN1_END: u32 = 256;
const MIDI_CLOCKS_PER_WHOLE_NOTE: i128 = 96;
const THIRTY_SECONDS_PER_QUARTER_NOTE: u8 = 8;

/// Text as a MIDI file holds it, latin-1, a character it hasn't a question mark.
fn midi_text(text: &str) -> Vec<u8> {
    text.chars()
        .map(
            |character| {
                if (character as u32) < LATIN1_END {
                    character as u32 as u8
                } else {
                    b'?'
                }
            },
        )
        .collect()
}

/// A name with the characters a file name can't safely hold, whitespace and slashes, replaced by underscores.
pub(crate) fn safe_file_name(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_whitespace() || character == '/' || character == '\\' {
                characters::WORD_JOINER
            } else {
                character
            }
        })
        .collect()
}

fn variable_int(mut value: u64) -> Vec<u8> {
    let mut bytes = vec![(value & midi_file::DATA_MASK) as u8];
    value >>= midi_file::DATA_BITS;
    while value > 0 {
        bytes.push(((value & midi_file::DATA_MASK) as u8) | midi_file::MORE_BYTES);
        value >>= midi_file::DATA_BITS;
    }
    bytes.reverse();
    bytes
}

/// One track's messages: its name, a program change where it has one, its events in order, and its end.
struct MidiFileTrack {
    bytes: Vec<u8>,
    running_status: Option<u8>,
}

impl MidiFileTrack {
    fn new(name: &str) -> MidiFileTrack {
        let mut track = MidiFileTrack { bytes: Vec::new(), running_status: None };
        let text = midi_text(name);
        let mut data = vec![midi_file::META, midi_file::TRACK_NAME];
        data.extend(variable_int(text.len() as u64));
        data.extend(text);
        track.meta(0, &data);
        track
    }

    fn meta(&mut self, delay: i128, data: &[u8]) {
        self.bytes.extend(variable_int(delay as u64));
        self.bytes.extend(data);
        self.running_status = None;
    }

    fn channel(&mut self, delay: i128, data: &[u8]) {
        self.bytes.extend(variable_int(delay as u64));
        if self.running_status == Some(data[0]) {
            self.bytes.extend(&data[1..]);
        } else {
            self.bytes.extend(data);
        }
        self.running_status = Some(data[0]);
    }

    fn event(&mut self, event: &SongEvent, delay: i128, channel: u8) {
        match event.kind {
            SongEventKind::TimeSignature => {
                let signature =
                    TimeSignature::new(event.number, event.value).unwrap_or(TimeSignature::COMMON);
                let clocks = (signature.beat_length() * Rational::whole(MIDI_CLOCKS_PER_WHOLE_NOTE))
                    .floor() as u8;
                let denominator = (signature.unit() as u32).trailing_zeros() as u8;
                self.meta(
                    delay,
                    &[
                        midi_file::META,
                        midi_file::TIME_SIGNATURE,
                        midi_file::TIME_SIGNATURE_LENGTH,
                        signature.beats() as u8,
                        denominator,
                        clocks,
                        THIRTY_SECONDS_PER_QUARTER_NOTE,
                    ],
                );
            }
            SongEventKind::SetTempo => {
                let [_, high, middle, low] = (event.value as u32).to_be_bytes();
                self.meta(
                    delay,
                    &[
                        midi_file::META,
                        midi_file::SET_TEMPO,
                        midi_file::SET_TEMPO_LENGTH,
                        high,
                        middle,
                        low,
                    ],
                );
            }
            SongEventKind::NoteOff => self.channel(
                delay,
                &[llamatron_midi::NOTE_OFF | channel, event.number as u8, NOTE_OFF_VELOCITY],
            ),
            SongEventKind::ControlChange => self.channel(
                delay,
                &[llamatron_midi::CONTROL_CHANGE | channel, event.number as u8, event.value as u8],
            ),
            SongEventKind::KeyswitchOn | SongEventKind::NoteOn => self.channel(
                delay,
                &[llamatron_midi::NOTE_ON | channel, event.number as u8, event.value as u8],
            ),
        }
    }

    /// A track named name, playing events in order on its opening's channel and ending at a tick, its opening sent
    /// first.
    fn of(name: &str, mut events: Vec<SongEvent>, end: i128, opening: TrackPreamble) -> Vec<u8> {
        let channel = opening.channel;
        let mut track = MidiFileTrack::new(name);
        if let Some(program) = opening.program {
            track.channel(0, &[PROGRAM_CHANGE | channel, program]);
        }
        if let Some(pan) = opening.pan {
            track.channel(0, &[llamatron_midi::CONTROL_CHANGE | channel, PAN_CONTROL, pan]);
        }
        events.sort();
        let mut now = 0;
        for event in &events {
            track.event(event, event.tick - now, channel);
            now = event.tick;
        }
        track.meta(
            end - now,
            &[midi_file::META, midi_file::END_OF_TRACK, midi_file::END_OF_TRACK_LENGTH],
        );
        track.bytes
    }
}

/// The channel a track plays on, and what it sends there before its events: the program change giving it its sound,
/// and the pan CC placing it, each where set.
#[derive(Clone, Copy, Default)]
struct TrackPreamble {
    channel: u8,
    program: Option<u8>,
    pan: Option<u8>,
}

/// A MIDI file of a type, its tracks' bytes each a chunk.
fn midi_file(format: u16, tracks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut bytes = midi_file::HEADER_CHUNK.to_vec();
    bytes.extend(midi_file::HEADER_LENGTH.to_be_bytes());
    bytes.extend(format.to_be_bytes());
    bytes.extend((tracks.len() as u16).to_be_bytes());
    bytes.extend((TICKS_PER_BEAT as u16).to_be_bytes());
    for track in tracks {
        bytes.extend(midi_file::TRACK_CHUNK);
        bytes.extend((track.len() as u32).to_be_bytes());
        bytes.extend(track);
    }
    bytes
}

/// A file's name and its bytes.
pub(crate) type MidiExport = (String, Vec<u8>);

/// A scene's or a track's part of a clip file's name: its kind's letter and its number from 1, then its name where it
/// has one.
fn file_name_part(kind: &str, number: usize, named: &str) -> String {
    let numbered = format!("{kind}_{:03}", number + 1);
    if named.is_empty() {
        return numbered;
    }
    format!("{numbered}-{}", safe_file_name(named))
}

/// One clip as a file of its own: its time signature, its row's tempos while it lasts, then its notes, keyswitch
/// notes and CC values.
fn clip_file(
    grid: &ExportedSong,
    row: &ExportedScene,
    clip: &FinishedClip,
    filename: String,
) -> Rendered<MidiExport> {
    let (_, clip_length) = timed_events(clip, clip.scale.as_ref())?;
    let signature = clip.time_signature.unwrap_or(grid.time_signature);
    let mut events = vec![time_signature_event(0, &signature)];
    for (time, tempo) in tempos_in(grid, row) {
        if time == Rational::ZERO || time < clip_length {
            events.push(tempo_event(ticks(time), tempo));
        }
    }
    events.extend(clip_events(clip, 0, Keyswitches::Written)?);
    let track = MidiFileTrack::of(
        filename.trim_end_matches(".mid"),
        events,
        ticks(clip_length),
        TrackPreamble::default(),
    );
    let file = midi_file(SINGLE_TRACK_FILE, vec![track]);
    Ok((filename, file))
}

/// A file per clip, named after the song and the clip's scene and track, numbered from 1.
pub fn clip_tree(grid: &ExportedSong, name: &str) -> Rendered<Vec<MidiExport>> {
    let mut files = Vec::new();
    for (row_number, row) in grid.rows.iter().enumerate() {
        for (track_number, column) in grid.columns.iter().enumerate() {
            let Some(clip) = row.clip_of(column.id) else {
                continue;
            };
            let filename = named(
                crate::constants::name_templates::MIDI_CLIP_FILE,
                &[
                    (fill::NAME, (name).to_string().into()),
                    (fill::SCENE, (file_name_part(export_kinds::S, row_number, &row.name)).into()),
                    (
                        fill::TRACK,
                        (file_name_part(
                            file_format::GateModifier::TRIPLET,
                            track_number,
                            &column.name,
                        ))
                        .into(),
                    ),
                ],
            );
            files.push(clip_file(grid, row, clip, filename)?);
        }
    }
    Ok(files)
}

fn sounding(grid: &ExportedSong) -> Vec<&ExportedTrack> {
    grid.columns.iter().filter(|column| !column.mute).collect()
}

/// Which file of the whole song is written: the plain one, every track on one channel with nothing chosen for it,
/// or the General MIDI one, which gives each track a channel, a sound and a pan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SongFileKind {
    Plain,
    GeneralMidi,
}

/// The whole song as one file of type 1: the tempo track named after the song, then a track per unmuted track; with
/// general_midi, each track on a channel of its own, drums on channel 10, and a program change giving it its sound.
/// A scene with no clips lasts a bar.
pub fn song_file(grid: &ExportedSong, name: &str, kind: SongFileKind) -> Rendered<MidiExport> {
    song_file_of(grid, name, kind, &|_| true)
}

/// The whole song as song_file writes it, with only the unmuted tracks kept, as the WAV export keeps those that play
/// through FluidSynth, the channels given among them alone.
pub(crate) fn song_file_of(
    grid: &ExportedSong,
    name: &str,
    kind: SongFileKind,
    kept: &dyn Fn(&ExportedTrack) -> bool,
) -> Rendered<MidiExport> {
    let general_midi = kind == SongFileKind::GeneralMidi;
    let keyswitches = match kind {
        SongFileKind::Plain => Keyswitches::Written,
        SongFileKind::GeneralMidi => Keyswitches::Unset,
    };
    let starts = file_row_starts(grid)?;
    let end = ticks(starts[starts.len() - 1]);
    let mut tracks = vec![MidiFileTrack::of(
        name,
        conductor_events(grid, &starts),
        end,
        TrackPreamble::default(),
    )];
    let mut melodic = 0;
    for column in sounding(grid) {
        if !kept(column) {
            continue;
        }
        // A General MIDI file places each track where its instrument's Pan says, drums included.
        let pan = if general_midi { column.pan.map(|pan| pan as u8) } else { None };
        let (channel, program) = if !general_midi {
            (0, None)
        } else if column.drum {
            (DRUM_CHANNEL, None)
        } else {
            let channel = MELODIC_CHANNELS[melodic % MELODIC_CHANNELS.len()];
            melodic += 1;
            (channel, column.gm_sound.map(|sound| (sound - 1) as u8))
        };
        let opening = TrackPreamble { channel, program, pan };
        let events = track_events(grid, column, &starts, keyswitches)?;
        tracks.push(MidiFileTrack::of(&column.name, events, end, opening));
    }
    let filename = if general_midi {
        named(
            crate::constants::name_templates::MIDI_GM_FILE,
            &[(fill::NAME, (name).to_string().into())],
        )
    } else {
        named(
            crate::constants::name_templates::MIDI_SONG_FILE,
            &[(fill::NAME, (name).to_string().into())],
        )
    };
    Ok((filename, midi_file(MULTI_TRACK_FILE, tracks)))
}

/// A file per unmuted track, each the song's length and carrying its tempo changes. A scene with no clips lasts a
/// bar.
pub fn stems(grid: &ExportedSong, name: &str) -> Rendered<Vec<MidiExport>> {
    let starts = file_row_starts(grid)?;
    let end = ticks(starts[starts.len() - 1]);
    let mut files = Vec::new();
    for (number, column) in sounding(grid).into_iter().enumerate() {
        let filename = if column.name.is_empty() {
            named(
                crate::constants::name_templates::MIDI_STEM_FILE,
                &[
                    (fill::NAME, (name).to_string().into()),
                    (fill::NUMBER, (number + 1).to_string().into()),
                ],
            )
        } else {
            named(
                crate::constants::name_templates::MIDI_NAMED_STEM_FILE,
                &[
                    (fill::NAME, (name).to_string().into()),
                    (fill::NUMBER, (number + 1).to_string().into()),
                    (fill::TRACK, (safe_file_name(&column.name)).into()),
                ],
            )
        };
        let mut events = conductor_events(grid, &starts);
        events.extend(track_events(grid, column, &starts, Keyswitches::Written)?);
        files.push((
            filename,
            midi_file(
                SINGLE_TRACK_FILE,
                vec![MidiFileTrack::of(&column.name, events, end, TrackPreamble::default())],
            ),
        ));
    }
    Ok(files)
}
