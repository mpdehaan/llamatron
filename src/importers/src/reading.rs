// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading a MIDI file into what the import works from (the Python importers/midi_reading.py, and the file as the mido
//! library reads it, data bytes past 127 clipped): the notes of each part, one channel of one track, and the tempos, time
//! signatures and keys. Times are exact whole notes from the song's start. A note the file starts and never ends lasts until
//! its track ends, and is counted; a part keeps its channel's CC messages and the General MIDI program its channel is set to.

use llamatron_math::Rational;
use llamatron_names::fill;
use llamatron_names::midi;
use llamatron_strings::importing;
use llamatron_strings::named;

const DRUM_CHANNEL: i64 = 9;
/// The ticks of a beat where a file's header is too short to say, and the beats of a whole note.
const DEFAULT_TICKS_PER_BEAT: i128 = 480;
const BEATS_A_WHOLE_NOTE: i128 = 4;
/// Common time, the signature a file without one plays in.
const COMMON_TIME: i64 = 4;
/// A tempo's low byte's place in its three; the two bytes a time signature's numerator and power of two take; and the
/// two data bytes of a polyphonic pressure or a pitch bend, which the import passes over.
const TEMPO_LOW_PLACE: usize = 2;
const TIME_SIGNATURE_READ: usize = 2;
const TWO_DATA_BYTES: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartNote {
    pub start: Rational,
    pub end: Rational,
    pub pitch: i64,
    pub velocity: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeardControl {
    pub time: Rational,
    pub number: i64,
    pub value: i64,
}

#[derive(Clone, Debug)]
pub struct MidiPart {
    pub name: String,
    pub channel: i64,
    pub notes: Vec<PartNote>,
    pub controls: Vec<HeardControl>,
    pub program: Option<i64>,
}

impl MidiPart {
    pub fn is_drums(&self) -> bool {
        self.channel == DRUM_CHANNEL
    }
}

/// Something the file sets from a time on.
#[derive(Clone, Debug, PartialEq)]
pub struct Change<T> {
    pub time: Rational,
    pub value: T,
}

#[derive(Clone, Debug)]
pub struct MidiContents {
    pub parts: Vec<MidiPart>,
    pub tempos: Vec<Change<i64>>,
    pub time_signatures: Vec<Change<(i64, i64)>>,
    pub keys: Vec<Change<String>>,
    pub unended: i64,
    pub left_out: i64,
    pub controls_without_notes: i64,
}

impl MidiContents {
    pub fn note_count(&self) -> usize {
        self.parts.iter().map(|part| part.notes.len()).sum()
    }
}

/// The notes a channel and pitch has started and not yet ended, each its start and velocity.
type Held = ((i64, i64), Vec<(Rational, i64)>);

/// A message as the reader takes it from a track.
enum Message {
    TrackName(String),
    Tempo(i64),
    TimeSignature(i64, i64),
    Key(String),
    LeftOut,
    Program(i64, i64),
    Control(i64, i64, i64),
    NoteOn(i64, i64, i64),
    NoteOff(i64, i64),
    Other,
}

/// What is wrong with a file that is no MIDI file this reads.
#[derive(Debug)]
pub struct NotMidi(pub String);

struct Bytes<'b> {
    data: &'b [u8],
    place: usize,
}

impl Bytes<'_> {
    fn byte(&mut self) -> Result<u8, NotMidi> {
        let byte = *self
            .data
            .get(self.place)
            .ok_or_else(|| NotMidi("the file ends early".to_string()))?;
        self.place += 1;
        Ok(byte)
    }

    fn take(&mut self, count: usize) -> Result<&[u8], NotMidi> {
        let end = self.place + count;
        let taken = self
            .data
            .get(self.place..end)
            .ok_or_else(|| NotMidi("the file ends early".to_string()))?;
        self.place = end;
        Ok(taken)
    }

    /// A chunk's length, its four bytes big-endian.
    fn chunk_length(&mut self) -> Result<usize, NotMidi> {
        let mut length = [0; midi::CHUNK_LENGTH_BYTES];
        length.copy_from_slice(self.take(midi::CHUNK_LENGTH_BYTES)?);
        Ok(u32::from_be_bytes(length) as usize)
    }

    fn variable(&mut self) -> Result<u64, NotMidi> {
        let mut value = 0u64;
        loop {
            let byte = self.byte()?;
            value = (value << midi::DATA_BITS) | (byte as u64 & midi::DATA_MASK);
            if byte & midi::MORE_BYTES == 0 {
                return Ok(value);
            }
        }
    }
}

fn key_name(sharps: i8, minor: u8) -> String {
    let majors = [
        "Cb", "Gb", "Db", "Ab", "Eb", "Bb", "F", "C", "G", "D", "A", "E", "B", "F#", "C#",
    ];
    let minors = [
        "Abm", "Ebm", "Bbm", "Fm", "Cm", "Gm", "Dm", "Am", "Em", "Bm", "F#m", "C#m", "G#m", "D#m",
        "A#m",
    ];
    let place = (sharps.clamp(-midi::MOST_SHARPS, midi::MOST_SHARPS) + midi::MOST_SHARPS) as usize;
    if minor == midi::MINOR_KEY {
        minors[place].to_string()
    } else {
        majors[place].to_string()
    }
}

/// A track's messages, each with the ticks since the one before.
fn track_messages(data: &[u8]) -> Result<Vec<(u64, Message)>, NotMidi> {
    let mut bytes = Bytes { data, place: 0 };
    let mut messages = Vec::new();
    let mut running: Option<u8> = None;
    while bytes.place < data.len() {
        let delta = bytes.variable()?;
        let mut status = bytes.byte()?;
        if status < midi::STATUS_BIT {
            status = running
                .ok_or_else(|| NotMidi("running status with no status before".to_string()))?;
            bytes.place -= 1;
        }
        let clip = |byte: u8| (byte.min(midi::DATA_TOP)) as i64;
        let message = match status {
            midi::META => {
                let kind = bytes.byte()?;
                let length = bytes.variable()? as usize;
                let payload = bytes.take(length)?.to_vec();
                running = None;
                match kind {
                    midi::TRACK_NAME => {
                        Message::TrackName(payload.iter().map(|byte| *byte as char).collect())
                    }
                    midi::SET_TEMPO if payload.len() >= midi::SET_TEMPO_LENGTH as usize => {
                        let [high, middle, low] =
                            [payload[0], payload[1], payload[TEMPO_LOW_PLACE]];
                        Message::Tempo(u32::from_be_bytes([0, high, middle, low]) as i64)
                    }
                    midi::TIME_SIGNATURE if payload.len() >= TIME_SIGNATURE_READ => {
                        Message::TimeSignature(payload[0] as i64, 1i64 << payload[1])
                    }
                    midi::KEY_SIGNATURE if payload.len() >= midi::KEY_SIGNATURE_LENGTH => {
                        Message::Key(key_name(payload[0] as i8, payload[1]))
                    }
                    _ => Message::Other,
                }
            }
            midi::SYSTEM_EXCLUSIVE | midi::ESCAPE => {
                let length = bytes.variable()? as usize;
                bytes.take(length)?;
                running = None;
                Message::Other
            }
            _ => {
                running = Some(status);
                let channel = (status & midi::CHANNEL_MASK) as i64;
                match status & midi::KIND_MASK {
                    midi::NOTE_OFF => {
                        let note = clip(bytes.byte()?);
                        bytes.byte()?;
                        Message::NoteOff(channel, note)
                    }
                    midi::NOTE_ON => {
                        let note = clip(bytes.byte()?);
                        let velocity = clip(bytes.byte()?);
                        Message::NoteOn(channel, note, velocity)
                    }
                    midi::POLY_PRESSURE => {
                        bytes.take(TWO_DATA_BYTES)?;
                        Message::LeftOut
                    }
                    midi::CONTROL_CHANGE => {
                        let number = clip(bytes.byte()?);
                        let value = clip(bytes.byte()?);
                        Message::Control(channel, number, value)
                    }
                    midi::PROGRAM_CHANGE => Message::Program(channel, clip(bytes.byte()?)),
                    midi::CHANNEL_PRESSURE => {
                        bytes.take(1)?;
                        Message::LeftOut
                    }
                    midi::PITCH_BEND => {
                        bytes.take(TWO_DATA_BYTES)?;
                        Message::LeftOut
                    }
                    _ => {
                        running = None;
                        Message::Other
                    }
                }
            }
        };
        messages.push((delta, message));
    }
    Ok(messages)
}

/// Changes in time order, none repeating the one before, starting at the song's start with the default where the file set
/// nothing there.
fn from_the_start<T: Clone + PartialEq>(mut changes: Vec<Change<T>>, default: T) -> Vec<Change<T>> {
    changes.sort_by_key(|change| change.time);
    if changes
        .first()
        .is_none_or(|change| change.time != Rational::ZERO)
    {
        changes.insert(
            0,
            Change {
                time: Rational::ZERO,
                value: default,
            },
        );
    }
    let mut kept: Vec<Change<T>> = Vec::new();
    for change in changes {
        match kept.last_mut() {
            Some(last) if last.time == change.time => *last = change,
            Some(last) if last.value == change.value => {}
            _ => kept.push(change),
        }
    }
    kept
}

/// Add an item to its channel's list, the channel's list made where it has none yet.
fn push_on_channel<T>(by_channel: &mut Vec<(i64, Vec<T>)>, channel: i64, item: T) {
    match by_channel.iter_mut().find(|(found, _)| *found == channel) {
        Some((_, items)) => items.push(item),
        None => by_channel.push((channel, vec![item])),
    }
}

/// End every note still held at a track's end, each a note to the end where it started before it; how many there were.
fn end_held_notes(
    held: &[Held],
    end: Rational,
    notes_by_channel: &mut Vec<(i64, Vec<PartNote>)>,
) -> i64 {
    let mut unended = 0;
    for ((channel, pitch), starts) in held {
        for (start, velocity) in starts {
            unended += 1;
            if end > *start {
                let note = PartNote {
                    start: *start,
                    end,
                    pitch: *pitch,
                    velocity: *velocity,
                };
                push_on_channel(notes_by_channel, *channel, note);
            }
        }
    }
    unended
}

/// A track's parts, one a channel that plays notes, in the order of the channels, each with its notes in time order,
/// its CC messages and its program.
fn parts_of_track(
    name: &str,
    mut notes_by_channel: Vec<(i64, Vec<PartNote>)>,
    controls_by_channel: &[(i64, Vec<HeardControl>)],
    programs: &[(i64, i64)],
) -> Vec<MidiPart> {
    notes_by_channel.sort_by_key(|(channel, _)| *channel);
    let mut parts = Vec::new();
    for (channel, mut notes) in notes_by_channel {
        notes.sort();
        let controls = controls_by_channel
            .iter()
            .find(|(found, _)| *found == channel)
            .map(|(_, controls)| controls.clone())
            .unwrap_or_default();
        let program = programs
            .iter()
            .find(|(found, _)| *found == channel)
            .map(|(_, program)| *program);
        parts.push(MidiPart {
            name: name.to_string(),
            channel,
            notes,
            controls,
            program,
        });
    }
    parts
}

/// What a MIDI file's bytes hold: a part for each channel of each track that plays notes.
pub fn read_midi(data: &[u8]) -> Result<MidiContents, NotMidi> {
    let mut bytes = Bytes { data, place: 0 };
    if bytes.take(midi::CHUNK_ID_BYTES)? != midi::HEADER_CHUNK {
        return Err(NotMidi("MThd not found".to_string()));
    }
    let length = bytes.chunk_length()?;
    let header = bytes.take(length)?.to_vec();
    let ticks_place = midi::TICKS_PER_BEAT_PLACE;
    let ticks_per_beat = if header.len() > ticks_place + 1 {
        u16::from_be_bytes([header[ticks_place], header[ticks_place + 1]]) as i128
    } else {
        DEFAULT_TICKS_PER_BEAT
    };
    let whole_notes = |tick: u64| Rational::new(tick as i128, ticks_per_beat * BEATS_A_WHOLE_NOTE);
    let mut contents = MidiContents {
        parts: Vec::new(),
        tempos: Vec::new(),
        time_signatures: Vec::new(),
        keys: Vec::new(),
        unended: 0,
        left_out: 0,
        controls_without_notes: 0,
    };
    let mut numbered = 1;
    let mut programs_in_file: Vec<(i64, i64)> = Vec::new();
    while bytes.place + midi::CHUNK_ID_BYTES + midi::CHUNK_LENGTH_BYTES <= data.len() {
        let name = bytes.take(midi::CHUNK_ID_BYTES)?.to_vec();
        let size = bytes.chunk_length()?;
        let chunk = bytes.take(size.min(data.len() - bytes.place))?.to_vec();
        if name != midi::TRACK_CHUNK {
            continue;
        }
        read_track(
            &chunk,
            &whole_notes,
            &mut contents,
            &mut programs_in_file,
            &mut numbered,
        )?;
    }
    for part in &mut contents.parts {
        if part.program.is_none() {
            part.program = programs_in_file
                .iter()
                .find(|(found, _)| *found == part.channel)
                .map(|(_, program)| *program);
        }
    }
    contents
        .keys
        .sort_by_key(|change: &Change<String>| change.time);
    contents.tempos = from_the_start(contents.tempos, midi::DEFAULT_TEMPO);
    contents.time_signatures = from_the_start(contents.time_signatures, (COMMON_TIME, COMMON_TIME));
    Ok(contents)
}

/// Read one track chunk into what the file holds: its tempos, time signatures and keys, a part for each channel that
/// plays notes, named for the track or numbered, and the counts of what the import had to change; each channel's first
/// program is kept, and the file's too.
fn read_track(
    chunk: &[u8],
    whole_notes: &dyn Fn(u64) -> Rational,
    contents: &mut MidiContents,
    programs_in_file: &mut Vec<(i64, i64)>,
    numbered: &mut i64,
) -> Result<(), NotMidi> {
    let mut tick = 0u64;
    let mut track_name: Option<String> = None;
    let mut held: Vec<Held> = Vec::new();
    let mut notes_by_channel: Vec<(i64, Vec<PartNote>)> = Vec::new();
    let mut controls_by_channel: Vec<(i64, Vec<HeardControl>)> = Vec::new();
    let mut programs: Vec<(i64, i64)> = Vec::new();
    for (delta, message) in track_messages(chunk)? {
        tick += delta;
        let time = whole_notes(tick);
        match message {
            Message::TrackName(text) if track_name.is_none() => {
                track_name = Some(
                    text.trim_matches(|character| " \t:".contains(character))
                        .to_string(),
                );
            }
            Message::Tempo(tempo) => contents.tempos.push(Change { time, value: tempo }),
            Message::TimeSignature(beats, unit) => contents.time_signatures.push(Change {
                time,
                value: (beats, unit),
            }),
            Message::Key(key) => contents.keys.push(Change { time, value: key }),
            Message::LeftOut => contents.left_out += 1,
            Message::Program(channel, program) => {
                if !programs.iter().any(|(found, _)| *found == channel) {
                    programs.push((channel, program));
                }
                if !programs_in_file.iter().any(|(found, _)| *found == channel) {
                    programs_in_file.push((channel, program));
                }
            }
            Message::Control(channel, number, value) => {
                let control = HeardControl {
                    time,
                    number,
                    value,
                };
                push_on_channel(&mut controls_by_channel, channel, control);
            }
            Message::NoteOn(channel, note, velocity) if velocity > 0 => {
                match held.iter_mut().find(|(key, _)| *key == (channel, note)) {
                    Some((_, starts)) => starts.push((time, velocity)),
                    None => held.push(((channel, note), vec![(time, velocity)])),
                }
            }
            Message::NoteOn(channel, note, _) | Message::NoteOff(channel, note) => {
                let Some((_, starts)) = held
                    .iter_mut()
                    .find(|(key, starts)| *key == (channel, note) && !starts.is_empty())
                else {
                    continue;
                };
                let (start, velocity) = starts.remove(0);
                if time > start {
                    let note = PartNote {
                        start,
                        end: time,
                        pitch: note,
                        velocity,
                    };
                    push_on_channel(&mut notes_by_channel, channel, note);
                }
            }
            _ => {}
        }
    }
    contents.unended += end_held_notes(&held, whole_notes(tick), &mut notes_by_channel);
    contents.controls_without_notes += controls_by_channel
        .iter()
        .filter(|(channel, _)| !notes_by_channel.iter().any(|(found, _)| found == channel))
        .map(|(_, controls)| controls.len() as i64)
        .sum::<i64>();
    if notes_by_channel.is_empty() {
        return Ok(());
    }
    let name = track_name
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| {
            named(
                importing::MSG_IMPORTED_TRACK_NAME,
                &[(fill::NUMBER, (numbered).to_string().into())],
            )
        });
    *numbered += 1;
    contents.parts.extend(parts_of_track(
        &name,
        notes_by_channel,
        &controls_by_channel,
        &programs,
    ));
    Ok(())
}

/// What a list of changes in time order sets at a time: the last change at or before it.
pub fn value_at<T: Clone>(changes: &[Change<T>], time: Rational) -> T {
    let mut value = changes[0].value.clone();
    for change in changes {
        if change.time > time {
            break;
        }
        value = change.value.clone();
    }
    value
}
