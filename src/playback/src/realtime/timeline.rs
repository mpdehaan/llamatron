// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The timeline: a rendered grid as one time-ordered list of MIDI events
//! across every track, with absolute times. Real-time playback renders a song as the exports do and then only schedules,
//! so the timeline is read from the same note timing the MIDI export writes. Each event carries the whole-note time it
//! came from, the seconds it plays at, its track's port and channel, and a tag naming its scene and track, so that one
//! clip's events can be dropped or stopped.

use llamatron_backend::constants::wire::{self, VALUE_PART};
use llamatron_backend::fluid::FLUID_PORTS;
use llamatron_backend::instant_place::InstantPlace;
use llamatron_engine::clip::FinishedClip;
use llamatron_engine::error::Rendered;
use llamatron_engine::realizer::grid::{ExportedSong, ExportedTrack};
use llamatron_engine::row_clock::RowClock;
use llamatron_engine::said_lines::line_notes;
use llamatron_engine::song_events::{control_events, row_starts};
use llamatron_engine::timing::{timed_events, NoteEvent};
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_midi::{control, PAN_CONTROL};
use llamatron_model::objects::ids::TrackId;
use llamatron_strings::utils::pairs::lookup;
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::constants::ports::{FLUIDSYNTH_PORT_PREFIX, PLUGIN_PORT_PREFIX};
use crate::realtime::device_routes::input_port;
use crate::realtime::transport::fluidsynth_port;
use crate::shared_instrument::{instrument_gains, GainChange};

/// The kinds of event, as the status byte without its channel, in the numbers the timeline reckons in; a program
/// change only FluidSynth's routes send, at the start of each clip.
pub(crate) const NOTE_ON: i64 = llamatron_midi::NOTE_ON as i64;
pub(crate) const NOTE_OFF: i64 = llamatron_midi::NOTE_OFF as i64;
pub const CONTROL_CHANGE: i64 = llamatron_midi::CONTROL_CHANGE as i64;
pub(crate) const PROGRAM_CHANGE: i64 = llamatron_midi::PROGRAM_CHANGE as i64;
/// The controllers no MIDI device is sent, by which a built-in instrument is told its clip starting, the song's tempo
/// in two parts, playback starting from silence and stopping, and its notes that ring past their ends stopping, and a
/// built-in instrument or a FluidSynth channel a fade's gain in two parts, in the numbers the timeline reckons in.
pub(crate) const SCENE_STARTED: i64 = control::SCENE_STARTED as i64;
pub const TEMPO_COARSE: i64 = control::TEMPO_COARSE as i64;
pub const TEMPO_FINE: i64 = control::TEMPO_FINE as i64;
pub const PLAY_STARTED: i64 = control::PLAY_STARTED as i64;
pub const PLAY_STOPPED: i64 = control::PLAY_STOPPED as i64;
pub(crate) const RINGING_STOPPED: i64 = control::RINGING_STOPPED as i64;
pub const FADE_COARSE: i64 = control::FADE_COARSE as i64;
pub const FADE_FINE: i64 = control::FADE_FINE as i64;
const TEMPO_TENTHS: f64 = wire::TEMPO_TENTHS as f64;
/// The largest value two parts carry.
const MOST_VALUE: i64 = VALUE_PART * VALUE_PART - 1;
const FADE_HUNDREDTHS: f64 = wire::FADE_HUNDREDTHS as f64;
const QUIETEST_FADE_DECIBELS: f64 = wire::QUIETEST_FADE_DECIBELS as f64;
/// The least value a gain that is not silence is sent as, 0 meaning silence.
const LEAST_HEARD_VALUE: i64 = 1;

/// A controller's number and the value it is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ControlValue {
    pub(crate) number: i64,
    pub(crate) value: i64,
}

impl ControlValue {
    /// A controller that says something by its number alone, such as that playback starts.
    pub(crate) fn new(number: i64) -> ControlValue {
        ControlValue { number, value: 0 }
    }
}

/// A value as its two parts, coarse and fine, each a MIDI value, held to what two parts carry.
fn value_parts(value: i64) -> (i64, i64) {
    let value = value.clamp(0, MOST_VALUE);
    (value / VALUE_PART, value % VALUE_PART)
}

/// The two controllers that tell a tempo in quarter notes a minute, coarse and fine.
pub(crate) fn tempo_controls(tempo: f64) -> [ControlValue; PAIR] {
    let (coarse, fine) = value_parts((tempo * TEMPO_TENTHS).round() as i64);
    [
        ControlValue { number: TEMPO_COARSE, value: coarse },
        ControlValue { number: TEMPO_FINE, value: fine },
    ]
}

/// The two controllers that tell a fade's gain, coarse and fine.
pub(crate) fn gain_controls(gain: f64) -> [ControlValue; PAIR] {
    let (coarse, fine) = value_parts(gain_value(gain));
    [
        ControlValue { number: FADE_COARSE, value: coarse },
        ControlValue { number: FADE_FINE, value: fine },
    ]
}

/// The value a fade's gain is told as: its hundredths of a decibel above the quietest gain carried, or 0 for silence.
fn gain_value(gain: f64) -> i64 {
    if gain <= 0.0 {
        return 0;
    }
    let above_quietest = DECIBELS_A_DECADE * gain.log10() - QUIETEST_FADE_DECIBELS;
    ((above_quietest * FADE_HUNDREDTHS).round() as i64).max(LEAST_HEARD_VALUE)
}

/// The velocity a note's end is sent with.
const NO_VELOCITY: i64 = wire::NO_VELOCITY as i64;

/// Where a track's events go: an output port's name, a MIDI channel from 0, the program to choose first, the pan CC's
/// value to send first or None, the built-in sound that plays the track or None for MIDI, how many seconds after a note
/// is sent the MIDI device it goes to is heard, the slot that the device's audio input is heard in or None, how many
/// seconds earlier its events are sent, for all that makes them heard later, and the track of the song whose instrument
/// it plays, itself or another, or None outside a song.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackOutput {
    pub port: String,
    pub channel: i64,
    pub program: Option<i64>,
    pub pan: Option<i64>,
    pub sound: Option<String>,
    pub latency: f64,
    pub input: Option<usize>,
    pub early: f64,
    pub owner: Option<TrackId>,
}

impl TrackOutput {
    /// A port's channel, counted from 0, with nothing sent first and nothing sent early.
    pub fn new(port: String, channel: i64) -> TrackOutput {
        TrackOutput {
            port,
            channel,
            program: None,
            pan: None,
            sound: None,
            latency: 0.0,
            input: None,
            early: 0.0,
            owner: None,
        }
    }

    /// The port and channel of what the route is heard through in the mix, its fades sent there: its own, or its device's
    /// audio input; none for a device heard outside llamatron.
    pub(crate) fn place_in_mix(&self) -> Option<(String, i64)> {
        if let Some(slot) = self.input {
            return Some((input_port(slot), 0));
        }
        let is_internal = self.sound.is_some()
            || is_fluidsynth_port(&self.port)
            || is_plugin_port(&self.port);
        is_internal.then(|| (self.port.clone(), self.channel))
    }

    /// Each port that is opened for it: its own, or all of FluidSynth's, so that an edit may give an instrument any of
    /// FluidSynth's channels while the song plays; and its audio input's.
    pub(crate) fn ports(&self) -> Vec<String> {
        let own = match is_fluidsynth_port(&self.port) {
            true => (0..FLUID_PORTS).map(fluidsynth_port).collect(),
            false => vec![self.port.clone()],
        };
        own.into_iter().chain(self.input.map(input_port)).collect()
    }
}

/// The port and channel of each built-in instrument that some routes play, once, with a track that plays it.
pub(crate) fn built_in_places(routes: &[(TrackId, TrackOutput)]) -> Vec<(TrackId, (String, i64))> {
    let mut places: Vec<(TrackId, (String, i64))> = Vec::new();
    for (track, route) in routes.iter().filter(|(_, route)| route.sound.is_some()) {
        let place = (route.port.clone(), route.channel);
        if !places.iter().any(|(_, listed)| *listed == place) {
            places.push((*track, place));
        }
    }
    places
}

/// Whether a port, by its name, is one of FluidSynth's.
pub(crate) fn is_fluidsynth_port(port: &str) -> bool {
    port.starts_with(FLUIDSYNTH_PORT_PREFIX)
}

/// Whether a port, by its name, is a plugin's slot.
pub(crate) fn is_plugin_port(port: &str) -> bool {
    port.starts_with(PLUGIN_PORT_PREFIX)
}

/// Which clip an event belongs to: the scene's place in the song from 0, the track's name, and which play of the clip.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClipTag {
    pub scene: usize,
    pub track: TrackId,
    pub play: i64,
}

/// The scene a MIDI keyboard's events are tagged with, which no clip's play has.
const KEYS_SCENE: usize = usize::MAX - 1;
/// The scene Listen's events in the song's engine are tagged with, which no clip of the song has.
const LISTEN_SCENE: usize = usize::MAX - 2;
/// The scene of what follows the song once it has played out.
const AFTER_SONG_SCENE: usize = usize::MAX - 3;

impl ClipTag {
    /// The tag a MIDI keyboard's events on a track are sent with.
    pub(crate) fn from_keys(track: TrackId) -> ClipTag {
        ClipTag { scene: KEYS_SCENE, track, play: 0 }
    }

    /// The tag of what returns a track's fades to full level after the song has played out.
    pub(crate) fn after_song(track: TrackId) -> ClipTag {
        ClipTag { scene: AFTER_SONG_SCENE, track, play: 0 }
    }

    /// The tag Listen's events of a tag are sent into the song's engine with.
    pub(crate) fn from_listen(tag: &ClipTag) -> ClipTag {
        ClipTag { scene: LISTEN_SCENE, ..tag.clone() }
    }

    /// Whether a MIDI keyboard's key sent the event, which a Stop leaves sounding (4055 A).
    pub fn is_keys(&self) -> bool {
        self.scene == KEYS_SCENE
    }
}

/// One event of the timeline: when, in whole notes from the song's start and in seconds, where, what and whose, and
/// whether it is a keyswitch's.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineEvent {
    pub whole: Rational,
    pub seconds: f64,
    pub port: String,
    pub channel: i64,
    pub kind: i64,
    pub number: i64,
    pub value: i64,
    pub tag: ClipTag,
    pub switch: bool,
    /// What a note carries to a built-in synth, which no MIDI message holds.
    pub details: NoteDetails,
}

impl TimelineEvent {
    /// Some controllers told to a port's channel at a moment, under a tag.
    pub(crate) fn from_controls(
        controls: &[ControlValue],
        place: &(String, i64),
        tag: &ClipTag,
        seconds: f64,
    ) -> Vec<TimelineEvent> {
        let told = controls.iter().map(|control| TimelineEvent {
            whole: Rational::ZERO,
            seconds,
            port: place.0.clone(),
            channel: place.1,
            kind: CONTROL_CHANGE,
            number: control.number,
            value: control.value,
            tag: tag.clone(),
            switch: false,
            details: NoteDetails::default(),
        });
        told.collect()
    }

    /// Whether it sets something that stays as it is set until the next that sets it: a program or a controller's value,
    /// not a clip's start.
    pub(crate) fn sets_a_value(&self) -> bool {
        self.kind == PROGRAM_CHANGE || (self.kind == CONTROL_CHANGE && self.number != SCENE_STARTED)
    }

    /// Whether it sets what another sets on the same channel: the program, or the same controller's value.
    pub(crate) fn sets_the_same(&self, other: &TimelineEvent) -> bool {
        (&self.port, self.channel, self.kind) == (&other.port, other.channel, other.kind)
            && (self.kind == PROGRAM_CHANGE || self.number == other.number)
    }

    /// What the timeline is ordered by: time, and at one time the event's place among those of one instant.
    pub(crate) fn sort_key(&self) -> (Rational, InstantPlace) {
        (self.whole, InstantPlace::from_midi(self.kind as u8, self.number as u8))
    }
}

/// A rendered grid's events in time order, the scenes laid end to end as the MIDI export lays them; a track with no route
/// or a muted one is left out.
pub fn song_timeline(
    grid: &ExportedSong,
    routes: &[(TrackId, TrackOutput)],
) -> Rendered<Vec<TimelineEvent>> {
    let starts = row_starts(grid)?;
    let mut events = Vec::new();
    let mut scene_seconds = 0.0;
    for (place, row) in grid.rows.iter().enumerate() {
        let clock = RowClock::of(grid, row);
        for column in &grid.columns {
            let Some(route) = lookup(routes, &column.id) else {
                continue;
            };
            let Some(clip) = row.clip_of(column.id) else {
                continue;
            };
            if column.mute {
                continue;
            }
            let scene = ScenePlace {
                index: place,
                start: starts[place],
                seconds: scene_seconds,
                clock: &clock,
                gains: &instrument_gains(grid, row, routes, column.id)?,
            };
            events.extend(clip_timeline(clip, column, route, &scene)?);
        }
        scene_seconds += clock.seconds_at_exact(row.length()?);
    }
    events.sort_by_key(TimelineEvent::sort_key);
    Ok(events)
}

/// Where a clip's scene is: its place in the song from 0, its start in whole notes and in seconds, and its row's clock;
/// and the gain that the fades of its row set on the clip's instrument.
pub(crate) struct ScenePlace<'a> {
    pub(crate) index: usize,
    pub(crate) start: Rational,
    pub(crate) seconds: f64,
    pub(crate) clock: &'a RowClock,
    pub(crate) gains: &'a [GainChange<Rational>],
}

/// One clip of a track as events, its first play's, placed at its scene's start and timed by its row's clock, after its
/// route's openings: the program change and a built-in instrument's SCENE_STARTED; its keyswitch notes where the track's
/// instrument reads them, before the notes they change at the same instant; its notes and CC values; and, where the route
/// is heard in the mix, the gain its fades set, which a MIDI device is never sent.
pub(crate) fn clip_timeline(
    clip: &FinishedClip,
    column: &ExportedTrack,
    route: &TrackOutput,
    scene: &ScenePlace<'_>,
) -> Rendered<Vec<TimelineEvent>> {
    let ScenePlace { index, start: scene_start, seconds: scene_seconds, clock, gains } = *scene;
    let tag = ClipTag { scene: index, track: column.id, play: 0 };
    let sent_from = scene_seconds - route.early;
    let at = |time: Rational, kind: i64, number: i64, value: i64| TimelineEvent {
        whole: scene_start + time,
        seconds: sent_from + clock.seconds_at_exact(time),
        port: route.port.clone(),
        channel: route.channel,
        kind,
        number,
        value,
        tag: tag.clone(),
        switch: false,
        details: NoteDetails::default(),
    };
    let mut events = Vec::new();
    if let Some(program) = route.program {
        events.push(at(Rational::ZERO, PROGRAM_CHANGE, program, NO_VELOCITY));
    }
    if let Some(pan) = route.pan {
        events.push(at(Rational::ZERO, CONTROL_CHANGE, i64::from(PAN_CONTROL), pan));
    }
    let (notes, clip_length) = timed_events(clip)?;
    if route.sound.is_some() {
        events.push(at(Rational::ZERO, CONTROL_CHANGE, SCENE_STARTED, NO_VELOCITY));
        // The tempo the clip starts at and each change of it while the clip plays, for LFOs that follow the tempo.
        for (start, tempo) in clock.tempos() {
            let start = if *start < Rational::ZERO { Rational::ZERO } else { *start };
            if start > Rational::ZERO && start >= clip_length {
                continue;
            }
            let told = tempo_controls(*tempo);
            events.extend(told.map(|told| at(start, CONTROL_CHANGE, told.number, told.value)));
        }
    }
    for switch in column.keyswitches.events(clip, clip_length) {
        events.push(TimelineEvent {
            switch: true,
            ..at(switch.start, NOTE_ON, switch.midi_number, switch.velocity)
        });
        events.push(TimelineEvent {
            switch: true,
            ..at(switch.end, NOTE_OFF, switch.midi_number, NO_VELOCITY)
        });
    }
    let lines = heard_line_notes(clip, route, &notes);
    for note in notes.iter().chain(&lines) {
        if note.end > note.start {
            let details = note.details;
            events.push(TimelineEvent {
                details,
                ..at(note.start, NOTE_ON, note.midi_number, note.velocity)
            });
            events.push(TimelineEvent {
                details,
                ..at(note.end, NOTE_OFF, note.midi_number, NO_VELOCITY)
            });
        }
    }
    for (time, number, value) in control_events(clip, clip_length) {
        events.push(at(time, CONTROL_CHANGE, number, value));
    }
    if let Some(place) = route.place_in_mix() {
        events.extend(fade_events(gains, &place, at));
    }
    Ok(events)
}

/// The gain that fades set as events on a port's channel, each made at its time by the clip's own `at`.
fn fade_events(
    gains: &[GainChange<Rational>],
    place: &(String, i64),
    at: impl Fn(Rational, i64, i64, i64) -> TimelineEvent,
) -> Vec<TimelineEvent> {
    let event = |(time, number, value): (Rational, i64, i64)| TimelineEvent {
        port: place.0.clone(),
        channel: place.1,
        ..at(time, CONTROL_CHANGE, number, value)
    };
    fade_controls(gains).into_iter().map(event).collect()
}

/// The notes a clip's passes say their lines of Words on, which only a speech synth says: heard by a built-in
/// instrument alone, since a MIDI device or FluidSynth would sound them as notes.
fn heard_line_notes(
    clip: &FinishedClip,
    route: &TrackOutput,
    notes: &[NoteEvent],
) -> Vec<NoteEvent> {
    if route.sound.is_none() {
        return Vec::new();
    }
    line_notes(clip, notes)
}

/// The gain that fades set, as the two controllers of each change: time, number and value.
fn fade_controls(gains: &[GainChange<Rational>]) -> Vec<(Rational, i64, i64)> {
    let mut controls = Vec::new();
    for (time, gain) in gains {
        controls.extend(gain_controls(*gain).map(|told| (*time, told.number, told.value)));
    }
    controls
}
