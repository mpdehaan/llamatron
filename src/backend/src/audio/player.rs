// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine behind the sound card's stream, through cpal (CoreAudio on macOS, ALSA on Linux).
//!
//! The audio callback owns the engine. Each chunk it learns when the chunk's first sample reaches the speakers, on the
//! same clock as the notes' times (clock.rs), and places every note that has arrived at the sample its time falls on, plus
//! the delay every instrument is held back by: the stream's own output latency and one chunk, so that a note sent at its
//! time is never late. Commands arrive through two lock-free queues, one for the reader thread and one for the sender's,
//! so that neither ever waits on the other; what the engine lets go of
//! leaves through another, for the housekeeper to free. The callback never allocates, never waits on a lock, and catches
//! any panic at its edge, playing silence and counting a failure, so that the stream never stops. A silent stream, as
//! tests and tools play, runs the same callback on a clock of its own and throws its sound away.

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use llamatron_math::constants::units;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::dsp::{whole_sample, PlaySeed, MOST_FRAMES};
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::audio::clock;
use crate::constants::audio::STEREO;
use crate::engine::metering::OutputTap;
use crate::engine::plugin_slot::PluginSlot;
use crate::engine::span::SPAN;
use crate::engine::{AudioEngine, EngineEvent, MidiEvent, MidiTarget, Trash};
use crate::fluid::Fluid;
use crate::instrument::patch::Patch;
use crate::mixers::Mixers;
use crate::protocol::answers::BackendErrorKind;
use crate::protocol::live::{PlayedDevice, PlayedOutput, SoundOutput};

/// The percentile of callback times reported, the 99th, out of a hundred; and how long the player idles between looks
/// while nothing plays, in milliseconds.
const PERCENTILE: u64 = 99;
const PERCENT: u64 = units::PERCENT as u64;
const IDLE_MILLISECONDS: u64 = 2;

const COMMANDS: usize = 1 << 16;
/// The reader's queue, which carries only instruments and the sampler, a few at a time.
const ORDERS: usize = 1 << 10;
const TRASH: usize = 1 << 12;
const FIRST_CALLBACK_SECONDS: f64 = 3.0;
const HOUSEKEEPING: Duration = Duration::from_millis(50);
/// The callback's time is counted in a histogram of these steps, for the 99th percentile.
const HISTOGRAM_STEP_NS: u64 = 10_000;
const HISTOGRAM_BINS: usize = 1000;
/// A silent stream's rate, and its latency in seconds: its chunk is heard by no one, so as soon as it is filled.
const SILENT_RATE: f64 = 48_000.0;
const SILENT_LATENCY: f64 = 0.0;

/// What the reader thread asks of the callback.
pub enum AudioCommand {
    Note {
        when: f64,
        kind: i64,
        instrument: usize,
        pitch: f64,
        velocity: f64,
        hit: Option<HitSamples>,
        details: NoteDetails,
    },
    Forget {
        when: f64,
        first: usize,
        last: usize,
    },
    Instrument {
        number: usize,
        patch: Box<Patch>,
    },
    /// The seed of a new play's sound, for the instruments and mixers that come after it.
    PlaySeed(PlaySeed),
    /// The song's mixers, compiled off the audio thread.
    Mixers(Box<Mixers>),
    Fluid(Box<Fluid>),
    /// The tap on the output a meter shows, in place of the one before; or none.
    Tap(Option<Box<OutputTap>>),
    /// A plugin put in a slot, opened off the audio thread, or the slot emptied.
    Plugin {
        slot: usize,
        plugin: Option<Box<PluginSlot>>,
    },
    Midi {
        when: f64,
        target: MidiTarget,
        status: u8,
        first: u8,
        second: u8,
    },
    ForgetMidi {
        when: f64,
        target: MidiTarget,
    },
    /// Every fade's gain heading back to full, as stopping everything does.
    FullGain,
    Silence,
}

/// The sender's queue of commands to the callback. Only the sender's thread holds it, its ports sharing it, so its lock
/// is never waited on; the reader has a queue of its own, and the callback reads the other ends without a lock.
pub(crate) type Commands = Arc<Mutex<rtrb::Producer<AudioCommand>>>;

/// Hand the callback a command on the sender's queue, waiting while it is full, which only a flood of notes could
/// cause.
pub(crate) fn send(commands: &Commands, command: AudioCommand) {
    let Ok(mut queue) = commands.lock() else {
        return;
    };
    push_waiting(&mut queue, command);
}

/// Push a command onto a queue, waiting a millisecond at a time while it is full.
fn push_waiting(queue: &mut rtrb::Producer<AudioCommand>, mut command: AudioCommand) {
    loop {
        match queue.push(command) {
            Ok(()) => return,
            Err(rtrb::PushError::Full(back)) => {
                command = back;
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

/// Why the stream could not start.
#[derive(Debug, thiserror::Error)]
pub(crate) enum StreamStartError {
    /// No output by the name asked for, or no default output; it holds the text that says which.
    #[error("{0}")]
    NoDevice(String),
    #[error("the sound output device's settings could not be read: {0}")]
    Settings(String),
    #[error("the sound output stream could not be opened: {0}")]
    Stream(String),
    #[error("the sound output stream did not start in time")]
    TooSlow,
}

impl StreamStartError {
    /// What failed, as the sender answers playback.
    pub(crate) fn failure_kind(&self) -> BackendErrorKind {
        match self {
            StreamStartError::NoDevice(_) => BackendErrorKind::NoDevice,
            StreamStartError::Settings(_) => BackendErrorKind::Settings,
            StreamStartError::Stream(_) => BackendErrorKind::Stream,
            StreamStartError::TooSlow => BackendErrorKind::TooSlow,
        }
    }
}

/// What the callback counts and what became of its stream, read by the reporter and at close.
pub(crate) struct Statistics {
    /// Whether the stream has ended by itself, its output gone or no longer as it was opened; and whether the system has
    /// moved it to another output since last looked at.
    has_ended: AtomicBool,
    was_moved: AtomicBool,
    pub(crate) chunks: AtomicU64,
    pub(crate) stream_errors: AtomicU64,
    pub(crate) failures: AtomicU64,
    pub(crate) late: AtomicU64,
    pub(crate) runaways: AtomicU64,
    pub(crate) dropped: AtomicU64,
    pub(crate) faults: AtomicU64,
    pub(crate) voices: AtomicU64,
    pub(crate) busy_ns: AtomicU64,
    pub(crate) longest_ns: AtomicU64,
    pub(crate) window_longest_ns: AtomicU64,
    /// Whether the safety guard mutes the output, and how many times it has muted it.
    is_muted: AtomicBool,
    pub(crate) mutes: AtomicU64,
    histogram: Vec<AtomicU64>,
    /// How long after its time a note is heard, in seconds, once the first chunk has told it.
    delay_bits: AtomicU64,
    started: AtomicBool,
}

impl Statistics {
    fn new() -> Statistics {
        Statistics {
            has_ended: AtomicBool::new(false),
            was_moved: AtomicBool::new(false),
            chunks: AtomicU64::new(0),
            stream_errors: AtomicU64::new(0),
            failures: AtomicU64::new(0),
            late: AtomicU64::new(0),
            runaways: AtomicU64::new(0),
            dropped: AtomicU64::new(0),
            faults: AtomicU64::new(0),
            voices: AtomicU64::new(0),
            busy_ns: AtomicU64::new(0),
            longest_ns: AtomicU64::new(0),
            window_longest_ns: AtomicU64::new(0),
            is_muted: AtomicBool::new(false),
            mutes: AtomicU64::new(0),
            histogram: (0..HISTOGRAM_BINS).map(|_| AtomicU64::new(0)).collect(),
            delay_bits: AtomicU64::new(0),
            started: AtomicBool::new(false),
        }
    }

    /// Count an error of the stream, and note one that ends it or that says the system has moved it to another output.
    fn take_error(&self, kind: cpal::ErrorKind) {
        self.stream_errors.fetch_add(1, Ordering::Relaxed);
        match kind {
            cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated => {
                self.has_ended.store(true, Ordering::Relaxed);
            }
            cpal::ErrorKind::DeviceChanged => self.was_moved.store(true, Ordering::Relaxed),
            _ => {}
        }
    }

    /// Whether the output the stream was opened on, by its device's id, has gone: the stream has ended, or the system
    /// has moved it to another device since last asked and either lists its own no more, or it played a pair of outputs
    /// after the first, which the other device may not have. A stream on the first pair moved since the system's default
    /// was changed plays on there.
    pub(crate) fn has_lost_output(&self, opened: Option<&PlayedOutput>) -> bool {
        self.has_ended.load(Ordering::Relaxed)
            || self.was_moved.swap(false, Ordering::Relaxed)
                && opened.is_some_and(|opened| opened.pair > 0 || !is_listed(opened))
    }

    fn took(&self, nanoseconds: u64) {
        self.busy_ns.fetch_add(nanoseconds, Ordering::Relaxed);
        self.longest_ns.fetch_max(nanoseconds, Ordering::Relaxed);
        self.window_longest_ns.fetch_max(nanoseconds, Ordering::Relaxed);
        let bin = ((nanoseconds / HISTOGRAM_STEP_NS) as usize).min(HISTOGRAM_BINS - 1);
        self.histogram[bin].fetch_add(1, Ordering::Relaxed);
    }

    /// The callback's time at the 99th percentile, in milliseconds, to the histogram's step.
    pub(crate) fn p99_ms(&self) -> f64 {
        let counts: Vec<u64> =
            self.histogram.iter().map(|bin| bin.load(Ordering::Relaxed)).collect();
        let total: u64 = counts.iter().sum();
        let mut seen = 0;
        for (bin, count) in counts.iter().enumerate() {
            seen += count;
            if total > 0 && seen * PERCENT >= total * PERCENTILE {
                return ((bin as u64 + 1) * HISTOGRAM_STEP_NS) as f64
                    / llamatron_synthesis::dsp::NANOSECONDS_A_MILLISECOND;
            }
        }
        0.0
    }
}

/// The playing stream and the ends of its queues. A device's stream is cpal's, which calls the callback; a silent one
/// has none, its callback called by a thread of its own, joined at stop with the housekeeper.
pub(crate) struct AudioStream {
    _stream: Option<cpal::Stream>,
    /// The sender's queue, handed to its ports, and the reader's own.
    pub(crate) commands: Commands,
    orders: rtrb::Producer<AudioCommand>,
    pub(crate) statistics: Arc<Statistics>,
    /// The output the stream was opened on, its device by its id; none for a silent one.
    pub(crate) output: Option<PlayedOutput>,
    pub(crate) rate: f64,
    pub(crate) block: usize,
    pub(crate) delay: f64,
    running: Arc<AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl AudioStream {
    /// Open the stream on a sound output and wait for its first chunk, which tells the delay.
    pub(crate) fn start(
        block: usize,
        output: &SoundOutput,
    ) -> Result<AudioStream, StreamStartError> {
        let device = match output {
            SoundOutput::Device(output) => Some(AudioDevice::find(output, block)?),
            SoundOutput::Silent => None,
        };
        let (rate, channels) = device
            .as_ref()
            .map_or((SILENT_RATE, STEREO), |device| (device.rate(), device.channels()));
        let output = device.as_ref().map(AudioDevice::opened_output);
        let (commands, inbox) = rtrb::RingBuffer::new(COMMANDS);
        let (orders, order_inbox) = rtrb::RingBuffer::new(ORDERS);
        let (bin, trash) = rtrb::RingBuffer::new(TRASH);
        let statistics = Arc::new(Statistics::new());
        let callback = Callback {
            engine: AudioEngine::new(rate, Some(bin)),
            inbox,
            order_inbox,
            statistics: statistics.clone(),
            played: 0,
            delay: block as f64 / rate,
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
            channels,
            first_channel: output.as_ref().map_or(0, |output| output.pair * STEREO),
        };
        let running = Arc::new(AtomicBool::new(true));
        let mut threads = Vec::new();
        let stream = match device {
            Some(device) => Some(open_stream(&device, callback, statistics.clone())?),
            None => {
                threads.push(start_silent_clock(callback, block, rate, running.clone()));
                None
            }
        };
        let delay = wait_for_first_chunk(&statistics)
            .inspect_err(|_| running.store(false, Ordering::Relaxed))?;
        threads.push(start_housekeeper(trash, running.clone()));
        Ok(AudioStream {
            _stream: stream,
            commands: Arc::new(Mutex::new(commands)),
            orders,
            statistics,
            output,
            rate,
            block,
            delay,
            running,
            threads,
        })
    }

    /// Hand the callback a command on the reader's own queue, waiting while it is full.
    pub(crate) fn send(&mut self, command: AudioCommand) {
        push_waiting(&mut self.orders, command);
    }

    /// Stop the housekeeper and a silent stream's clock; a device's stream closes when the player is dropped.
    fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Drop for AudioStream {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A silent stream's callback, called on a thread of its own a block at a time at the block's pace, its sound thrown
/// away; it reaches no device, so that nothing is heard.
fn start_silent_clock(
    mut callback: Callback,
    block: usize,
    rate: f64,
    running: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut out = vec![0.0_f32; block * STEREO];
        let pace = block as f64 / rate;
        let mut next = clock::now();
        while running.load(Ordering::Relaxed) {
            callback.fill(&mut out, SILENT_LATENCY, |sample| sample);
            next += pace;
            let wait = next - clock::now();
            if wait > 0.0 {
                std::thread::sleep(Duration::from_secs_f64(wait));
            }
        }
    })
}

/// Wait for the stream's first chunk, which tells the delay every note is held back by, in seconds.
fn wait_for_first_chunk(statistics: &Statistics) -> Result<f64, StreamStartError> {
    let began = Instant::now();
    while !statistics.started.load(Ordering::Acquire) {
        if began.elapsed().as_secs_f64() > FIRST_CALLBACK_SECONDS {
            return Err(StreamStartError::TooSlow);
        }
        std::thread::sleep(Duration::from_millis(IDLE_MILLISECONDS));
    }
    Ok(f64::from_bits(statistics.delay_bits.load(Ordering::Acquire)))
}

/// The housekeeper frees what the callback lets go of, so that the callback never frees.
fn start_housekeeper(
    mut trash: rtrb::Consumer<Trash>,
    running: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        while running.load(Ordering::Relaxed) {
            while let Ok(thrown) = trash.pop() {
                drop(thrown);
            }
            std::thread::sleep(HOUSEKEEPING);
        }
    })
}

/// The system's id of an output device, which no other device has; none where the device has gone.
fn output_id(device: &cpal::Device) -> Option<String> {
    device.id().ok().map(|id| id.to_string())
}

/// An output device's name, as the system names it, such as "Multi-Output Device".
fn output_name(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|description| description.name().to_string())
}

/// The text that says no output was found: none by the name asked for, or no default output.
fn no_device_text(device_name: Option<&str>) -> String {
    match device_name {
        Some(name) => named(errors::ERR_NO_OUTPUT_CALLED, &[(fill::NAME, name.into())]),
        None => errors::ERR_NO_DEFAULT_OUTPUT.to_string(),
    }
}

/// A sound output device a stream can be opened on: the system's id of it, its name, which another may share, how many
/// outputs it has, and whether it is the computer's default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputDevice {
    pub id: String,
    pub name: String,
    pub channels: usize,
    pub is_default: bool,
}

/// The sound output devices a stream can be opened on, as `AudioStream::start` finds them by id: those whose settings can
/// be read, in the system's order.
pub fn output_devices() -> Vec<OutputDevice> {
    let host = cpal::default_host();
    let Ok(devices) = host.output_devices() else {
        return Vec::new();
    };
    let default = host.default_output_device().and_then(|device| output_id(&device));
    let listed = |device: cpal::Device| {
        let config = device.default_output_config().ok()?;
        let (id, name) = (output_id(&device)?, output_name(&device)?);
        let is_default = default.as_ref() == Some(&id);
        Some(OutputDevice { id, name, channels: usize::from(config.channels()), is_default })
    };
    devices.filter_map(listed).collect()
}

/// Whether the computer lists an output's device.
fn is_listed(output: &PlayedOutput) -> bool {
    let is_there = |played: &PlayedDevice| output_devices().iter().any(|each| each.id == played.id);
    output.device.as_ref().is_none_or(is_there)
}

/// The sample rate a stream opened on a sound output plays at, without opening it: its device's, or the silent output's;
/// none where the device cannot be found.
pub fn output_rate(output: &SoundOutput) -> Option<f64> {
    match output {
        SoundOutput::Device(output) => {
            AudioDevice::find(output, SPAN).ok().map(|device| device.rate())
        }
        SoundOutput::Silent => Some(SILENT_RATE),
    }
}

/// The sound output a stream is opened on: the device, the pair of its outputs that plays, its stream's settings, and its
/// sample format.
struct AudioDevice {
    device: cpal::Device,
    pair: usize,
    config: cpal::StreamConfig,
    format: cpal::SampleFormat,
}

impl AudioDevice {
    /// The output's device, by its id or the computer's default where none is given, set to play chunks of a block.
    fn find(output: &PlayedOutput, block: usize) -> Result<AudioDevice, StreamStartError> {
        let host = cpal::default_host();
        let device = match &output.device {
            Some(played) => host
                .output_devices()
                .map_err(|problem| StreamStartError::Settings(problem.to_string()))?
                .find(|device| output_id(device).as_ref() == Some(&played.id)),
            None => host.default_output_device(),
        }
        .ok_or_else(|| {
            let name = output.device.as_ref().map(|played| played.name.as_str());
            StreamStartError::NoDevice(no_device_text(name))
        })?;
        let supported = device
            .default_output_config()
            .map_err(|problem| StreamStartError::Settings(problem.to_string()))?;
        let format = supported.sample_format();
        let mut config: cpal::StreamConfig = supported.into();
        config.buffer_size = cpal::BufferSize::Fixed(block as u32);
        Ok(AudioDevice { device, pair: output.pair, config, format })
    }

    /// The output as a stream is opened on it, its device by the id and the name that the system gives it now.
    fn opened_output(&self) -> PlayedOutput {
        let device = output_id(&self.device)
            .map(|id| PlayedDevice { id, name: output_name(&self.device).unwrap_or_default() });
        PlayedOutput { device, pair: self.pair }
    }

    fn rate(&self) -> f64 {
        f64::from(self.config.sample_rate)
    }

    fn channels(&self) -> usize {
        usize::from(self.config.channels)
    }
}

/// A sample as a sound card of 16 bits takes it.
fn to_i16(sample: f32) -> i16 {
    whole_sample(f64::from(sample), f64::from(i16::MAX)) as i16
}

/// A sample as a sound card of 32 bits takes it.
fn to_i32(sample: f32) -> i32 {
    whole_sample(f64::from(sample), f64::from(i32::MAX)) as i32
}

/// The device's stream, playing.
fn open_stream(
    output: &AudioDevice,
    mut callback: Callback,
    statistics: Arc<Statistics>,
) -> Result<cpal::Stream, StreamStartError> {
    let AudioDevice { device, config, format, .. } = output;
    let config = *config;
    let on_error = move |problem: cpal::Error| {
        statistics.take_error(problem.kind());
        log::warn!("sound output stream: {problem}");
    };
    let stream = match format {
        cpal::SampleFormat::F32 => device.build_output_stream(
            config,
            move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
                callback.play(out, info, |sample| sample);
            },
            on_error,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_output_stream(
            config,
            move |out: &mut [i16], info: &cpal::OutputCallbackInfo| {
                callback.play(out, info, to_i16);
            },
            on_error,
            None,
        ),
        cpal::SampleFormat::I32 => device.build_output_stream(
            config,
            move |out: &mut [i32], info: &cpal::OutputCallbackInfo| {
                callback.play(out, info, to_i32);
            },
            on_error,
            None,
        ),
        other => {
            return Err(StreamStartError::Settings(named(
                errors::ERR_SAMPLE_FORMAT_NOT_PLAYED,
                &[(fill::FORMAT, (other).to_string().into())],
            )))
        }
    };
    let stream = stream.map_err(|problem| StreamStartError::Stream(problem.to_string()))?;
    stream.play().map_err(|problem| StreamStartError::Stream(problem.to_string()))?;
    Ok(stream)
}

/// The most samples worked out past the end of a chunk so many samples long: none where the chunk is whole spans.
fn most_ahead(frames: usize) -> usize {
    if frames.is_multiple_of(SPAN) {
        0
    } else {
        SPAN
    }
}

/// What the audio callback owns.
struct Callback {
    engine: AudioEngine,
    /// The sender's queue and the reader's.
    inbox: rtrb::Consumer<AudioCommand>,
    order_inbox: rtrb::Consumer<AudioCommand>,
    statistics: Arc<Statistics>,
    played: i64,
    delay: f64,
    left: Vec<f32>,
    right: Vec<f32>,
    /// How many outputs the device has; and the output that plays the left, counted from 0, the next playing the right.
    channels: usize,
    first_channel: usize,
}

impl Callback {
    /// Write the piece just rendered into the device's frames, one sample a channel: left and right go to the pair
    /// of outputs chosen, a device with one output takes the left, and any other output stays silent.
    #[inline]
    fn interleave<T: Copy>(&self, frames: &mut [T], convert: &impl Fn(f32) -> T) {
        for (place, frame) in frames.chunks_exact_mut(self.channels.max(1)).enumerate() {
            for (channel, slot) in frame.iter_mut().enumerate() {
                let sample = match channel.checked_sub(self.first_channel) {
                    Some(0) => self.left[place],
                    Some(1) => self.right[place],
                    _ => 0.0,
                };
                *slot = convert(sample);
            }
        }
    }

    /// Fill a device's chunk, the device's time stamps telling how long after the callback the chunk is heard.
    #[inline]
    fn play<T: Copy>(
        &mut self,
        out: &mut [T],
        info: &cpal::OutputCallbackInfo,
        convert: impl Fn(f32) -> T,
    ) {
        let stamps = info.timestamp();
        // A playback time before the callback's gives zero.
        let latency = stamps.playback.duration_since(stamps.callback).as_secs_f64();
        self.fill(out, latency, convert);
    }

    /// Fill a chunk heard a latency, in seconds, from now: take the commands waiting, render, and count the time taken.
    fn fill<T: Copy>(&mut self, out: &mut [T], latency: f64, convert: impl Fn(f32) -> T) {
        let began = clock::now();
        let frames = out.len() / self.channels.max(1);
        if !self.statistics.started.load(Ordering::Relaxed) {
            // The delay every note is held back by is fixed now: the stream's latency, one chunk, and what is worked out
            // ahead of a chunk.
            self.delay += latency + most_ahead(frames) as f64 / self.engine.rate;
            self.statistics.delay_bits.store(self.delay.to_bits(), Ordering::Release);
            self.statistics.started.store(true, Ordering::Release);
        }
        let dac = began + latency;
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
            self.take_commands(dac);
            let mut done = 0;
            while done < frames {
                let piece = MOST_FRAMES.min(frames - done);
                self.engine.render(
                    self.played + done as i64,
                    &mut self.left[..piece],
                    &mut self.right[..piece],
                );
                let frames_out = &mut out[done * self.channels..(done + piece) * self.channels];
                self.interleave(frames_out, &convert);
                done += piece;
            }
        }));
        if outcome.is_err() {
            // The audio callback's edge: a panic plays silence, the engine starts clean, the stream goes on.
            self.statistics.failures.fetch_add(1, Ordering::Relaxed);
            self.engine.silence();
            for sample in out.iter_mut() {
                *sample = convert(0.0);
            }
        }
        self.played += frames as i64;
        self.publish();
        let took = ((clock::now() - began) * llamatron_synthesis::dsp::NANOSECONDS_A_SECOND) as u64;
        self.statistics.took(took);
    }

    /// Take every command waiting, the reader's first, so that an instrument sent before its notes is set before they
    /// play.
    fn take_commands(&mut self, dac: f64) {
        while let Ok(command) = self.order_inbox.pop() {
            self.obey(command, dac);
        }
        while let Ok(command) = self.inbox.pop() {
            self.obey(command, dac);
        }
    }

    /// Carry out one command.
    fn obey(&mut self, command: AudioCommand, dac: f64) {
        let rate = self.engine.rate;
        let sample_of = |when: f64, played: i64, delay: f64| {
            played + ((when + delay - dac) * rate).round() as i64
        };
        match command {
            AudioCommand::Note { when, kind, instrument, pitch, velocity, hit, details } => {
                let sample = sample_of(when, self.played, self.delay);
                self.engine.schedule(EngineEvent {
                    sample,
                    order: 0,
                    kind,
                    instrument,
                    pitch,
                    velocity,
                    hit,
                    details,
                });
            }
            AudioCommand::Forget { when, first, last } => {
                let sample = sample_of(when, self.played, self.delay);
                self.engine.forget(first, last, sample);
            }
            AudioCommand::Instrument { number, patch } => self.engine.set_instrument(number, patch),
            AudioCommand::PlaySeed(seed) => self.engine.set_play_seed(seed),
            AudioCommand::Mixers(mixers) => self.engine.set_mixers(mixers),
            AudioCommand::Fluid(fluid) => self.engine.set_fluid(fluid),
            AudioCommand::Tap(tap) => self.engine.set_tap(tap),
            AudioCommand::Plugin { slot, plugin } => self.engine.set_plugin(slot, plugin),
            AudioCommand::Midi { when, target, status, first, second } => {
                let sample = sample_of(when, self.played, self.delay);
                self.engine.schedule_midi(MidiEvent {
                    sample,
                    order: 0,
                    target,
                    status,
                    first,
                    second,
                });
            }
            AudioCommand::ForgetMidi { when, target } => {
                let sample = sample_of(when, self.played, self.delay);
                self.engine.forget_midi(target, sample);
            }
            AudioCommand::FullGain => self.engine.return_gains_to_full(),
            AudioCommand::Silence => self.engine.silence(),
        }
    }

    fn publish(&self) {
        let counts = self.engine.counts;
        let statistics = &self.statistics;
        statistics.chunks.fetch_add(1, Ordering::Relaxed);
        statistics.late.store(counts.late, Ordering::Relaxed);
        statistics.runaways.store(counts.runaways, Ordering::Relaxed);
        statistics.dropped.store(counts.dropped_notes, Ordering::Relaxed);
        statistics.voices.store(counts.voices, Ordering::Relaxed);
        statistics.faults.store(self.engine.guard.faults, Ordering::Relaxed);
        let is_muted = self.engine.guard.is_muted();
        let was_muted = statistics.is_muted.swap(is_muted, Ordering::Relaxed);
        if is_muted && !was_muted {
            statistics.mutes.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_math::constants::units::PAIR;

    use super::*;
    use crate::waiting::wait_for;

    /// An output asked for by a name no device has is named in the reason; with no name asked for, the reason says
    /// there is no output at all. Nothing is opened.
    #[test]
    fn a_missing_output_is_named_in_the_reason() {
        let name = "made-up output";
        let missing = StreamStartError::NoDevice(no_device_text(Some(name)));
        assert!(missing.to_string().contains(name), "{missing}");
        let no_default = StreamStartError::NoDevice(no_device_text(None));
        assert_eq!(no_default.to_string(), errors::ERR_NO_DEFAULT_OUTPUT);
    }

    /// A sample goes to a sound card of whole numbers as the nearest, above nothing and below it alike, never cut off
    /// toward nothing; full scale is the highest.
    #[test]
    fn a_sample_goes_to_a_sound_card_of_whole_numbers_as_the_nearest() {
        let (under_half, over_half, below, above) = (2.4, 2.6, 2, 3);
        let of_16_bits = |steps: f32| to_i16(steps / f32::from(i16::MAX));
        assert_eq!([under_half, over_half].map(of_16_bits), [below, above]);
        assert_eq!([-under_half, -over_half].map(of_16_bits), [-below, -above]);
        let of_32_bits = |steps: f32| to_i32((f64::from(steps) / f64::from(i32::MAX)) as f32);
        let (below, above) = (i32::from(below), i32::from(above));
        assert_eq!([under_half, over_half].map(of_32_bits), [below, above]);
        assert_eq!([-under_half, -over_half].map(of_32_bits), [-below, -above]);
        assert_eq!((to_i16(1.0), to_i32(1.0)), (i16::MAX, i32::MAX));
    }

    /// A stream loses its output where the output goes away or changes under it, and where the system moves the stream
    /// since the output it was opened on is no longer there; a dropout loses nothing.
    #[test]
    fn a_stream_loses_its_output_where_it_goes_away_and_not_at_a_dropout() {
        let losing = [
            cpal::ErrorKind::DeviceNotAvailable,
            cpal::ErrorKind::StreamInvalidated,
            cpal::ErrorKind::DeviceChanged,
        ];
        for kind in losing {
            let statistics = Statistics::new();
            statistics.take_error(cpal::ErrorKind::Xrun);
            let name = "made-up output".to_string();
            let device = PlayedDevice { id: name.clone(), name };
            let opened = PlayedOutput { device: Some(device), pair: 0 };
            assert!(!statistics.has_lost_output(Some(&opened)));
            statistics.take_error(kind);
            assert!(statistics.has_lost_output(Some(&opened)), "{kind:?}");
        }
    }

    /// Left and right are heard on the pair of outputs chosen, every other output silent; a device with one output plays
    /// the left.
    #[test]
    fn the_sound_comes_out_of_the_pair_of_outputs_chosen() {
        let (left, right, silent, four_outputs) = (0.25, -0.5, 0.0, 4);
        let heard_on = |channels: usize, pair: usize| {
            let (_commands, inbox) = rtrb::RingBuffer::new(1);
            let mut callback = callback_taking(inbox);
            callback.channels = channels;
            callback.first_channel = pair * STEREO;
            callback.left[0] = left;
            callback.right[0] = right;
            let mut frame = vec![1.0; channels];
            callback.interleave(&mut frame, &|sample| sample);
            frame
        };
        assert_eq!(heard_on(four_outputs, 0), [left, right, silent, silent]);
        assert_eq!(heard_on(four_outputs, 1), [silent, silent, left, right]);
        assert_eq!(heard_on(1, 0), [left]);
    }

    /// A callback taking its commands from a queue, its notes held back by nothing before its first chunk.
    fn callback_taking(inbox: rtrb::Consumer<AudioCommand>) -> Callback {
        let (_orders, order_inbox) = rtrb::RingBuffer::new(1);
        Callback {
            engine: AudioEngine::new(SILENT_RATE, None),
            inbox,
            order_inbox,
            statistics: Arc::new(Statistics::new()),
            played: 0,
            delay: 0.0,
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
            channels: STEREO,
            first_channel: 0,
        }
    }

    /// A note is held back by a span more on a sound card whose chunks are not whole spans, where a span is worked out
    /// past the chunk's end before a note on time for it has come, and by nothing more where they are.
    #[test]
    fn a_note_waits_a_span_more_where_a_chunk_is_not_whole_spans() {
        let more_for = |frames: usize| {
            let (_commands, inbox) = rtrb::RingBuffer::new(1);
            let mut callback = callback_taking(inbox);
            callback.fill(&mut vec![0.0; frames * STEREO], SILENT_LATENCY, |sample| sample);
            wait_for_first_chunk(&callback.statistics).expect("the first chunk has come")
        };
        let (part, one_span_more) = (SPAN - 1, SPAN as f64 / SILENT_RATE);
        assert_eq!([more_for(part), more_for(SPAN + part)], [one_span_more; PAIR]);
        assert_eq!([more_for(SPAN), more_for(SPAN * PAIR)], [0.0; PAIR]);
    }

    /// An output that the safety guard mutes, that is silenced and so sounds again, and that is muted again is counted as
    /// muted twice, however soon the one follows the other, so that the next load report tells of the second.
    #[test]
    fn an_output_muted_again_as_soon_as_it_sounds_is_counted_again() {
        let times = 2;
        let (mut commands, inbox) = rtrb::RingBuffer::new(times);
        let mut callback = callback_taking(inbox);
        let mut out = vec![0.0_f32; SPAN * STEREO];
        for time in 1..=times as u64 {
            while !callback.engine.guard.is_muted() {
                callback.engine.guard.fault();
            }
            for _ in 0..times {
                callback.fill(&mut out, SILENT_LATENCY, |sample| sample);
                assert_eq!(callback.statistics.mutes.load(Ordering::Relaxed), time);
            }
            commands.push(AudioCommand::Silence).expect("room for the command");
            callback.fill(&mut out, SILENT_LATENCY, |sample| sample);
            assert!(!callback.engine.guard.is_muted(), "the output sounds again");
        }
    }

    /// A stream dropped, as a play whose MIDI port then does not open drops it, leaves no thread running.
    #[test]
    fn a_stream_dropped_ends_its_threads() {
        let (block, chunks_after) = (128, 20);
        let stream =
            AudioStream::start(block, &SoundOutput::Silent).expect("a silent stream starts");
        let statistics = stream.statistics.clone();
        let pace = Duration::from_secs_f64(block as f64 / stream.rate);
        drop(stream);
        let stopped = statistics.chunks.load(Ordering::Relaxed);
        std::thread::sleep(pace * chunks_after);
        assert_eq!(statistics.chunks.load(Ordering::Relaxed), stopped);
    }

    /// A silent stream plays as a device's does, an instrument set and a note sounding chunk after chunk, reaching no
    /// device; it stops, its threads ended, when told.
    #[test]
    fn a_silent_stream_plays_a_note_and_stops() {
        let (block, pitch, velocity, chunks_heard, chunks_after) = (128, 60.0, 100.0, 20, 4);
        let mut stream =
            AudioStream::start(block, &SoundOutput::Silent).expect("a silent stream starts");
        let sound = llamatron_core::data::Data::Map(Vec::new());
        let patch = Box::new(Patch::compiled(&sound, stream.rate));
        stream.send(AudioCommand::Instrument { number: 0, patch });
        let note_on = crate::constants::wire::event::NOTE_ON;
        let when = clock::now();
        stream.send(AudioCommand::Note {
            when,
            kind: note_on,
            instrument: 0,
            pitch,
            velocity,
            hit: None,
            details: NoteDetails::default(),
        });
        let is_sounding = || stream.statistics.voices.load(Ordering::Relaxed) > 0;
        let chunks_played = || stream.statistics.chunks.load(Ordering::Relaxed);
        wait_for("the note to sound", || is_sounding().then_some(()));
        let last_heard = chunks_played() + chunks_heard;
        wait_for("the note's chunks", || (chunks_played() >= last_heard).then_some(()));
        assert!(is_sounding());
        let pace = Duration::from_secs_f64(block as f64 / stream.rate);
        stream.stop();
        assert!(stream.threads.is_empty());
        let stopped = stream.statistics.chunks.load(Ordering::Relaxed);
        std::thread::sleep(pace * chunks_after);
        assert_eq!(stream.statistics.chunks.load(Ordering::Relaxed), stopped);
    }
}
