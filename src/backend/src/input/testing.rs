// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests connect in place of a sound input and the hardware synth plugged into it: a stream of its own on the
//! shared clock, at a rate and on inputs a test names, in which a synth plays the notes a silent sender's MIDI port was
//! sent, a time after each.

use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use llamatron_midi::{CHANNEL_MASK, CONTROL_CHANGE, ENDING_CONTROLS, KIND_MASK, NOTE_OFF, NOTE_ON};

use super::slot::InputClock;
use super::{CapturedWriter, InputState};
use crate::audio::clock;
use crate::audio::player::SILENT_RATE;
use crate::engine::span::SPAN;
use crate::input::stream::TakenChannels;
use crate::protocol::live::PlayedInput;

/// The level a stand-in synth plays at, and concert pitch: its note number and its frequency in hertz, twelve notes an
/// octave.
const LEVEL: f64 = 0.25;
/// What an interface brings while nothing is played into it: far too quiet to hear, but never complete silence.
const NOISE: f32 = 1.0e-7;
const CONCERT_NOTE: f64 = 69.0;
const CONCERT_HERTZ: f64 = 440.0;
const NOTES_AN_OCTAVE: f64 = 12.0;
/// How much longer than its chunk a stand-in input says it takes, in seconds, so that a computer busy with other tests
/// loses none of its sound.
const SPARE_SECONDS: f64 = 0.05;

/// A hardware synth a test plugs in: the MIDI port and channel, from 0, it listens on, the input it plays into, from 0,
/// and how long after a note is sent it sounds, in seconds.
#[derive(Clone, Debug)]
pub struct StandInSynth {
    pub port: String,
    pub channel: u8,
    pub input: usize,
    pub latency: f64,
}

/// A sound input a test connects: its id, how many inputs it has, the sample rate it names, how many times faster its
/// clock runs than that, and the synths plugged into it.
#[derive(Clone, Debug)]
pub struct StandInInput {
    pub id: String,
    pub inputs: usize,
    pub rate: f64,
    pub speed: f64,
    pub synths: Vec<StandInSynth>,
}

/// A message a silent sender's MIDI port was sent: the port, the moment, and the bytes.
type SentMessage = (String, f64, Vec<u8>);

static CONNECTED: Mutex<Vec<StandInInput>> = Mutex::new(Vec::new());
static SENT: Mutex<Vec<SentMessage>> = Mutex::new(Vec::new());
/// The inputs that are open, by their ids, with what each tells the daemon.
static OPEN: Mutex<Vec<(String, Arc<InputState>)>> = Mutex::new(Vec::new());

/// Connect these inputs alone for the rest of a test's run.
pub fn connect(inputs: Vec<StandInInput>) {
    *CONNECTED.lock().unwrap_or_else(PoisonError::into_inner) = inputs;
}

/// Unplug an input, by its id, as an interface is unplugged: an open stream on it ends.
pub fn unplug(id: &str) {
    CONNECTED.lock().unwrap_or_else(PoisonError::into_inner).retain(|input| input.id != id);
    for (_, state) in
        OPEN.lock().unwrap_or_else(PoisonError::into_inner).iter().filter(|open| open.0 == id)
    {
        state.end();
    }
}

/// Lose some of an open input's sound, as a computer that is too busy loses it.
pub fn drop_out(id: &str) {
    for (_, state) in
        OPEN.lock().unwrap_or_else(PoisonError::into_inner).iter().filter(|open| open.0 == id)
    {
        state.count_dropout();
    }
}

/// How many streams are open on an input, by its id.
pub fn open_streams(id: &str) -> usize {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner).iter().filter(|open| open.0 == id).count()
}

/// Every message a silent sender's MIDI ports were sent since the run began: the port, the moment and the bytes.
pub fn sent_messages() -> Vec<SentMessage> {
    SENT.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Note a message a silent sender's MIDI port was sent, for a synth that listens there.
pub(crate) fn hear(port: &str, moment: f64, data: &[u8]) {
    let mut sent = SENT.lock().unwrap_or_else(PoisonError::into_inner);
    sent.push((port.to_string(), moment, data.to_vec()));
}

/// Take back what a port was sent for a moment still to come.
pub(crate) fn forget_after(port: &str, now: f64) {
    let mut sent = SENT.lock().unwrap_or_else(PoisonError::into_inner);
    sent.retain(|(each, moment, _)| each != port || *moment <= now);
}

/// A note a stand-in synth plays: its frequency, and the moments it starts and ends at.
struct StandInNote {
    number: u8,
    hertz: f64,
    start: f64,
    end: f64,
}

impl StandInNote {
    /// The note at a moment, a sine.
    fn sample(&self, moment: f64) -> f64 {
        let is_down = self.start <= moment && moment < self.end;
        f64::from(u8::from(is_down)) * LEVEL * (TAU * self.hertz * (moment - self.start)).cos()
    }
}

impl StandInSynth {
    /// The notes it was sent that sound at a moment or later.
    fn notes_from(&self, sent: &[SentMessage], from: f64) -> Vec<StandInNote> {
        let mut heard: Vec<&SentMessage> = sent
            .iter()
            .filter(|(port, _, data)| *port == self.port && data[0] & CHANNEL_MASK == self.channel)
            .collect();
        heard.sort_by(|first, second| first.1.total_cmp(&second.1));
        let mut notes: Vec<StandInNote> = Vec::new();
        for (_, at, data) in heard {
            let at = at + self.latency;
            let [status, number, velocity] = data.as_slice() else { continue };
            if status & KIND_MASK == NOTE_ON && *velocity > 0 {
                let above = (f64::from(*number) - CONCERT_NOTE) / NOTES_AN_OCTAVE;
                let hertz = CONCERT_HERTZ * above.exp2();
                notes.push(StandInNote { number: *number, hertz, start: at, end: f64::INFINITY });
            } else if matches!(status & KIND_MASK, NOTE_ON | NOTE_OFF) {
                for note in notes.iter_mut().filter(|note| note.number == *number) {
                    note.end = note.end.min(at);
                }
            } else if status & KIND_MASK == CONTROL_CHANGE && ENDING_CONTROLS.contains(number) {
                for note in &mut notes {
                    note.end = note.end.min(at);
                }
            }
        }
        notes.retain(|note| note.end > from);
        notes
    }
}

impl StandInInput {
    /// The notes its synths play that sound at a moment or later, each with the input it plays into.
    fn notes_from(&self, from: f64) -> Vec<(usize, StandInNote)> {
        let sent = SENT.lock().unwrap_or_else(PoisonError::into_inner);
        let of_synth = |synth: &StandInSynth| {
            let input = synth.input;
            synth.notes_from(&sent, from).into_iter().map(move |note| (input, note))
        };
        self.synths.iter().flat_map(of_synth).collect()
    }
}

/// An open stand-in input: a thread that captures a chunk at a time at its own pace, until it is dropped.
pub(crate) struct StandInStream {
    id: String,
    state: Arc<InputState>,
    running: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl StandInStream {
    /// Open the input a test connected by the id asked for, with its rate and whose clock it runs on; none where no test
    /// connected it.
    pub(crate) fn start(
        input: &PlayedInput,
        mut writer: CapturedWriter,
    ) -> Option<(StandInStream, f64, InputClock)> {
        let connected = CONNECTED.lock().unwrap_or_else(PoisonError::into_inner);
        let stand_in = connected.iter().find(|each| each.id == input.device.id)?.clone();
        let (id, state) = (stand_in.id.clone(), writer.state().clone());
        OPEN.lock().unwrap_or_else(PoisonError::into_inner).push((id.clone(), state.clone()));
        let running = Arc::new(AtomicBool::new(true));
        let is_running = running.clone();
        let clock = match stand_in.rate == SILENT_RATE && stand_in.speed == 1.0 {
            true => InputClock::OfOutput,
            false => InputClock::Own,
        };
        let rate = stand_in.rate;
        let taken = TakenChannels { all: stand_in.inputs, first: input.first, count: input.count };
        let thread = std::thread::spawn(move || {
            let frame_seconds = 1.0 / (stand_in.rate * stand_in.speed);
            let pace = SPAN as f64 * frame_seconds;
            let mut chunk_start = clock::now();
            while is_running.load(Ordering::Relaxed) && !writer.state().has_ended() {
                let wait = chunk_start + pace - clock::now();
                if wait > 0.0 {
                    std::thread::sleep(Duration::from_secs_f64(wait));
                }
                let notes = stand_in.notes_from(chunk_start);
                let sound = |moment: f64, channel: usize| {
                    let playing = notes.iter().filter(|(input, _)| *input == channel);
                    playing.map(|(_, note)| note.sample(moment)).sum::<f64>() as f32 + NOISE
                };
                let frames = (0..SPAN).map(|place| {
                    let moment = chunk_start + place as f64 * frame_seconds;
                    taken.frame(|channel| sound(moment, channel))
                });
                writer.write(frames, chunk_start, pace + SPARE_SECONDS);
                chunk_start += pace;
            }
        });
        let stream = StandInStream { id, state, running, thread: Some(thread) };
        Some((stream, rate, clock))
    }
}

impl Drop for StandInStream {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|(id, state)| *id != self.id || !Arc::ptr_eq(state, &self.state));
    }
}
