// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading a MIDI file into what the import works from: the notes of each part, one channel of one track, and the tempos, time
//! signatures and keys. Times are exact whole notes from the song's start. A note the file starts and never ends lasts until
//! its track ends, and is counted; a part keeps its channel's CC messages and the General MIDI program its channel is set to.

use llamatron_math::Rational;
use llamatron_midi::{
    midi_file, CHANNEL_MASK, CHANNEL_PRESSURE, CONTROL_CHANGE, DATA_TOP, DRUM_CHANNEL, KIND_MASK,
    NOTE_OFF, NOTE_ON, PITCH_BEND, POLY_PRESSURE, PROGRAM_CHANGE, STATUS_BIT,
};
use llamatron_model::objects::naming::NAME_LIMIT;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::{lookup, push_onto, put_first};
use llamatron_strings::{errors, importing, named};

/// The ticks of a beat where a file's header is too short to say, and the beats of a whole note.
const DEFAULT_TICKS_PER_BEAT: i128 = 480;
const BEATS_A_WHOLE_NOTE: i128 = 4;
/// The two bytes a header gives a beat's ticks in, whose top bit says the file is timed in frames.
const TICKS_BYTES: usize = 2;
/// A tempo's low byte's place in its three; the two bytes a time signature's numerator and power of two take; and the
/// two data bytes of a polyphonic pressure or a pitch bend, which the import passes over.
const TEMPO_LOW_PLACE: usize = 2;
const TIME_SIGNATURE_READ: usize = 2;
const TWO_DATA_BYTES: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartNote {
    pub start: Rational,
    pub(crate) end: Rational,
    pub pitch: i64,
    pub velocity: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeardControl {
    pub(crate) time: Rational,
    pub(crate) number: i64,
    pub(crate) value: i64,
}

#[derive(Clone, Debug)]
pub struct MidiPart {
    pub name: String,
    pub(crate) channel: i64,
    pub notes: Vec<PartNote>,
    pub(crate) controls: Vec<HeardControl>,
    pub(crate) program: Option<i64>,
}

impl MidiPart {
    pub(crate) fn is_drums(&self) -> bool {
        self.channel == i64::from(DRUM_CHANNEL)
    }
}

/// Something the file sets from a time on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TimedFileChange<T> {
    pub(crate) time: Rational,
    pub(crate) value: T,
}

#[derive(Clone, Debug)]
pub struct MidiContents {
    pub parts: Vec<MidiPart>,
    pub(crate) tempos: Vec<TimedFileChange<i64>>,
    pub(crate) time_signatures: Vec<TimedFileChange<TimeSignature>>,
    pub(crate) keys: Vec<TimedFileChange<String>>,
    pub(crate) unended: i64,
    pub(crate) left_out: i64,
    pub(crate) controls_without_notes: i64,
}

impl MidiContents {
    pub(crate) fn note_count(&self) -> usize {
        self.parts.iter().map(|part| part.notes.len()).sum()
    }
}

/// The notes a channel and pitch has started and not yet ended, each its start and velocity.
type OpenNotes = ((i64, i64), Vec<(Rational, i64)>);

/// A message as the reader takes it from a track.
enum Message {
    TrackName(String),
    Tempo(i64),
    TimeSignature(TimeSignature),
    Key(String),
    Unset,
    Program(i64, i64),
    Control(i64, i64, i64),
    NoteOn(i64, i64, i64),
    NoteOff(i64, i64),
    Other,
}

/// What is wrong with a file that is no MIDI file this reads.
#[derive(Debug)]
pub struct MidiFileError(pub String);

struct Bytes<'b> {
    data: &'b [u8],
    place: usize,
}

impl Bytes<'_> {
    fn byte(&mut self) -> Result<u8, MidiFileError> {
        let byte = *self
            .data
            .get(self.place)
            .ok_or_else(|| MidiFileError(errors::ERR_MIDI_FILE_ENDS_EARLY.to_string()))?;
        self.place += 1;
        Ok(byte)
    }

    fn take(&mut self, count: usize) -> Result<&[u8], MidiFileError> {
        let end = self.place + count;
        let taken = self
            .data
            .get(self.place..end)
            .ok_or_else(|| MidiFileError(errors::ERR_MIDI_FILE_ENDS_EARLY.to_string()))?;
        self.place = end;
        Ok(taken)
    }

    /// A chunk's length, its four bytes big-endian.
    fn chunk_length(&mut self) -> Result<usize, MidiFileError> {
        let mut length = [0; midi_file::CHUNK_LENGTH_BYTES];
        length.copy_from_slice(self.take(midi_file::CHUNK_LENGTH_BYTES)?);
        Ok(u32::from_be_bytes(length) as usize)
    }

    /// A length or a wait, seven bits a byte, in as many bytes as MIDI allows one.
    fn variable(&mut self) -> Result<u64, MidiFileError> {
        let mut value = 0u64;
        for _ in 0..midi_file::MOST_LENGTH_BYTES {
            let byte = self.byte()?;
            value = (value << midi_file::DATA_BITS) | (byte as u64 & midi_file::DATA_MASK);
            if byte & midi_file::MORE_BYTES == 0 {
                return Ok(value);
            }
        }
        Err(MidiFileError(errors::ERR_MIDI_LENGTH_TOO_LONG.to_string()))
    }
}

fn key_name(sharps: i8, minor: u8) -> String {
    let majors =
        ["Cb", "Gb", "Db", "Ab", "Eb", "Bb", "F", "C", "G", "D", "A", "E", "B", "F#", "C#"];
    let minors = [
        "Abm", "Ebm", "Bbm", "Fm", "Cm", "Gm", "Dm", "Am", "Em", "Bm", "F#m", "C#m", "G#m", "D#m",
        "A#m",
    ];
    let place = (sharps.clamp(-midi_file::MOST_SHARPS, midi_file::MOST_SHARPS)
        + midi_file::MOST_SHARPS) as usize;
    if minor == midi_file::MINOR_KEY {
        minors[place].to_string()
    } else {
        majors[place].to_string()
    }
}

/// A time signature's message, its beats and the power of two of its unit read; none of a signature no music has.
fn time_signature_message(beats: u8, power: u8) -> Message {
    let unit = 1i64.checked_shl(u32::from(power)).unwrap_or_default();
    TimeSignature::new(i64::from(beats), unit).map_or(Message::Other, Message::TimeSignature)
}

/// A tempo's message, in microseconds a quarter note; none of 0, at which nothing would ever sound.
fn tempo_message(microseconds: u32) -> Message {
    if microseconds == 0 {
        Message::Other
    } else {
        Message::Tempo(i64::from(microseconds))
    }
}

/// The text some bytes hold: UTF-8 where they are, else Latin-1, as many programs write a MIDI file's texts.
fn text_of(bytes: &[u8]) -> String {
    let latin1 = |_| bytes.iter().map(|byte| *byte as char).collect();
    std::str::from_utf8(bytes).map_or_else(latin1, str::to_string)
}

/// A meta event's message by its kind: a track's name, a tempo, a time signature or a key; any other, or one too short
/// to read, is none of these.
fn meta_message(kind: u8, payload: &[u8]) -> Message {
    match kind {
        midi_file::TRACK_NAME => Message::TrackName(text_of(payload)),
        midi_file::SET_TEMPO if payload.len() >= midi_file::SET_TEMPO_LENGTH as usize => {
            let [high, middle, low] = [payload[0], payload[1], payload[TEMPO_LOW_PLACE]];
            tempo_message(u32::from_be_bytes([0, high, middle, low]))
        }
        midi_file::TIME_SIGNATURE if payload.len() >= TIME_SIGNATURE_READ => {
            time_signature_message(payload[0], payload[1])
        }
        midi_file::KEY_SIGNATURE if payload.len() >= midi_file::KEY_SIGNATURE_LENGTH => {
            Message::Key(key_name(payload[0] as i8, payload[1]))
        }
        _ => Message::Other,
    }
}

/// A track's messages, each with the ticks since the one before.
fn track_messages(data: &[u8]) -> Result<Vec<(u64, Message)>, MidiFileError> {
    let mut bytes = Bytes { data, place: 0 };
    let mut messages = Vec::new();
    let mut running: Option<u8> = None;
    while bytes.place < data.len() {
        let delta = bytes.variable()?;
        let mut status = bytes.byte()?;
        if status < STATUS_BIT {
            status = running
                .ok_or_else(|| MidiFileError(errors::ERR_MIDI_RUNNING_STATUS_ALONE.to_string()))?;
            bytes.place -= 1;
        }
        let clip = |byte: u8| (byte.min(DATA_TOP)) as i64;
        let message = match status {
            midi_file::META => {
                let kind = bytes.byte()?;
                let length = bytes.variable()? as usize;
                let payload = bytes.take(length)?.to_vec();
                running = None;
                meta_message(kind, &payload)
            }
            midi_file::SYSTEM_EXCLUSIVE | midi_file::ESCAPE => {
                let length = bytes.variable()? as usize;
                bytes.take(length)?;
                running = None;
                Message::Other
            }
            _ => {
                running = Some(status);
                let channel = (status & CHANNEL_MASK) as i64;
                match status & KIND_MASK {
                    NOTE_OFF => {
                        let note = clip(bytes.byte()?);
                        bytes.byte()?;
                        Message::NoteOff(channel, note)
                    }
                    NOTE_ON => {
                        let note = clip(bytes.byte()?);
                        let velocity = clip(bytes.byte()?);
                        Message::NoteOn(channel, note, velocity)
                    }
                    POLY_PRESSURE => {
                        bytes.take(TWO_DATA_BYTES)?;
                        Message::Unset
                    }
                    CONTROL_CHANGE => {
                        let number = clip(bytes.byte()?);
                        let value = clip(bytes.byte()?);
                        Message::Control(channel, number, value)
                    }
                    PROGRAM_CHANGE => Message::Program(channel, clip(bytes.byte()?)),
                    CHANNEL_PRESSURE => {
                        bytes.take(1)?;
                        Message::Unset
                    }
                    PITCH_BEND => {
                        bytes.take(TWO_DATA_BYTES)?;
                        Message::Unset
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
fn from_the_start<T: Clone + PartialEq>(
    mut changes: Vec<TimedFileChange<T>>,
    default: T,
) -> Vec<TimedFileChange<T>> {
    changes.sort_by_key(|change| change.time);
    if changes.first().is_none_or(|change| change.time != Rational::ZERO) {
        changes.insert(0, TimedFileChange { time: Rational::ZERO, value: default });
    }
    let mut kept: Vec<TimedFileChange<T>> = Vec::new();
    for change in changes {
        match kept.last_mut() {
            Some(last) if last.time == change.time => *last = change,
            Some(last) if last.value == change.value => {}
            _ => kept.push(change),
        }
    }
    kept
}

/// End every note still held at a track's end, each a note to the end where it started before it; how many there were.
fn end_held_notes(
    held: &[OpenNotes],
    end: Rational,
    notes_by_channel: &mut Vec<(i64, Vec<PartNote>)>,
) -> i64 {
    let mut unended = 0;
    for ((channel, pitch), starts) in held {
        for (start, velocity) in starts {
            unended += 1;
            if end > *start {
                let note = PartNote { start: *start, end, pitch: *pitch, velocity: *velocity };
                push_onto(notes_by_channel, *channel, note);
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
        let controls = lookup(controls_by_channel, &channel).cloned().unwrap_or_default();
        let program = lookup(programs, &channel).copied();
        parts.push(MidiPart { name: name.to_string(), channel, notes, controls, program });
    }
    parts
}

/// The ticks of a beat a file's header gives, those of a header too short to say where it does not; a file timed in
/// frames, or whose beat has no ticks, is refused.
fn ticks_per_beat(header: &[u8]) -> Result<i128, MidiFileError> {
    let place = midi_file::TICKS_PER_BEAT_PLACE;
    let Some(&[high, low]) = header.get(place..place + TICKS_BYTES) else {
        return Ok(DEFAULT_TICKS_PER_BEAT);
    };
    match i16::from_be_bytes([high, low]) {
        0 => Err(MidiFileError(errors::ERR_MIDI_NO_TICKS.to_string())),
        ..0 => Err(MidiFileError(errors::ERR_MIDI_TIMED_IN_FRAMES.to_string())),
        ticks => Ok(i128::from(ticks)),
    }
}

/// What a MIDI file's bytes hold: a part for each channel of each track that plays notes.
pub fn read_midi(data: &[u8]) -> Result<MidiContents, MidiFileError> {
    let mut bytes = Bytes { data, place: 0 };
    if bytes.take(midi_file::CHUNK_ID_BYTES)? != midi_file::HEADER_CHUNK {
        return Err(MidiFileError(errors::ERR_MIDI_HEADER_NOT_FOUND.to_string()));
    }
    let length = bytes.chunk_length()?;
    let ticks_per_beat = ticks_per_beat(bytes.take(length)?)?;
    let whole_notes = |tick: u64| Rational::new(tick as i128, ticks_per_beat * BEATS_A_WHOLE_NOTE);
    let contents = MidiContents {
        parts: Vec::new(),
        tempos: Vec::new(),
        time_signatures: Vec::new(),
        keys: Vec::new(),
        unended: 0,
        left_out: 0,
        controls_without_notes: 0,
    };
    let mut reading = FileReading { contents, programs: Vec::new(), next_number: 1 };
    while bytes.place + midi_file::CHUNK_ID_BYTES + midi_file::CHUNK_LENGTH_BYTES <= data.len() {
        let name = bytes.take(midi_file::CHUNK_ID_BYTES)?.to_vec();
        let size = bytes.chunk_length()?;
        let chunk = bytes.take(size.min(data.len() - bytes.place))?.to_vec();
        if name != midi_file::TRACK_CHUNK {
            continue;
        }
        read_track(&chunk, &whole_notes, &mut reading)?;
    }
    let FileReading { mut contents, programs: programs_in_file, .. } = reading;
    for part in &mut contents.parts {
        if part.program.is_none() {
            part.program = lookup(&programs_in_file, &part.channel).copied();
        }
    }
    contents.keys.sort_by_key(|change: &TimedFileChange<String>| change.time);
    contents.tempos = from_the_start(contents.tempos, midi_file::STARTING_TEMPO);
    contents.time_signatures = from_the_start(contents.time_signatures, TimeSignature::COMMON);
    Ok(contents)
}

/// A MIDI file as far as its tracks have been read: what it holds, each channel's first program anywhere in the
/// file, and the number the next unnamed track's parts take.
struct FileReading {
    contents: MidiContents,
    programs: Vec<(i64, i64)>,
    next_number: i64,
}

/// Read one track chunk into what the file holds: its tempos, time signatures and keys, a part for each channel that
/// plays notes, named for the track or numbered, and the counts of what the import had to change; each channel's first
/// program is kept, and the file's too.
fn read_track(
    chunk: &[u8],
    whole_notes: &dyn Fn(u64) -> Rational,
    reading: &mut FileReading,
) -> Result<(), MidiFileError> {
    let FileReading { contents, programs: programs_in_file, next_number: numbered } = reading;
    let mut tick = 0u64;
    let mut track_name: Option<String> = None;
    let mut held: Vec<OpenNotes> = Vec::new();
    let mut notes_by_channel: Vec<(i64, Vec<PartNote>)> = Vec::new();
    let mut controls_by_channel: Vec<(i64, Vec<HeardControl>)> = Vec::new();
    let mut programs: Vec<(i64, i64)> = Vec::new();
    for (delta, message) in track_messages(chunk)? {
        tick += delta;
        let time = whole_notes(tick);
        match message {
            Message::TrackName(text) if track_name.is_none() => {
                let name = NAME_LIMIT.fit(&text);
                track_name =
                    Some(name.trim_matches(|character| " :".contains(character)).to_string());
            }
            Message::Tempo(tempo) => contents.tempos.push(TimedFileChange { time, value: tempo }),
            Message::TimeSignature(signature) => {
                contents.time_signatures.push(TimedFileChange { time, value: signature });
            }
            Message::Key(key) => contents.keys.push(TimedFileChange { time, value: key }),
            Message::Unset => contents.left_out += 1,
            Message::Program(channel, program) => {
                put_first(&mut programs, channel, program);
                put_first(programs_in_file, channel, program);
            }
            Message::Control(channel, number, value) => {
                let control = HeardControl { time, number, value };
                push_onto(&mut controls_by_channel, channel, control);
            }
            Message::NoteOn(channel, note, velocity) if velocity > 0 => {
                push_onto(&mut held, (channel, note), (time, velocity));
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
                    let note = PartNote { start, end: time, pitch: note, velocity };
                    push_onto(&mut notes_by_channel, channel, note);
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
    let name = track_name.filter(|name| !name.is_empty()).unwrap_or_else(|| {
        named(importing::MSG_IMPORTED_TRACK_NAME, &[(fill::NUMBER, (numbered).to_string().into())])
    });
    *numbered += 1;
    contents.parts.extend(parts_of_track(&name, notes_by_channel, &controls_by_channel, &programs));
    Ok(())
}

/// What a list of changes in time order sets at a time: the last change at or before it.
pub(crate) fn value_at<T: Clone>(changes: &[TimedFileChange<T>], time: Rational) -> T {
    let mut value = changes[0].value.clone();
    for change in changes {
        if change.time > time {
            break;
        }
        value = change.value.clone();
    }
    value
}
