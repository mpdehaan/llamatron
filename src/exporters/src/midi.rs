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
use llamatron_engine::realizer::grid::{Grid, GridColumn, GridRow};
use llamatron_engine::timing::{keyswitch_events, microseconds_a_quarter, timed_events};
use llamatron_math::Rational;
use llamatron_model::values::scale::Scale;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_names::midi::{
    ALL_NOTES_OFF, ALL_SOUND_OFF, DRUM_CHANNEL, MELODIC_CHANNELS, PAN_CONTROL,
};
use llamatron_names::wire::control;
use llamatron_names::{characters, export_kinds, file_format, fill, midi, name_templates};
use llamatron_strings::named;

const TICKS_PER_BEAT: i128 = 480;
const BEATS_PER_WHOLE_NOTE: i128 = 4;
/// The beats a scene with no clips lasts in a file a DAW opens: a bar of four.
const EMPTY_SCENE_BEATS: i128 = 4;
const SINGLE_TRACK_FILE: u16 = 0;
const MULTI_TRACK_FILE: u16 = 1;
/// The kinds of event, in the order those at one tick are written.
const TIME_SIGNATURE: u8 = 0;
const SET_TEMPO: u8 = 1;
const NOTE_OFF: u8 = 2;
const CONTROL_CHANGE: u8 = 3;
/// A keyswitch's note on, which a plugin has to hear before the note it changes at the same tick.
const KEYSWITCH_ON: u8 = 4;
const NOTE_ON: u8 = 5;
/// The velocity mido gives a note off that names none.
const NOTE_OFF_VELOCITY: u8 = 64;
/// Latin-1's end, past which a character is written as a question mark.
const LATIN1_END: u32 = 256;
const MIDI_CLOCKS_PER_WHOLE_NOTE: i128 = 96;
const THIRTY_SECONDS_PER_QUARTER_NOTE: u8 = 8;
const SLIDE_STEP: (i128, i128) = (1, 64);

/// One MIDI message to write: at a tick, of a kind, with its number (note or CC) and value (velocity, CC value or tempo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct MidiEvent {
    tick: i128,
    kind: u8,
    number: i64,
    value: i64,
}

/// A fraction of a whole note in ticks, rounding once, so that times never drift.
fn ticks(length: Rational) -> i128 {
    (length * Rational::whole(BEATS_PER_WHOLE_NOTE * TICKS_PER_BEAT)).round()
}

/// A tempo as a MIDI file sets it, microseconds a quarter note, worked out as mido's bpm2tempo works it out.
fn tempo_value(tempo: f64) -> i64 {
    microseconds_a_quarter(tempo)
}

/// Text as a MIDI file holds it, latin-1, a character it hasn't a question mark.
fn midi_text(text: &str) -> Vec<u8> {
    text.chars()
        .map(|character| {
            if (character as u32) < LATIN1_END {
                character as u32 as u8
            } else {
                b'?'
            }
        })
        .collect()
}

/// A name with the characters a file name can't safely hold, whitespace and slashes, replaced by underscores.
pub fn safe_file_name(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_whitespace()
                || character == characters::PATH_SEPARATOR
                || character == characters::BACKSLASH
            {
                characters::WORD_JOINER
            } else {
                character
            }
        })
        .collect()
}

fn variable_int(mut value: u64) -> Vec<u8> {
    let mut bytes = vec![(value & midi::DATA_MASK) as u8];
    value >>= midi::DATA_BITS;
    while value > 0 {
        bytes.push(((value & midi::DATA_MASK) as u8) | midi::MORE_BYTES);
        value >>= midi::DATA_BITS;
    }
    bytes.reverse();
    bytes
}

/// One track's messages: its name, a program change where it has one, its events in order, and its end.
struct Track {
    bytes: Vec<u8>,
    running_status: Option<u8>,
}

impl Track {
    fn new(name: &str) -> Track {
        let mut track = Track {
            bytes: Vec::new(),
            running_status: None,
        };
        let text = midi_text(name);
        let mut data = vec![midi::META, midi::TRACK_NAME];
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

    fn event(&mut self, event: &MidiEvent, delay: i128, channel: u8) {
        match event.kind {
            TIME_SIGNATURE => {
                let signature =
                    TimeSignature::new(event.number, event.value).unwrap_or(TimeSignature::COMMON);
                let clocks = (signature.beat_length() * Rational::whole(MIDI_CLOCKS_PER_WHOLE_NOTE))
                    .floor() as u8;
                let denominator = (signature.unit() as u32).trailing_zeros() as u8;
                self.meta(
                    delay,
                    &[
                        midi::META,
                        midi::TIME_SIGNATURE,
                        midi::TIME_SIGNATURE_LENGTH,
                        signature.beats() as u8,
                        denominator,
                        clocks,
                        THIRTY_SECONDS_PER_QUARTER_NOTE,
                    ],
                );
            }
            SET_TEMPO => {
                let [_, high, middle, low] = (event.value as u32).to_be_bytes();
                self.meta(
                    delay,
                    &[
                        midi::META,
                        midi::SET_TEMPO,
                        midi::SET_TEMPO_LENGTH,
                        high,
                        middle,
                        low,
                    ],
                );
            }
            NOTE_OFF => self.channel(
                delay,
                &[
                    midi::NOTE_OFF | channel,
                    event.number as u8,
                    NOTE_OFF_VELOCITY,
                ],
            ),
            CONTROL_CHANGE => self.channel(
                delay,
                &[
                    midi::CONTROL_CHANGE | channel,
                    event.number as u8,
                    event.value as u8,
                ],
            ),
            _ => self.channel(
                delay,
                &[
                    midi::NOTE_ON | channel,
                    event.number as u8,
                    event.value as u8,
                ],
            ),
        }
    }

    /// A track named name, playing events in order on a channel and ending at a tick, a program sent first where given.
    fn of(
        name: &str,
        mut events: Vec<MidiEvent>,
        end: i128,
        channel: u8,
        opening: Opening,
    ) -> Vec<u8> {
        let mut track = Track::new(name);
        if let Some(program) = opening.program {
            track.channel(0, &[midi::PROGRAM_CHANGE | channel, program]);
        }
        if let Some(pan) = opening.pan {
            track.channel(0, &[midi::CONTROL_CHANGE | channel, PAN_CONTROL, pan]);
        }
        events.sort();
        let mut now = 0;
        for event in &events {
            track.event(event, event.tick - now, channel);
            now = event.tick;
        }
        track.meta(
            end - now,
            &[midi::META, midi::END_OF_TRACK, midi::END_OF_TRACK_LENGTH],
        );
        track.bytes
    }
}

/// What a track sends before its events: the program change giving it its sound, and the pan CC placing it, each where
/// set.
#[derive(Clone, Copy, Default)]
struct Opening {
    program: Option<u8>,
    pan: Option<u8>,
}

/// A MIDI file of a type, its tracks' bytes each a chunk.
fn midi_file(format: u16, tracks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut bytes = midi::HEADER_CHUNK.to_vec();
    bytes.extend(midi::HEADER_LENGTH.to_be_bytes());
    bytes.extend(format.to_be_bytes());
    bytes.extend((tracks.len() as u16).to_be_bytes());
    bytes.extend((TICKS_PER_BEAT as u16).to_be_bytes());
    for track in tracks {
        bytes.extend(midi::TRACK_CHUNK);
        bytes.extend((track.len() as u32).to_be_bytes());
        bytes.extend(track);
    }
    bytes
}

fn time_signature_event(tick: i128, signature: &TimeSignature) -> MidiEvent {
    MidiEvent {
        tick,
        kind: TIME_SIGNATURE,
        number: signature.beats(),
        value: signature.unit(),
    }
}

fn tempo_event(tick: i128, tempo: f64) -> MidiEvent {
    MidiEvent {
        tick,
        kind: SET_TEMPO,
        number: 0,
        value: tempo_value(tempo),
    }
}

/// One value a CC lane takes: when, the value, and whether it slides to the next.
pub type ControlPoint = (Rational, i64, bool);

/// A clip's CC values by number, each lane's in time order, a later value at a time replacing an earlier, the groove moving
/// each with its step, those at or after the clip's length left out.
pub fn control_points(clip: &FinishedClip, length: Rational) -> Vec<(i64, Vec<ControlPoint>)> {
    let mut lanes: Vec<(i64, Vec<ControlPoint>)> = Vec::new();
    for control in &clip.controls {
        let time = match &clip.timing.groove {
            Some(groove) => groove.moved(control.time),
            None => control.time,
        };
        if time >= length {
            continue;
        }
        let lane = match lanes
            .iter()
            .position(|(number, _)| *number == control.number)
        {
            Some(place) => &mut lanes[place].1,
            None => {
                let place = lanes.len();
                lanes.push((control.number, Vec::new()));
                &mut lanes[place].1
            }
        };
        if lane.last().is_some_and(|(last, _, _)| *last == time) {
            lane.pop();
        }
        lane.push((time, control.value, control.slide));
    }
    lanes
}

/// A clip's CC values as they are sent, each lane's values in time order, a later one at a time replacing an earlier, the
/// groove moving each with its step, and a slide sending a value every 64th on its way to the next.
pub fn control_events(clip: &FinishedClip, length: Rational) -> Vec<(Rational, i64, i64)> {
    let lanes = control_points(clip, length);
    let mut events = Vec::new();
    for (number, lane) in &lanes {
        for (place, point) in lane.iter().enumerate() {
            let (time, value, slide) = *point;
            events.push((time, *number, value));
            let Some(next) = lane.get(place + 1).filter(|_| slide) else {
                continue;
            };
            let slid = slid_values(point, next).into_iter();
            events.extend(slid.map(|(time, value)| (time, *number, value)));
        }
    }
    events.sort();
    events
}

/// The values a slide sends on its way from one CC value to the next, each with its time: one every 64th where the
/// value changes.
fn slid_values(from: &ControlPoint, to: &ControlPoint) -> Vec<(Rational, i64)> {
    let step = Rational::new(SLIDE_STEP.0, SLIDE_STEP.1);
    let (start, value, _) = *from;
    let (end, target, _) = *to;
    let rise = Rational::whole((target - value) as i128);
    let mut values = Vec::new();
    let mut sent = value;
    let mut now = start + step;
    while now < end {
        let risen = rise * (now - start) / (end - start);
        let ramped = (Rational::whole(value as i128) + risen).round() as i64;
        if ramped != sent {
            values.push((now, ramped));
            sent = ramped;
        }
        now = now + step;
    }
    values
}

/// A clip's notes, its keyswitch notes where asked, and its CC values as events from a start tick. A file a General MIDI
/// player plays leaves the keyswitch notes out, since it would sound each as a note.
/// Whether a file writes the keyswitches that choose a sample library's articulation, or leaves them out, as a file
/// for General MIDI sounds and what a track sounds do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Keyswitches {
    Written,
    LeftOut,
}

fn clip_events(
    clip: &FinishedClip,
    start: i128,
    keyswitches: Keyswitches,
) -> Rendered<Vec<MidiEvent>> {
    let (notes, clip_length) = timed_events(clip, clip.scale.as_ref())?;
    let mut events = Vec::new();
    let switches = match keyswitches {
        Keyswitches::Written => keyswitch_events(clip, clip_length),
        Keyswitches::LeftOut => Vec::new(),
    };
    for note in switches {
        let (note_start, note_end) = (start + ticks(note.start), start + ticks(note.end));
        if note_end > note_start {
            events.push(MidiEvent {
                tick: note_start,
                kind: KEYSWITCH_ON,
                number: note.midi_number,
                value: note.velocity,
            });
            events.push(MidiEvent {
                tick: note_end,
                kind: NOTE_OFF,
                number: note.midi_number,
                value: 0,
            });
        }
    }
    for note in notes {
        let (note_start, note_end) = (start + ticks(note.start), start + ticks(note.end));
        if note_end > note_start {
            events.push(MidiEvent {
                tick: note_start,
                kind: NOTE_ON,
                number: note.midi_number,
                value: note.velocity,
            });
            events.push(MidiEvent {
                tick: note_end,
                kind: NOTE_OFF,
                number: note.midi_number,
                value: 0,
            });
        }
    }
    for (time, number, value) in control_events(clip, clip_length) {
        events.push(MidiEvent {
            tick: start + ticks(time),
            kind: CONTROL_CHANGE,
            number,
            value,
        });
    }
    Ok(events)
}

/// A row's tempos: its own, or the song's, at its start, then its changes.
pub fn tempos_in(grid: &Grid, row: &GridRow) -> Vec<(Rational, f64)> {
    let mut tempos = vec![(Rational::ZERO, row.tempo.unwrap_or(grid.tempo))];
    tempos.extend(row.tempo_changes.iter().copied());
    tempos
}

/// Where each row starts as the tracker plays the song, the rows laid end to end, each as long as its longest clip,
/// and a row with no clips no time at all, since playing stops there.
pub fn row_starts(grid: &Grid) -> Rendered<Vec<Rational>> {
    let mut starts = Vec::new();
    let mut now = Rational::ZERO;
    for row in &grid.rows {
        starts.push(now);
        now = now + row.length()?;
    }
    starts.push(now);
    Ok(starts)
}

/// How long a scene with no clips lasts in an export, in whole notes: a bar of four beats, since a scene of no length
/// would start where the scene after it does.
pub fn empty_scene_length() -> Rational {
    Rational::new(EMPTY_SCENE_BEATS, BEATS_PER_WHOLE_NOTE)
}

/// Where each row starts in an export, and where the last ends: the rows laid end to end, each as long as its longest
/// clip, and a row with no clips a bar.
pub fn file_row_starts(grid: &Grid) -> Rendered<Vec<Rational>> {
    let mut starts = Vec::new();
    let mut now = Rational::ZERO;
    for row in &grid.rows {
        starts.push(now);
        let length = row.length()?;
        let lasting = if length == Rational::ZERO {
            empty_scene_length()
        } else {
            length
        };
        now = now + lasting;
    }
    starts.push(now);
    Ok(starts)
}

/// A file's name and its bytes.
pub type MidiExport = (String, Vec<u8>);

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
    grid: &Grid,
    row: &GridRow,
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
    let track = Track::of(
        filename.trim_end_matches(".mid"),
        events,
        ticks(clip_length),
        0,
        Opening::default(),
    );
    let file = midi_file(SINGLE_TRACK_FILE, vec![track]);
    Ok((filename, file))
}

/// A file per clip, named after the song and the clip's scene and track, numbered from 1.
pub fn clip_tree(grid: &Grid, name: &str) -> Rendered<Vec<MidiExport>> {
    let mut files = Vec::new();
    for (row_number, row) in grid.rows.iter().enumerate() {
        for (track_number, column) in grid.columns.iter().enumerate() {
            let Some(clip) = row.clip_of(&column.name) else {
                continue;
            };
            let filename = named(
                name_templates::MIDI_CLIP_FILE,
                &[
                    (fill::NAME, (name).to_string().into()),
                    (
                        fill::SCENE,
                        (file_name_part(export_kinds::S, row_number, &row.name)).into(),
                    ),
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

/// What every arrangement file starts with: the song's time signature, then a tempo wherever it changes, always at the start.
fn conductor_events(grid: &Grid, starts: &[Rational]) -> Vec<MidiEvent> {
    let mut events = vec![time_signature_event(0, &grid.time_signature)];
    let mut tempo = None;
    for (row, start) in grid.rows.iter().zip(starts) {
        for (time, changed) in tempos_in(grid, row) {
            if Some(changed) != tempo {
                tempo = Some(changed);
                events.push(tempo_event(ticks(*start + time), changed));
            }
        }
    }
    events
}

/// A track's notes, its keyswitch notes where asked, and its CC values across the whole song, each clip at its scene's start.
fn track_events(
    grid: &Grid,
    column: &GridColumn,
    starts: &[Rational],
    keyswitches: Keyswitches,
) -> Rendered<Vec<MidiEvent>> {
    let mut events = Vec::new();
    for (row, start) in grid.rows.iter().zip(starts) {
        if let Some(clip) = row.clip_of(&column.name) {
            events.extend(clip_events(clip, ticks(*start), keyswitches)?);
        }
    }
    Ok(events)
}

fn sounding(grid: &Grid) -> Vec<&GridColumn> {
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
pub fn song_file(grid: &Grid, name: &str, kind: SongFileKind) -> Rendered<MidiExport> {
    song_file_of(grid, name, kind, &|_| true)
}

/// The whole song as song_file writes it, with only the unmuted tracks kept, as the WAV export keeps those that play
/// through FluidSynth, the channels given among them alone.
pub fn song_file_of(
    grid: &Grid,
    name: &str,
    kind: SongFileKind,
    kept: &dyn Fn(&GridColumn) -> bool,
) -> Rendered<MidiExport> {
    let general_midi = kind == SongFileKind::GeneralMidi;
    let keyswitches = match kind {
        SongFileKind::Plain => Keyswitches::Written,
        SongFileKind::GeneralMidi => Keyswitches::LeftOut,
    };
    let starts = file_row_starts(grid)?;
    let end = ticks(starts[starts.len() - 1]);
    let mut tracks = vec![Track::of(
        name,
        conductor_events(grid, &starts),
        end,
        0,
        Opening::default(),
    )];
    let mut melodic = 0;
    for column in sounding(grid) {
        if !kept(column) {
            continue;
        }
        // A General MIDI file places each track where its instrument's Pan says, drums included.
        let pan = if general_midi {
            column.pan.map(|pan| pan as u8)
        } else {
            None
        };
        let (channel, program) = if !general_midi {
            (0, None)
        } else if column.drum {
            (DRUM_CHANNEL, None)
        } else {
            let channel = MELODIC_CHANNELS[melodic % MELODIC_CHANNELS.len()];
            melodic += 1;
            (channel, column.gm_sound.map(|sound| (sound - 1) as u8))
        };
        let opening = Opening { program, pan };
        tracks.push(Track::of(
            &column.name,
            track_events(grid, column, &starts, keyswitches)?,
            end,
            channel,
            opening,
        ));
    }
    let filename = if general_midi {
        named(
            name_templates::MIDI_GM_FILE,
            &[(fill::NAME, (name).to_string().into())],
        )
    } else {
        named(
            name_templates::MIDI_SONG_FILE,
            &[(fill::NAME, (name).to_string().into())],
        )
    };
    Ok((filename, midi_file(MULTI_TRACK_FILE, tracks)))
}

/// A file per unmuted track, each the song's length and carrying its tempo changes. A scene with no clips lasts a
/// bar.
pub fn stems(grid: &Grid, name: &str) -> Rendered<Vec<MidiExport>> {
    let starts = file_row_starts(grid)?;
    let end = ticks(starts[starts.len() - 1]);
    let mut files = Vec::new();
    for (number, column) in sounding(grid).into_iter().enumerate() {
        let filename = if column.name.is_empty() {
            named(
                name_templates::MIDI_STEM_FILE,
                &[
                    (fill::NAME, (name).to_string().into()),
                    (fill::NUMBER, (number + 1).to_string().into()),
                ],
            )
        } else {
            named(
                name_templates::MIDI_NAMED_STEM_FILE,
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
                vec![Track::of(&column.name, events, end, 0, Opening::default())],
            ),
        ));
    }
    Ok(files)
}

/// What a track plays, read back in seconds from the song's start through the song's tempo map, as the WAV export renders
/// a built-in instrument: each note's start, with its pitch and velocity, and its end, with a velocity of 0; the moments
/// its clips start; and the moments every note of it is ended.
pub struct TimedTrack {
    pub notes: Vec<(f64, i64, i64)>,
    pub scene_starts: Vec<f64>,
    pub endings: Vec<f64>,
    /// The track's CCs, the endings and the clip starts' mark aside: seconds, number and value.
    pub controls: Vec<(f64, i64, i64)>,
    /// The song's tempo from its start and at each change: seconds, and quarter notes a minute.
    pub tempos: Vec<(f64, f64)>,
    /// Each of its clips' scales from the moment the clip starts, for an instrument's effects that follow it.
    pub scales: Vec<(f64, Scale)>,
}

/// The controls that end every note, and the one the real-time player marks a clip's start with.
const ENDING_CONTROLS: [i64; 2] = [ALL_SOUND_OFF as i64, ALL_NOTES_OFF as i64];
const CLIP_START_CONTROL: i64 = control::SCENE_STARTED as i64;

/// A track's notes, clip starts and endings in seconds as an export lays the song out, or None where the song has no
/// track of the name.
pub fn timed_track(grid: &Grid, track: &str) -> Rendered<Option<TimedTrack>> {
    let Some(column) = grid.columns.iter().find(|column| column.name == track) else {
        return Ok(None);
    };
    let starts = file_row_starts(grid)?;
    let tempo_map = TempoMap::of(&conductor_events(grid, &starts));
    // What a track sounds leaves out its keyswitches, which sound nothing.
    let mut events = track_events(grid, column, &starts, Keyswitches::LeftOut)?;
    events.sort();
    let mut timed = TimedTrack {
        notes: Vec::new(),
        scene_starts: Vec::new(),
        endings: Vec::new(),
        controls: Vec::new(),
        tempos: tempo_map.tempos(),
        scales: Vec::new(),
    };
    for (row, start) in grid.rows.iter().zip(&starts) {
        let Some(clip) = row.clip_of(&column.name) else {
            continue;
        };
        let seconds = tempo_map.seconds(ticks(*start));
        timed.scene_starts.push(seconds);
        timed
            .scales
            .extend(clip.scale.map(|scale| (seconds, scale)));
    }
    for event in &events {
        let now = tempo_map.seconds(event.tick);
        match event.kind {
            NOTE_ON if event.value > 0 => timed.notes.push((now, event.number, event.value)),
            NOTE_ON | NOTE_OFF => timed.notes.push((now, event.number, 0)),
            CONTROL_CHANGE if ENDING_CONTROLS.contains(&event.number) => timed.endings.push(now),
            CONTROL_CHANGE if event.number != CLIP_START_CONTROL => {
                timed.controls.push((now, event.number, event.value));
            }
            _ => {}
        }
    }
    Ok(Some(timed))
}

/// How long the song lasts in seconds as an export lays it out, through its tempo map.
pub fn song_seconds(grid: &Grid) -> Rendered<f64> {
    let starts = file_row_starts(grid)?;
    let end = ticks(starts[starts.len() - 1]);
    Ok(TempoMap::of(&conductor_events(grid, &starts)).seconds(end))
}

/// A song's tempos by the tick each starts at, microseconds a quarter note, which turn a tick into seconds as a MIDI file
/// is read back, the tempo before the first change a MIDI file's own.
struct TempoMap {
    changes: Vec<(i128, i64)>,
}

const MICROSECONDS_PER_MINUTE: f64 = 60_000_000.0;

impl TempoMap {
    /// The map of a conductor track's tempo events.
    fn of(events: &[MidiEvent]) -> TempoMap {
        let mut changes: Vec<(i128, i64)> = events
            .iter()
            .filter(|event| event.kind == SET_TEMPO)
            .map(|event| (event.tick, event.value))
            .collect();
        changes.sort();
        TempoMap { changes }
    }

    /// The tempo from the start and at each change, in seconds and quarter notes a minute.
    fn tempos(&self) -> Vec<(f64, f64)> {
        let quarters_a_minute =
            |microseconds: i64| MICROSECONDS_PER_MINUTE / microseconds.max(1) as f64;
        let mut tempos = vec![(0.0, quarters_a_minute(midi::DEFAULT_TEMPO))];
        for (change, changed) in &self.changes {
            let at = self.seconds(*change);
            if at <= 0.0 {
                tempos[0] = (0.0, quarters_a_minute(*changed));
            } else {
                tempos.push((at, quarters_a_minute(*changed)));
            }
        }
        tempos
    }

    /// The seconds from the start to a tick.
    fn seconds(&self, tick: i128) -> f64 {
        let mut seconds = 0.0;
        let mut at = 0;
        let mut tempo = midi::DEFAULT_TEMPO;
        for (change, changed) in &self.changes {
            if *change >= tick {
                break;
            }
            seconds += (change - at) as f64 * tempo as f64
                / midi::MICROSECONDS_A_SECOND
                / TICKS_PER_BEAT as f64;
            at = *change;
            tempo = *changed;
        }
        seconds
            + (tick - at) as f64 * tempo as f64
                / midi::MICROSECONDS_A_SECOND
                / TICKS_PER_BEAT as f64
    }
}
