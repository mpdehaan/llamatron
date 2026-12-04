// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The backend's two ways of running inside llamatron, each on a thread of its own, reading llamatron's messages from
//! an inbox (protocol.rs):
//!
//! - Rendering: no sound card; instruments and notes timed from zero arrive, and `render` plays them through the very
//!   same engine and safety guard into a WAV file, as fast as it can, for the WAV export.
//! - Sending: the real-time sender (sending.rs), sending llamatron's events on time through MIDI and the built-in
//!   synths alike.

use crate::audio::player::Player;
use crate::audio::wav;
pub mod sending;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use llamatron_names::wire::{self, event};
use rmpv::Value;

use crate::drums::{self, DrumNote, Hit};
use crate::dsp::{MILLISECONDS_A_SECOND, NANOSECONDS_A_MILLISECOND, NANOSECONDS_A_SECOND};
use crate::engine::{Engine, Event, MidiEvent};
use crate::fluid::{Fluid, FluidProblem};
use crate::instrument::patch::kit::Drums;
use crate::instrument::patch::{Patch, VELOCITY_STEP};
use crate::mixers::Mixers;
use crate::protocol::values::as_number;
use crate::protocol::{self, mapping, message};

const REPORT_EVERY: Duration = Duration::from_millis(500);
const OFFLINE_CHUNK: usize = 128;
/// FluidSynth's gain where the tracker gives none, the one its own process played at.
pub const FLUID_GAIN: f64 = 0.55;
/// Where each field stands in the tracker's messages: a note's when, kind, instrument, pitch and velocity; a MIDI
/// event's when, status and two data bytes; a sound's place after its message's name and instrument; FluidSynth's
/// library, SoundFont and gain; and a render's seconds after its path.
const NOTE_INSTRUMENT_PLACE: usize = 2;
const NOTE_PITCH_PLACE: usize = 3;
const NOTE_VELOCITY_PLACE: usize = 4;
const MIDI_FIRST_PLACE: usize = 2;
const MIDI_SECOND_PLACE: usize = 3;
const SOUND_PLACE: usize = 2;
const SOUNDFONT_PLACE: usize = 2;
const FLUID_GAIN_PLACE: usize = 3;
const RENDER_SECONDS_PLACE: usize = 2;
/// A MIDI byte's highest value.
const BYTE_TOP: f64 = 255.0;
/// The shortest time a load is divided by, so that two looks at once divide by nothing.
const SHORTEST_LOOK_SECONDS: f64 = 1e-9;

/// Where messages to the tracker go, shared by the reader and the reporter: written to the daemon's standard output, or
/// handed to a front end running the backend in its own process.
pub type Output = Arc<dyn Fn(&Value) + Send + Sync>;

/// Hand a message to the tracker.
pub fn tell(output: &Output, message: &Value) {
    output(message);
}

/// A drum struck: the instrument's number, the note's pitch and its velocity.
pub struct Struck {
    pub instrument: usize,
    pub pitch: f64,
    pub velocity: f64,
}

/// The drums' hits, rendered on this thread as notes arrive and kept, by instrument, pitch and velocity step.
#[derive(Default)]
pub struct HitStore {
    drums: HashMap<usize, Drums>,
    hits: HashMap<(usize, i64, i64), Hit>,
}

impl HitStore {
    pub fn set_instrument(&mut self, number: usize, patch: &Patch) {
        self.hits.retain(|key, _| key.0 != number);
        match patch.drums() {
            Some(drums) => {
                self.drums.insert(number, drums.clone());
            }
            None => {
                self.drums.remove(&number);
            }
        }
    }

    /// A drum's hit for a note, its tone rendered at the middle of the velocity's eighth, or None for an instrument of no
    /// drums and a note that no voice of a kit answers.
    pub fn hit(&mut self, struck: &Struck, rate: f64) -> Option<Hit> {
        let Struck {
            instrument,
            pitch,
            velocity,
        } = *struck;
        let drum = self.drums.get(&instrument)?.drum(pitch)?;
        let step = velocity as i64 / VELOCITY_STEP;
        let key = (instrument, pitch.round() as i64, step);
        let hit = self.hits.entry(key).or_insert_with(|| {
            drums::render_hit(&DrumNote {
                machine: drum.recipe,
                knobs: &drum.knobs,
                pitch: drum.recipe_pitch(pitch),
                velocity: (step * VELOCITY_STEP + VELOCITY_STEP / 2) as f64,
                rate,
            })
        });
        Some(hit.clone())
    }
}

/// A note as the tracker sends it: (seconds, kind, instrument, pitch, velocity).
struct Note {
    when: f64,
    kind: i64,
    instrument: usize,
    pitch: f64,
    velocity: f64,
}

fn notes_of(value: Option<&Value>) -> Vec<Note> {
    let Some(list) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|note| {
            let items = note.as_array()?;
            let number = |place: usize| items.get(place).and_then(as_number);
            Some(Note {
                when: number(0)?,
                kind: number(1)? as i64,
                instrument: number(NOTE_INSTRUMENT_PLACE)? as usize,
                pitch: number(NOTE_PITCH_PLACE)?,
                velocity: number(NOTE_VELOCITY_PLACE).unwrap_or(0.0),
            })
        })
        .collect()
}

pub(crate) fn kind_of(message: &Value) -> &str {
    message
        .as_array()
        .and_then(|items| items.first())
        .and_then(Value::as_str)
        .unwrap_or("")
}

pub(crate) fn item(message: &Value, place: usize) -> Option<&Value> {
    message.as_array().and_then(|items| items.get(place))
}

/// A MIDI message for FluidSynth as the tracker sends it: (seconds, status, first, second).
struct Midi {
    when: f64,
    status: u8,
    first: u8,
    second: u8,
}

fn midi_of(value: Option<&Value>) -> Vec<Midi> {
    let Some(list) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|midi| {
            let items = midi.as_array()?;
            let number = |place: usize| items.get(place).and_then(as_number);
            let byte = |place: usize| number(place).map(|whole| whole.clamp(0.0, BYTE_TOP) as u8);
            Some(Midi {
                when: number(0)?,
                status: byte(1)?,
                first: byte(MIDI_FIRST_PLACE).unwrap_or(0),
                second: byte(MIDI_SECOND_PLACE).unwrap_or(0),
            })
        })
        .collect()
}

/// FluidSynth made ready from a soundfont message: its library, its SoundFont and its gain.
fn fluid_of(received: &Value, rate: f64) -> Result<Box<Fluid>, FluidProblem> {
    let library = item(received, 1).and_then(Value::as_str).unwrap_or("");
    let soundfont = item(received, SOUNDFONT_PLACE)
        .and_then(Value::as_str)
        .unwrap_or("");
    let gain = item(received, FLUID_GAIN_PLACE)
        .and_then(as_number)
        .unwrap_or(FLUID_GAIN);
    let fluid = Fluid::load(library, soundfont, rate, gain)?;
    log::info!("FluidSynth ready with {soundfont}");
    Ok(Box::new(fluid))
}

fn failed_fluid(problem: &FluidProblem) -> Value {
    log::error!("{problem}");
    message(
        wire::FAILED,
        vec![wire::FLUIDSYNTH.into(), problem.to_string().into()],
    )
}

/// Report the load every half second: the share of the time the callback was busy, its longest chunk against its budget,
/// and what the tracker's screen shows of dropouts.
pub(crate) fn start_reporter(
    player: &Player,
    output: Output,
    reporting: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    let statistics = player.statistics.clone();
    let budget = player.block as f64 / player.rate;
    std::thread::spawn(move || {
        let mut last_busy = statistics.busy_ns.load(Ordering::Relaxed);
        let mut last_time = crate::audio::clock::now();
        while reporting.load(Ordering::Relaxed) {
            std::thread::sleep(REPORT_EVERY);
            let now = crate::audio::clock::now();
            let busy = statistics.busy_ns.load(Ordering::Relaxed);
            let load = (busy - last_busy) as f64
                / NANOSECONDS_A_SECOND
                / (now - last_time).max(SHORTEST_LOOK_SECONDS);
            let peak = statistics.window_longest_ns.swap(0, Ordering::Relaxed) as f64
                / NANOSECONDS_A_SECOND
                / budget;
            last_busy = busy;
            last_time = now;
            let report = mapping(vec![
                (wire::LOAD, load.into()),
                (wire::PEAK, peak.into()),
                (
                    wire::VOICES,
                    statistics.voices.load(Ordering::Relaxed).into(),
                ),
                (
                    wire::DROPOUTS,
                    statistics.stream_errors.load(Ordering::Relaxed).into(),
                ),
                (
                    wire::LATE_NOTES,
                    statistics.late.load(Ordering::Relaxed).into(),
                ),
                (wire::MUTED, statistics.muted.load(Ordering::Relaxed).into()),
            ]);
            tell(&output, &message(wire::LOAD, vec![report]));
        }
    })
}

pub(crate) fn statistics_of(player: &Player) -> Value {
    let statistics = &player.statistics;
    let count =
        |counter: &std::sync::atomic::AtomicU64| Value::from(counter.load(Ordering::Relaxed));
    mapping(vec![
        (wire::RATE, player.rate.into()),
        (wire::BLOCK, (player.block as u64).into()),
        (
            wire::DELAY_MS,
            (player.delay * MILLISECONDS_A_SECOND).into(),
        ),
        (wire::CHUNKS, count(&statistics.chunks)),
        (wire::UNDERFLOWS, count(&statistics.stream_errors)),
        (wire::LATE_NOTES, count(&statistics.late)),
        (
            wire::LONGEST_CALLBACK_MS,
            (statistics.longest_ns.load(Ordering::Relaxed) as f64 / NANOSECONDS_A_MILLISECOND)
                .into(),
        ),
        (wire::P99_CALLBACK_MS, statistics.p99_ms().into()),
        (
            wire::BUDGET_MS,
            (player.block as f64 / player.rate * MILLISECONDS_A_SECOND).into(),
        ),
        (wire::FAILURES, count(&statistics.failures)),
        (wire::RUNAWAYS, count(&statistics.runaways)),
        (wire::FAULTS, count(&statistics.faults)),
        (wire::DROPPED_NOTES, count(&statistics.dropped)),
    ])
}

/// Render notes timed from zero into WAV files as the tracker asks, with no sound card.
pub fn render(rate: f64, output: &Output, input: &mut dyn protocol::Inbox) -> i32 {
    log::info!("rendering at {rate} Hz");
    let mut renderer = OfflineRenderer {
        rate,
        engine: Engine::new(rate, None),
        hits: HitStore::default(),
    };
    loop {
        let received = match input.next_message() {
            Ok(Some(received)) => received,
            Ok(None) => return 0,
            Err(problem) => {
                log::error!("could not read the tracker's message: {problem}");
                return 1;
            }
        };
        match kind_of(&received) {
            wire::CLOSE => return 0,
            wire::INSTRUMENT => renderer.set_instrument(&received),
            wire::MIXERS => renderer.set_mixers(&received),
            wire::NOTES => renderer.schedule_notes(&received),
            wire::SOUNDFONT => tell(output, &renderer.set_soundfont(&received)),
            wire::MIDI => renderer.schedule_midi(&received),
            wire::RENDER => tell(output, &renderer.render_wav(&received)),
            other => log::warn!("a message of a kind the daemon does not know: {other}"),
        }
    }
}

/// The engine that renders offline, its drums' hits and its sample rate, taking the tracker's messages one by one.
struct OfflineRenderer {
    rate: f64,
    engine: Engine,
    hits: HitStore,
}

impl OfflineRenderer {
    /// An instrument's sound, compiled for this rate, for the engine and the drums.
    fn set_instrument(&mut self, received: &Value) {
        let number = item(received, 1).and_then(as_number).unwrap_or(-1.0);
        if number < 0.0 {
            return;
        }
        let sound = item(received, SOUND_PLACE).unwrap_or(&Value::Nil);
        let patch = Box::new(Patch::compiled(sound, self.rate));
        self.hits.set_instrument(number as usize, &patch);
        self.engine.set_instrument(number as usize, patch);
    }

    /// The song's mixers, compiled for this rate.
    fn set_mixers(&mut self, received: &Value) {
        let spec = item(received, 1).unwrap_or(&Value::Nil);
        self.engine
            .set_mixers(Box::new(Mixers::compiled(spec, self.rate)));
    }

    /// Notes timed from zero, each a drum's hit rendered where it strikes one.
    fn schedule_notes(&mut self, received: &Value) {
        for note in notes_of(item(received, 1)) {
            let hit = if note.kind == event::NOTE_ON {
                let struck = Struck {
                    instrument: note.instrument,
                    pitch: note.pitch,
                    velocity: note.velocity,
                };
                self.hits.hit(&struck, self.rate)
            } else {
                None
            };
            self.engine.schedule(Event {
                sample: (note.when * self.rate).round() as i64,
                order: 0,
                kind: note.kind,
                instrument: note.instrument,
                pitch: note.pitch,
                velocity: note.velocity,
                hit,
            });
        }
    }

    /// The SoundFont player, answering whether it is ready.
    fn set_soundfont(&mut self, received: &Value) -> Value {
        match fluid_of(received, self.rate) {
            Ok(fluid) => {
                self.engine.set_fluid(fluid);
                message(wire::SOUNDFONT_READY, vec![])
            }
            Err(problem) => failed_fluid(&problem),
        }
    }

    /// MIDI messages timed from zero, for the SoundFont player.
    fn schedule_midi(&mut self, received: &Value) {
        for midi in midi_of(item(received, 1)) {
            self.engine.schedule_midi(MidiEvent {
                sample: (midi.when * self.rate).round() as i64,
                order: 0,
                status: midi.status,
                first: midi.first,
                second: midi.second,
            });
        }
    }

    /// Everything scheduled rendered into a WAV file, answering what was written; the engine then starts afresh.
    fn render_wav(&mut self, received: &Value) -> Value {
        let path = item(received, 1)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let seconds = item(received, RENDER_SECONDS_PLACE)
            .and_then(as_number)
            .unwrap_or(0.0);
        let answer = render_file(&mut self.engine, &path, seconds);
        self.engine = Engine::new(self.rate, None);
        answer
    }
}

fn render_file(engine: &mut Engine, path: &str, seconds: f64) -> Value {
    let frames = (seconds * engine.rate).ceil() as usize;
    let (mut left, mut right) = (Vec::with_capacity(frames), Vec::with_capacity(frames));
    let (mut chunk_left, mut chunk_right) = (vec![0.0; OFFLINE_CHUNK], vec![0.0; OFFLINE_CHUNK]);
    let mut start = 0;
    while start < frames {
        engine.render(start as i64, &mut chunk_left, &mut chunk_right);
        let take = OFFLINE_CHUNK.min(frames - start);
        left.extend_from_slice(&chunk_left[..take]);
        right.extend_from_slice(&chunk_right[..take]);
        start += OFFLINE_CHUNK;
    }
    let peak = left
        .iter()
        .chain(right.iter())
        .fold(0.0_f32, |most, sample| most.max(sample.abs()));
    if let Err(problem) = wav::write_stereo(path, engine.rate as u32, &left, &right) {
        log::error!("could not write the rendered file: {problem}");
        return message(
            wire::FAILED,
            vec![wire::WRITE.into(), problem.to_string().into()],
        );
    }
    let counts = engine.counts;
    message(
        wire::RENDERED,
        vec![mapping(vec![
            (wire::FRAMES, (frames as u64).into()),
            (wire::PEAK, (peak as f64).into()),
            (wire::RUNAWAYS, counts.runaways.into()),
            (wire::FAULTS, engine.guard.faults.into()),
        ])],
    )
}
