// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The backend's two ways of running inside llamatron, each on a thread of its own, taking llamatron's requests from
//! a channel and answering through a callback (protocol/):
//!
//! - Rendering: no sound card; instruments and notes timed from zero arrive, and `Render` plays them through the very
//!   same engine and safety guard, handing back the samples, as fast as it can, for the WAV export.
//! - Sending: the real-time sender (sending.rs), sending llamatron's events on time through MIDI and the built-in
//!   synths alike.

use crate::audio::player::AudioStream;

mod input_streams;
pub mod sending;
mod spectrum_reporter;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use llamatron_core::data::Data;
use llamatron_plugin_host::shared_block::SharedBlock;
use llamatron_synthesis::drums::{self, DrumNote, HitSamples};
use llamatron_synthesis::dsp::{
    PlaySeed, MILLISECONDS_A_SECOND, NANOSECONDS_A_MILLISECOND, NANOSECONDS_A_SECOND,
};

use crate::constants::audio::STEREO;
use crate::constants::wire::event;
use crate::daemon::input_streams::{input_dropouts, take_problem, WatchedInputs};
use crate::engine::plugin_slot::PluginSlot;
use crate::engine::span::SPAN;
use crate::engine::{AudioEngine, EngineEvent, MidiEvent};
use crate::export_progress::ExportProgress;
use crate::fluid::{Fluid, FluidError};
use crate::instrument::patch::kit::Drums;
use crate::instrument::patch::{Patch, VELOCITY_STEP};
use crate::mixers::Mixers;
use crate::protocol::answers::{
    BackendAnswer, BackendError, BackendErrorKind, LoadReport, PlayStatistics, RenderReport,
};
use crate::protocol::offline::{RenderRequest, ScheduledNote, TimedMidi};
use crate::protocol::FluidSetup;

const REPORT_EVERY: Duration = Duration::from_millis(500);
/// The shortest time a load is divided by, so that two looks at once divide by nothing.
const SHORTEST_LOOK_SECONDS: f64 = 1e-9;

/// Where answers to playback go, shared by the reader and the reporter: handed to the front end running the
/// backend in its own process.
pub type OnBackendAnswer = Arc<dyn Fn(BackendAnswer) + Send + Sync>;

/// Where the backend's answers from its thread arrive: the callback the backend calls with each, and the receiver that
/// reads them in the order they came.
pub struct BackendAnswers {
    pub callback: OnBackendAnswer,
    pub receiver: Receiver<BackendAnswer>,
}

impl Default for BackendAnswers {
    /// A callback and the receiver that reads what it is handed.
    fn default() -> BackendAnswers {
        let (sent, receiver) = mpsc::channel::<BackendAnswer>();
        let sent = Mutex::new(sent);
        let callback: OnBackendAnswer = Arc::new(move |answer: BackendAnswer| {
            if let Ok(sent) = sent.lock() {
                let _ = sent.send(answer);
            }
        });
        BackendAnswers { callback, receiver }
    }
}

/// Hand an answer to playback.
pub(crate) fn tell(answers: &OnBackendAnswer, answer: BackendAnswer) {
    answers(answer);
}

/// A drum struck: the instrument's number, the note's pitch and its velocity.
pub struct DrumHitRequest {
    pub instrument: usize,
    pub pitch: f64,
    pub velocity: f64,
}

/// The drums' hits, rendered on this thread as notes arrive and kept, by instrument, pitch and velocity step, for the
/// play's seed.
#[derive(Default)]
pub struct HitStore {
    drums: HashMap<usize, Drums>,
    hits: HashMap<(usize, i64, i64), HitSamples>,
    seed: PlaySeed,
}

impl HitStore {
    /// Take a new play's seed, the hits of the play before let go, so that each is rendered again from it.
    pub fn set_play_seed(&mut self, seed: PlaySeed) {
        if seed != self.seed {
            self.hits.clear();
            self.seed = seed;
        }
    }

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
    pub fn hit(&mut self, struck: &DrumHitRequest, rate: f64) -> Option<HitSamples> {
        let DrumHitRequest { instrument, pitch, velocity } = *struck;
        let drum = self.drums.get(&instrument)?.drum(pitch)?;
        let step = velocity as i64 / VELOCITY_STEP;
        let key = (instrument, pitch.round() as i64, step);
        let seed = self.seed;
        let hit = self.hits.entry(key).or_insert_with(|| {
            drums::render_hit(&DrumNote {
                machine: drum.recipe,
                knobs: &drum.knobs,
                pitch: drum.recipe_pitch(pitch),
                velocity: (step * VELOCITY_STEP + VELOCITY_STEP / 2) as f64,
                rate,
                seed,
            })
        });
        Some(hit.clone())
    }
}

/// An instrument's sound, sent as the set's data, compiled for a rate.
pub(crate) fn compiled_patch(sound: &Data, rate: f64) -> Box<Patch> {
    Box::new(Patch::compiled(sound, rate))
}

/// The song's mixers, sent as the set's data, compiled for a rate.
pub(crate) fn compiled_mixers(mixers: &Data, rate: f64) -> Box<Mixers> {
    Box::new(Mixers::compiled(mixers, rate))
}

/// FluidSynth loaded as playback asks, for a rate.
pub(crate) fn loaded_fluid(settings: &FluidSetup, rate: f64) -> Result<Box<Fluid>, FluidError> {
    let fluid = Fluid::load(&settings.library, &settings.soundfont, rate, settings.gain)?;
    log::info!("FluidSynth ready with {}", settings.soundfont);
    Ok(Box::new(fluid))
}

/// The answer that FluidSynth could not be loaded, and why.
pub(crate) fn fluid_failure(problem: &FluidError) -> BackendError {
    log::error!("{problem}");
    BackendError { kind: BackendErrorKind::FluidSynth, reason: problem.to_string() }
}

/// Report the load every half second: the share of the time the callback was busy, its longest chunk against its budget,
/// what the window shows of dropouts, how often the safety guard has muted the output, and whether the output has gone;
/// and, once, what is wrong with a sound input; until the sender closes, which lets go of its end of the channel.
fn start_reporter(
    player: &AudioStream,
    inputs: WatchedInputs,
    answers: OnBackendAnswer,
    closed: Receiver<()>,
) -> std::thread::JoinHandle<()> {
    let statistics = player.statistics.clone();
    let output = player.output.clone();
    let (buffer, rate) = (player.buffer.clone(), player.rate);
    std::thread::spawn(move || {
        let mut last_busy = statistics.busy_ns.load(Ordering::Relaxed);
        let mut last_time = crate::audio::clock::now();
        while closed.recv_timeout(REPORT_EVERY) == Err(RecvTimeoutError::Timeout) {
            let now = crate::audio::clock::now();
            let busy = statistics.busy_ns.load(Ordering::Relaxed);
            let load = (busy - last_busy) as f64
                / NANOSECONDS_A_SECOND
                / (now - last_time).max(SHORTEST_LOOK_SECONDS);
            let peak = statistics.window_longest_ns.swap(0, Ordering::Relaxed) as f64
                / NANOSECONDS_A_SECOND
                / (buffer.chunk() as f64 / rate);
            last_busy = busy;
            last_time = now;
            let report = LoadReport {
                load,
                peak,
                voices: statistics.voices.load(Ordering::Relaxed),
                dropouts: statistics.stream_errors.load(Ordering::Relaxed)
                    + input_dropouts(&inputs),
                late_notes: statistics.late.load(Ordering::Relaxed),
                mutes: statistics.mutes.load(Ordering::Relaxed),
                has_lost_output: statistics.has_lost_output(output.as_ref()),
            };
            tell(&answers, BackendAnswer::Load(report));
            if let Some(problem) = take_problem(&inputs) {
                tell(&answers, BackendAnswer::Input(problem));
            }
        }
    })
}

/// The audio callback's timing over the whole run.
pub(crate) fn statistics_of(player: &AudioStream) -> PlayStatistics {
    let statistics = &player.statistics;
    let count = |counter: &std::sync::atomic::AtomicU64| counter.load(Ordering::Relaxed);
    PlayStatistics {
        rate: player.rate,
        block: player.buffer.chunk(),
        delay_ms: player.delay * MILLISECONDS_A_SECOND,
        chunks: count(&statistics.chunks),
        underflows: count(&statistics.stream_errors),
        late_notes: count(&statistics.late),
        longest_callback_ms: count(&statistics.longest_ns) as f64 / NANOSECONDS_A_MILLISECOND,
        p99_callback_ms: statistics.p99_ms(),
        budget_ms: player.buffer.chunk() as f64 / player.rate * MILLISECONDS_A_SECOND,
        failures: count(&statistics.failures),
        runaways: count(&statistics.runaways),
        faults: count(&statistics.faults),
        dropped_notes: count(&statistics.dropped),
    }
}

/// Render notes timed from zero into WAV files as playback asks, with no sound card, saying how far it has got, until
/// told to close, the export is cancelled, or playback's side of the channel goes.
pub fn render(
    rate: f64,
    answers: &OnBackendAnswer,
    requests: &Receiver<RenderRequest>,
    progress: &ExportProgress,
) -> i32 {
    log::info!("rendering at {rate} Hz");
    let mut renderer = OfflineRenderer {
        rate,
        engine: AudioEngine::offline(rate),
        hits: HitStore::default(),
        progress: progress.clone(),
    };
    while let Ok(request) = requests.recv() {
        if progress.is_cancelled() {
            return 0;
        }
        match request {
            RenderRequest::Close => return 0,
            RenderRequest::PlaySeed(seed) => renderer.set_play_seed(seed),
            RenderRequest::Instrument { number, sound } => renderer.set_instrument(number, &sound),
            RenderRequest::Mixers(mixers) => renderer.set_mixers(&mixers),
            RenderRequest::Notes(notes) => renderer.schedule_notes(&notes),
            RenderRequest::SoundFont(settings) => tell(answers, renderer.set_soundfont(&settings)),
            RenderRequest::Plugin { slot, block } => renderer.set_plugin(slot, &block),
            RenderRequest::Midi(midi) => renderer.schedule_midi(&midi),
            RenderRequest::Render { seconds } => tell(answers, renderer.render_samples(seconds)),
        }
    }
    0
}

/// The engine that renders offline, its drums' hits, its sample rate and the export's progress, taking playback's
/// requests one by one.
struct OfflineRenderer {
    rate: f64,
    engine: AudioEngine,
    hits: HitStore,
    progress: ExportProgress,
}

impl OfflineRenderer {
    /// The seed of the export's sound, for the instruments, the mixers and the drums' hits sent after it.
    fn set_play_seed(&mut self, seed: PlaySeed) {
        self.engine.set_play_seed(seed);
        self.hits.set_play_seed(seed);
    }

    /// An instrument's sound, compiled for this rate, for the engine and the drums.
    fn set_instrument(&mut self, number: usize, sound: &Data) {
        let patch = compiled_patch(sound, self.rate);
        self.hits.set_instrument(number, &patch);
        self.engine.set_instrument(number, patch);
    }

    /// The song's mixers, compiled for this rate.
    fn set_mixers(&mut self, mixers: &Data) {
        self.engine.set_mixers(compiled_mixers(mixers, self.rate));
    }

    /// Notes timed from zero, each a drum's hit rendered where it strikes one, until the export is cancelled.
    fn schedule_notes(&mut self, notes: &[ScheduledNote]) {
        for note in notes {
            if self.progress.is_cancelled() {
                return;
            }
            let hit = if note.kind == event::NOTE_ON {
                let struck = DrumHitRequest {
                    instrument: note.instrument,
                    pitch: note.pitch,
                    velocity: note.velocity,
                };
                self.hits.hit(&struck, self.rate)
            } else {
                None
            };
            self.engine.schedule(EngineEvent {
                sample: (note.seconds * self.rate).round() as i64,
                order: 0,
                kind: note.kind,
                instrument: note.instrument,
                pitch: note.pitch,
                velocity: note.velocity,
                hit,
                lands_before: 0,
                details: note.details,
            });
        }
    }

    /// The SoundFont player, answering whether it is ready.
    fn set_soundfont(&mut self, settings: &FluidSetup) -> BackendAnswer {
        match loaded_fluid(settings, self.rate) {
            Ok(fluid) => {
                self.engine.set_fluid(fluid);
                BackendAnswer::SoundFontReady
            }
            Err(problem) => BackendAnswer::Failed(fluid_failure(&problem)),
        }
    }

    /// A plugin's slot played through its process's block, which an export waits for span by span; a block that cannot
    /// be opened leaves the slot silent.
    fn set_plugin(&mut self, slot: usize, block: &Path) {
        match SharedBlock::open(block) {
            Ok(block) => self.engine.set_plugin(slot, Some(Box::new(PluginSlot::new(block)))),
            Err(problem) => log::warn!("a plugin's block could not be opened: {problem}"),
        }
    }

    /// MIDI messages timed from zero, for the SoundFont player and the plugins.
    fn schedule_midi(&mut self, midi: &[TimedMidi]) {
        for message in midi {
            self.engine.schedule_midi(MidiEvent {
                sample: (message.seconds * self.rate).round() as i64,
                order: 0,
                target: message.target,
                status: message.status,
                first: message.first,
                second: message.second,
            });
        }
    }

    /// Everything scheduled rendered, answering with the samples; the engine then starts afresh, from the same play's
    /// seed.
    fn render_samples(&mut self, seconds: f64) -> BackendAnswer {
        let answer = render_seconds(&mut self.engine, seconds, &self.progress);
        self.engine = AudioEngine::offline(self.rate);
        self.engine.set_play_seed(self.hits.seed);
        answer
    }
}

/// Render everything scheduled in an engine for some seconds, answering with the samples, left and right in turn,
/// their loudest, the voices and faults the safety guard stopped, the instruments that failed, the notes no voice was
/// left for, and whether it ended muting the output. It renders a span at a time, saying after each how much is
/// rendered, and stops at the span an export was cancelled in, the samples after it left silent.
fn render_seconds(
    engine: &mut AudioEngine,
    seconds: f64,
    progress: &ExportProgress,
) -> BackendAnswer {
    let frames = (seconds * engine.rate).ceil() as usize;
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    let mut done = 0;
    for (left, right) in left.chunks_mut(SPAN).zip(right.chunks_mut(SPAN)) {
        if progress.is_cancelled() {
            break;
        }
        engine.render(done as i64, left, right);
        done += left.len();
        progress.advance_to(Duration::from_secs_f64(done as f64 / engine.rate));
    }
    let samples: Vec<f32> = left.into_iter().zip(right).flat_map(<[f32; STEREO]>::from).collect();
    let peak = samples.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
    BackendAnswer::Rendered(RenderReport {
        frames,
        peak: peak as f64,
        runaways: engine.counts.runaways,
        faults: engine.guard.faults,
        failures: engine.counts.failures,
        dropped_notes: engine.counts.dropped_notes,
        is_muted: engine.guard.is_muted(),
        samples,
    })
}
