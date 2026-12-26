// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A realized song laid out as events at ticks, 480 to a quarter note, sorted by tick and then kind, as every export
//! and playing read it: each clip's notes, keyswitch notes and CC values from its scene's start, the time signature and
//! tempos, where each scene starts, and a track's events read back in seconds through the song's tempo map.

use llamatron_math::Rational;
use llamatron_midi::{control, midi_file, ENDING_CONTROLS};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::clip::FinishedClip;
use crate::error::Rendered;
use crate::fades::gain_changes;
use crate::realizer::grid::{ExportedScene, ExportedSong, ExportedTrack};
use crate::said_lines::line_notes;
use crate::timing::{keyswitch_events, microseconds_a_quarter, timed_events, NoteEvent};

pub const TICKS_PER_BEAT: i128 = 480;
const BEATS_PER_WHOLE_NOTE: i128 = 4;
/// The beats a scene with no clips lasts in a file a DAW opens: a bar of four.
const EMPTY_SCENE_BEATS: i128 = 4;
const SLIDE_STEP: (i128, i128) = (1, 64);

/// The kinds of event, in the order those at one tick are written. A keyswitch's note on comes before a note on, since
/// a plugin has to hear it before the note it changes at the same tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SongEventKind {
    TimeSignature,
    SetTempo,
    NoteOff,
    ControlChange,
    KeyswitchOn,
    NoteOn,
}

/// One event of the song: at a tick, of a kind, with its number (note or CC) and value (velocity, CC value or tempo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SongEvent {
    pub tick: i128,
    pub kind: SongEventKind,
    pub number: i64,
    pub value: i64,
    /// What a note carries to a built-in synth, which no file holds.
    pub details: NoteDetails,
}

/// A fraction of a whole note in ticks, rounding once, so that times never drift.
pub fn ticks(length: Rational) -> i128 {
    (length * Rational::whole(BEATS_PER_WHOLE_NOTE * TICKS_PER_BEAT)).round()
}

pub fn time_signature_event(tick: i128, signature: &TimeSignature) -> SongEvent {
    SongEvent {
        tick,
        kind: SongEventKind::TimeSignature,
        number: signature.beats(),
        value: signature.unit(),
        details: NoteDetails::default(),
    }
}

/// A tempo's event, its value microseconds a quarter note, worked out as mido's bpm2tempo works it out.
pub fn tempo_event(tick: i128, tempo: f64) -> SongEvent {
    SongEvent {
        tick,
        kind: SongEventKind::SetTempo,
        number: 0,
        value: microseconds_a_quarter(tempo),
        details: NoteDetails::default(),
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
        let lane = match lanes.iter().position(|(number, _)| *number == control.number) {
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
            let slid = slid_values(point, next);
            events.extend(slid.into_iter().map(|(time, value)| (time, *number, value)));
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

/// Whether the events have the keyswitch notes that choose how an instrument plays, or leave them out, as a file for
/// General MIDI sounds and every track of an instrument that does not read them do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keyswitches {
    Written,
    Unset,
}

impl Keyswitches {
    /// What is sent live and exported of the keyswitch notes of a track an instrument plays: every one where the
    /// instrument reads them, none for any other or for a track with no instrument.
    pub fn from_instrument(instrument: Option<&Instrument>) -> Keyswitches {
        match instrument.is_some_and(Instrument::can_read_keyswitches) {
            true => Keyswitches::Written,
            false => Keyswitches::Unset,
        }
    }

    /// The keyswitch notes of a clip of a length these write, in time order.
    pub fn events(self, clip: &FinishedClip, clip_length: Rational) -> Vec<NoteEvent> {
        match self {
            Keyswitches::Written => keyswitch_events(clip, clip_length),
            Keyswitches::Unset => Vec::new(),
        }
    }
}

/// A note's start, of a kind, and its end, as events from a start tick, none for a note of no length. Both carry the
/// note's details, so that only a speech synth hears either end of a note saying a line of Words.
fn note_events(note: &NoteEvent, kind: SongEventKind, start: i128) -> Vec<SongEvent> {
    let (note_start, note_end) = (start + ticks(note.start), start + ticks(note.end));
    if note_end <= note_start {
        return Vec::new();
    }
    let (number, details) = (note.midi_number, note.details);
    vec![
        SongEvent { tick: note_start, kind, number, value: note.velocity, details },
        SongEvent { tick: note_end, kind: SongEventKind::NoteOff, number, value: 0, details },
    ]
}

/// The notes a clip's passes say its lines of Words on, as events from a start tick, which only what a track sounds
/// reads: a file a DAW opens never holds them.
fn line_events(clip: &FinishedClip, start: i128) -> Rendered<Vec<SongEvent>> {
    let (notes, _) = timed_events(clip)?;
    let lines = line_notes(clip, &notes);
    Ok(lines.iter().flat_map(|line| note_events(line, SongEventKind::NoteOn, start)).collect())
}

/// A clip's notes, its keyswitch notes where asked, and its CC values as events from a start tick. A file a General MIDI
/// player plays leaves the keyswitch notes out, since it would sound each as a note.
pub fn clip_events(
    clip: &FinishedClip,
    start: i128,
    keyswitches: Keyswitches,
) -> Rendered<Vec<SongEvent>> {
    let (notes, clip_length) = timed_events(clip)?;
    let mut events = Vec::new();
    let switches = keyswitches.events(clip, clip_length);
    let sounded = switches
        .iter()
        .map(|note| (note, SongEventKind::KeyswitchOn))
        .chain(notes.iter().map(|note| (note, SongEventKind::NoteOn)));
    for (note, kind) in sounded {
        events.extend(note_events(note, kind, start));
    }
    for (time, number, value) in control_events(clip, clip_length) {
        events.push(SongEvent {
            tick: start + ticks(time),
            kind: SongEventKind::ControlChange,
            number,
            value,
            details: NoteDetails::default(),
        });
    }
    Ok(events)
}

/// A row's tempos: its own, or the song's, at its start, then its changes.
pub fn tempos_in(grid: &ExportedSong, row: &ExportedScene) -> Vec<(Rational, f64)> {
    let mut tempos = vec![(Rational::ZERO, row.tempo.unwrap_or(grid.tempo))];
    tempos.extend(row.tempo_changes.iter().copied());
    tempos
}

/// Where each row starts as the player plays the song, the rows laid end to end, each as long as its longest clip,
/// and a row with no clips no time at all, since playing stops there.
pub fn row_starts(grid: &ExportedSong) -> Rendered<Vec<Rational>> {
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
fn empty_scene_length() -> Rational {
    Rational::new(EMPTY_SCENE_BEATS, BEATS_PER_WHOLE_NOTE)
}

/// Where each row starts in an export, and where the last ends: the rows laid end to end, each as long as its longest
/// clip, and a row with no clips a bar.
pub fn file_row_starts(grid: &ExportedSong) -> Rendered<Vec<Rational>> {
    let mut starts = Vec::new();
    let mut now = Rational::ZERO;
    for row in &grid.rows {
        starts.push(now);
        let length = row.length()?;
        let lasting = if length == Rational::ZERO { empty_scene_length() } else { length };
        now = now + lasting;
    }
    starts.push(now);
    Ok(starts)
}

/// What every arrangement file starts with: the song's time signature, then a tempo wherever it changes, always at the start.
pub fn conductor_events(grid: &ExportedSong, starts: &[Rational]) -> Vec<SongEvent> {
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
pub fn track_events(
    grid: &ExportedSong,
    column: &ExportedTrack,
    starts: &[Rational],
    keyswitches: Keyswitches,
) -> Rendered<Vec<SongEvent>> {
    let mut events = Vec::new();
    for (row, start) in grid.rows.iter().zip(starts) {
        if let Some(clip) = row.clip_of(column.id) {
            events.extend(clip_events(clip, ticks(*start), keyswitches)?);
        }
    }
    Ok(events)
}

/// What a track plays, read back in seconds from the song's start through the song's tempo map, as the WAV export renders
/// it: each note's start and its end, its keyswitch notes among them where its instrument reads them, each before the
/// note it changes at the same instant; the moments its clips start; and the moments every note of it is ended.
pub struct TimedTrack {
    pub notes: Vec<TimedNote>,
    pub scene_starts: Vec<f64>,
    pub endings: Vec<f64>,
    /// The track's CCs, the endings and the clip starts' mark aside: seconds, number and value.
    pub controls: Vec<(f64, i64, i64)>,
    /// The song's tempo from its start and at each change: seconds, and quarter notes a minute.
    pub tempos: Vec<(f64, f64)>,
    /// The gain its clips' fades set, at each clip's start and each change: seconds, and the gain.
    pub gains: Vec<(f64, f64)>,
}

/// A note's start, with its pitch, its velocity and its details, or its end, with a velocity of 0 and the same details,
/// in seconds from the song's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedNote {
    pub seconds: f64,
    pub pitch: i64,
    pub velocity: i64,
    pub details: NoteDetails,
}

/// The control the real-time player marks a clip's start with.
const CLIP_START_CONTROL: i64 = control::SCENE_STARTED as i64;

/// Whether a control ends every note.
fn is_ending_control(number: i64) -> bool {
    ENDING_CONTROLS.iter().any(|ending| i64::from(*ending) == number)
}

/// A track's notes, clip starts, endings and fades' gains in seconds as an export lays the song out, or None where the
/// song has no track of the name.
pub fn timed_track(grid: &ExportedSong, track: TrackId) -> Rendered<Option<TimedTrack>> {
    let Some(column) = grid.columns.iter().find(|column| column.id == track) else {
        return Ok(None);
    };
    let starts = file_row_starts(grid)?;
    let tempo_map = TempoMap::of(&conductor_events(grid, &starts));
    let mut events = track_events(grid, column, &starts, column.keyswitches)?;
    for (row, start) in grid.rows.iter().zip(&starts) {
        if let Some(clip) = row.clip_of(column.id) {
            events.extend(line_events(clip, ticks(*start))?);
        }
    }
    events.sort();
    let mut timed = TimedTrack {
        notes: Vec::new(),
        scene_starts: Vec::new(),
        endings: Vec::new(),
        controls: Vec::new(),
        tempos: tempo_map.tempos(),
        gains: Vec::new(),
    };
    for (row, start) in grid.rows.iter().zip(&starts) {
        if let Some(clip) = row.clip_of(column.id) {
            timed.scene_starts.push(tempo_map.seconds(ticks(*start)));
            for (time, gain) in gain_changes(&clip.fades, clip.total_length()?) {
                timed.gains.push((tempo_map.seconds(ticks(*start + time)), gain));
            }
        }
    }
    for event in &events {
        let now = tempo_map.seconds(event.tick);
        match event.kind {
            SongEventKind::KeyswitchOn | SongEventKind::NoteOn if event.value > 0 => {
                timed.notes.push(TimedNote {
                    seconds: now,
                    pitch: event.number,
                    velocity: event.value,
                    details: event.details,
                });
            }
            SongEventKind::NoteOn | SongEventKind::NoteOff => {
                let details = event.details;
                let ending = TimedNote { seconds: now, pitch: event.number, velocity: 0, details };
                timed.notes.push(ending);
            }
            SongEventKind::ControlChange if is_ending_control(event.number) => {
                timed.endings.push(now);
            }
            SongEventKind::ControlChange if event.number != CLIP_START_CONTROL => {
                timed.controls.push((now, event.number, event.value));
            }
            _ => {}
        }
    }
    Ok(Some(timed))
}

/// How long the song lasts in seconds as an export lays it out, through its tempo map.
pub fn song_seconds(grid: &ExportedSong) -> Rendered<f64> {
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
    fn of(events: &[SongEvent]) -> TempoMap {
        let mut changes: Vec<(i128, i64)> = events
            .iter()
            .filter(|event| event.kind == SongEventKind::SetTempo)
            .map(|event| (event.tick, event.value))
            .collect();
        changes.sort();
        TempoMap { changes }
    }

    /// The tempo from the start and at each change, in seconds and quarter notes a minute.
    fn tempos(&self) -> Vec<(f64, f64)> {
        let quarters_a_minute =
            |microseconds: i64| MICROSECONDS_PER_MINUTE / microseconds.max(1) as f64;
        let mut tempos = vec![(0.0, quarters_a_minute(midi_file::STARTING_TEMPO))];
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
        let mut tempo = midi_file::STARTING_TEMPO;
        for (change, changed) in &self.changes {
            if *change >= tick {
                break;
            }
            seconds += (change - at) as f64 * tempo as f64
                / midi_file::MICROSECONDS_A_SECOND
                / TICKS_PER_BEAT as f64;
            at = *change;
            tempo = *changed;
        }
        seconds
            + (tick - at) as f64 * tempo as f64
                / midi_file::MICROSECONDS_A_SECOND
                / TICKS_PER_BEAT as f64
    }
}
