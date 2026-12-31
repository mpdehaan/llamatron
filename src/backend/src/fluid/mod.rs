// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! FluidSynth as an engine of the daemon: the General MIDI sampler that plays every demo with no synthesizer, rendered in
//! the daemon's own audio callback, so that it and the built-in synths share one stream and one clock, sample for sample.
//!
//! The library is loaded at run time, from the path playback gives, never linked at build time, so that building the
//! daemon never needs FluidSynth; without it, FluidSynth's tracks do not sound. The WAV export plays them through this
//! same engine. Each MIDI channel renders into a stereo pair of its own, which the engine adds to the submixer its
//! instrument chose. The synth is made and its SoundFont loaded on the reader thread, then handed whole to the audio
//! thread, the only thread that touches it afterwards, which is why FluidSynth's own locking is turned off.

#![expect(
    unsafe_code,
    reason = "the sampler library is loaded at run time and called through its C functions, each block saying why it is sound"
)]

mod constants;

use std::ffi::{c_char, c_double, c_int, c_void, CString};

use libloading::Library;
use llamatron_midi::{
    CHANNELS, CHANNEL_PRESSURE, CONTROL_CHANGE, DRUM_CHANNEL, KIND_MASK, NOTE_OFF, NOTE_ON,
    PITCH_BEND, PROGRAM_CHANGE,
};
use llamatron_plugin_host::shared_block::MIDI_BYTES;

/// The end of a C string, which a value passed to FluidSynth may not hold.
const NUL: char = '\0';

/// A pitch bend's high byte stands seven bits up, MIDI's data bytes being seven bits each; and the two channels of
/// FluidSynth's scratch, left and right.
const SEVEN_BITS: i32 = 7;

const SAMPLE_RATE: &str = "synth.sample-rate";
const GAIN: &str = "synth.gain";
const THREAD_SAFE: &str = "synth.threadsafe-api";
/// The settings that give each MIDI channel a stereo pair of its own: how many MIDI channels there are, and as many
/// audio channels as groups, a group a MIDI channel.
const MIDI_CHANNELS: &str = "synth.midi-channels";
const AUDIO_CHANNELS: &str = "synth.audio-channels";
const AUDIO_GROUPS: &str = "synth.audio-groups";
/// FluidSynth's only effects of its own, its reverb and its chorus, both turned off, so that each channel plays dry
/// into its submixer, as every built-in synth does (3354 A).
const OWN_EFFECTS: [&str; 2] = ["synth.reverb.active", "synth.chorus.active"];
const OFF: c_int = 0;
const FAILED: c_int = -1;

/// The ports that FluidSynth is played through, each with MIDI's sixteen channels.
pub const FLUID_PORTS: usize = 2;
/// The channels FluidSynth plays, each into a stereo pair of its own, those of the first port first.
pub const FLUID_CHANNELS: usize = FLUID_PORTS * CHANNELS;
/// The channels that play the drum kit, counted from 0: General MIDI's own, then all of the second port's, so that each
/// drum instrument has one.
pub const DRUM_CHANNELS: [u8; 17] =
    [DRUM_CHANNEL, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
/// What FluidSynth calls a channel that plays drums, and the bank of a SoundFont that has its drum kits.
const DRUM_TYPE: c_int = 1;
const DRUM_BANK: c_int = 128;
/// No buffers for FluidSynth's own effects, which are off.
const NO_EFFECT_BUFFERS: c_int = 0;

use crate::constants::audio::STEREO;

/// Why FluidSynth could not be made ready.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FluidError {
    #[error("the FluidSynth library could not be loaded from {path}: {reason}")]
    Library { path: String, reason: String },
    #[error("the FluidSynth library has no {name}: {reason}")]
    Missing { name: &'static str, reason: String },
    #[error("FluidSynth could not make its synth")]
    NoSynth,
    #[error("FluidSynth could not load the SoundFont {path}")]
    SoundFont { path: String },
}

type NewSettings = unsafe extern "C" fn() -> *mut c_void;
type SetNumber = unsafe extern "C" fn(*mut c_void, *const c_char, c_double) -> c_int;
type SetWhole = unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int;
type NewSynth = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type LoadSoundFont = unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int;
type ThreeWholes = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int) -> c_int;
type TwoWholes = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
type OneWhole = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
/// fluid_synth_process: a length, the effect buffers' count and pointers, the dry buffers' count and pointers.
type Process =
    unsafe extern "C" fn(*mut c_void, c_int, c_int, *mut *mut f32, c_int, *mut *mut f32) -> c_int;
type Delete = unsafe extern "C" fn(*mut c_void);

/// The calls the daemon makes, looked up once when the library loads.
struct Calls {
    new_settings: NewSettings,
    set_number: SetNumber,
    set_whole: SetWhole,
    new_synth: NewSynth,
    load_soundfont: LoadSoundFont,
    note_on: ThreeWholes,
    note_off: TwoWholes,
    control_change: ThreeWholes,
    program_change: TwoWholes,
    pitch_bend: TwoWholes,
    channel_pressure: TwoWholes,
    all_sounds_off: OneWhole,
    set_channel_type: TwoWholes,
    bank_select: TwoWholes,
    process: Process,
    delete_synth: Delete,
    delete_settings: Delete,
}

/// A FluidSynth synth with its SoundFont loaded, and the library it came from, which must outlive its calls.
pub struct Fluid {
    calls: Calls,
    settings: *mut c_void,
    synth: *mut c_void,
    _library: Library,
}

// SAFETY: a Fluid is made on the reader thread and then moved, whole, to the audio thread, which alone calls it from then on;
// no two threads ever touch one synth, so its raw pointers may travel between threads.
unsafe impl Send for Fluid {}

/// Look up one call in the library.
fn call<T: Copy>(library: &Library, name: &'static str) -> Result<T, FluidError> {
    let symbol = format!("{name}\0");
    // SAFETY: the type each call is read as is the one FluidSynth's public header declares for that name.
    unsafe {
        library
            .get::<T>(symbol.as_bytes())
            .map(|found| *found)
            .map_err(|problem| FluidError::Missing { name, reason: problem.to_string() })
    }
}

fn calls_of(library: &Library) -> Result<Calls, FluidError> {
    Ok(Calls {
        new_settings: call(library, constants::fluid_calls::NEW_FLUID_SETTINGS)?,
        set_number: call(library, constants::fluid_calls::FLUID_SETTINGS_SETNUM)?,
        set_whole: call(library, constants::fluid_calls::FLUID_SETTINGS_SETINT)?,
        new_synth: call(library, constants::fluid_calls::NEW_FLUID_SYNTH)?,
        load_soundfont: call(library, constants::fluid_calls::FLUID_SYNTH_SFLOAD)?,
        note_on: call(library, constants::fluid_calls::FLUID_SYNTH_NOTEON)?,
        note_off: call(library, constants::fluid_calls::FLUID_SYNTH_NOTEOFF)?,
        control_change: call(library, constants::fluid_calls::FLUID_SYNTH_CC)?,
        program_change: call(library, constants::fluid_calls::FLUID_SYNTH_PROGRAM_CHANGE)?,
        pitch_bend: call(library, constants::fluid_calls::FLUID_SYNTH_PITCH_BEND)?,
        channel_pressure: call(library, constants::fluid_calls::FLUID_SYNTH_CHANNEL_PRESSURE)?,
        all_sounds_off: call(library, constants::fluid_calls::FLUID_SYNTH_ALL_SOUNDS_OFF)?,
        set_channel_type: call(library, constants::fluid_calls::FLUID_SYNTH_SET_CHANNEL_TYPE)?,
        bank_select: call(library, constants::fluid_calls::FLUID_SYNTH_BANK_SELECT)?,
        process: call(library, constants::fluid_calls::FLUID_SYNTH_PROCESS)?,
        delete_synth: call(library, constants::fluid_calls::DELETE_FLUID_SYNTH)?,
        delete_settings: call(library, constants::fluid_calls::DELETE_FLUID_SETTINGS)?,
    })
}

/// The first of a library's bare names that the system's loader finds, searching its own folders and those its
/// environment adds (LD_LIBRARY_PATH on Linux, DYLD_LIBRARY_PATH on macOS); the library is let go again at once.
pub fn loadable_library<'a>(names: &[&'a str]) -> Option<&'a str> {
    // SAFETY: loading a library runs its initializers; FluidSynth's do nothing but set up its own tables.
    let loads = |name: &str| unsafe { Library::new(name) }.is_ok();
    names.iter().copied().find(|name| loads(name))
}

/// A port's channel among all of FluidSynth's, each counted from 0.
pub fn fluid_channel(port: usize, channel: usize) -> usize {
    port * CHANNELS + channel
}

fn text(value: &str) -> CString {
    // The names and paths given never hold a zero byte; one that did would be cut there, and the call would fail and say so.
    CString::new(value.replace(NUL, "")).unwrap_or_default()
}

impl Fluid {
    /// Load the library, make a synth at a sample rate and gain, and load a SoundFont into it.
    pub(crate) fn load(
        library_path: &str,
        soundfont: &str,
        rate: f64,
        gain: f64,
    ) -> Result<Fluid, FluidError> {
        // SAFETY: loading a library runs its initializers; FluidSynth's do nothing but set up its own tables.
        let library = unsafe { Library::new(library_path) }.map_err(|problem| {
            FluidError::Library { path: library_path.to_string(), reason: problem.to_string() }
        })?;
        let calls = calls_of(&library)?;
        // SAFETY: every call below is made with the pointers FluidSynth itself returned, checked for null, and with C strings
        // that live until the call returns.
        unsafe {
            let settings = (calls.new_settings)();
            if settings.is_null() {
                return Err(FluidError::NoSynth);
            }
            (calls.set_number)(settings, text(SAMPLE_RATE).as_ptr(), rate);
            (calls.set_number)(settings, text(GAIN).as_ptr(), gain);
            (calls.set_whole)(settings, text(THREAD_SAFE).as_ptr(), OFF);
            for effect in OWN_EFFECTS {
                (calls.set_whole)(settings, text(effect).as_ptr(), OFF);
            }
            for channels in [MIDI_CHANNELS, AUDIO_CHANNELS, AUDIO_GROUPS] {
                (calls.set_whole)(settings, text(channels).as_ptr(), FLUID_CHANNELS as c_int);
            }
            let synth = (calls.new_synth)(settings);
            if synth.is_null() {
                (calls.delete_settings)(settings);
                return Err(FluidError::NoSynth);
            }
            let fluid = Fluid { calls, settings, synth, _library: library };
            // Before the SoundFont loads, which gives each channel the first sound of its bank. The type alone chooses no
            // bank; it leaves the kit in place where a controller asks for another bank.
            for channel in DRUM_CHANNELS.map(c_int::from) {
                (fluid.calls.set_channel_type)(synth, channel, DRUM_TYPE);
                (fluid.calls.bank_select)(synth, channel, DRUM_BANK);
            }
            if (fluid.calls.load_soundfont)(synth, text(soundfont).as_ptr(), 1) == FAILED {
                return Err(FluidError::SoundFont { path: soundfont.to_string() });
            }
            Ok(fluid)
        }
    }

    /// Play one MIDI message, its status byte and two data bytes, on a channel among all of FluidSynth's
    /// (`fluid_channel`).
    pub(crate) fn play(&mut self, channel: usize, [status, first, second]: [u8; MIDI_BYTES]) {
        let (channel, first, second) = (channel as c_int, c_int::from(first), c_int::from(second));
        let calls = &self.calls;
        // SAFETY: the synth is this Fluid's own, alive until it is dropped, and FluidSynth checks every number it is given.
        unsafe {
            match status & KIND_MASK {
                NOTE_ON if second > 0 => (calls.note_on)(self.synth, channel, first, second),
                NOTE_ON | NOTE_OFF => (calls.note_off)(self.synth, channel, first),
                CONTROL_CHANGE => (calls.control_change)(self.synth, channel, first, second),
                PROGRAM_CHANGE => (calls.program_change)(self.synth, channel, first),
                CHANNEL_PRESSURE => (calls.channel_pressure)(self.synth, channel, first),
                PITCH_BEND => {
                    (calls.pitch_bend)(self.synth, channel, first | (second << SEVEN_BITS))
                }
                _ => 0,
            };
        }
    }

    /// Stop every sound at once, on every channel.
    pub(crate) fn silence(&mut self) {
        // SAFETY: as in play; -1 is FluidSynth's every channel.
        unsafe {
            (self.calls.all_sounds_off)(self.synth, -1);
        }
    }

    /// Add the synth's next samples, from one place in the block to another, to the block's buffers, each MIDI channel
    /// to its own pair.
    pub(crate) fn render(&mut self, block: &mut FluidBlock, from: usize, to: usize) {
        let to = to.min(block.frames());
        if to <= from {
            return;
        }
        let mut dry: [*mut f32; FLUID_CHANNELS * STEREO] =
            std::array::from_fn(|index| block.dry[index][from..].as_mut_ptr());
        // SAFETY: every buffer holds the block's frames, so each pointer has at least to - from floats after it; FluidSynth
        // adds exactly that many to each, is given no effect buffers to write, and the synth is this Fluid's own.
        unsafe {
            (self.calls.process)(
                self.synth,
                (to - from) as c_int,
                NO_EFFECT_BUFFERS,
                std::ptr::null_mut(),
                dry.len() as c_int,
                dry.as_mut_ptr(),
            );
        }
    }
}

/// The buffers one block of FluidSynth fills, made once with the engine so that the audio thread never allocates: a
/// stereo pair for each MIDI channel, left then right.
pub(crate) struct FluidBlock {
    dry: Vec<Vec<f32>>,
    frames: usize,
}

impl FluidBlock {
    /// Buffers for blocks of up to a number of frames.
    pub(crate) fn new(most_frames: usize) -> FluidBlock {
        FluidBlock { dry: vec![vec![0.0; most_frames]; FLUID_CHANNELS * STEREO], frames: 0 }
    }

    /// Silence the buffers for a block of a number of frames, which FluidSynth then adds to.
    pub(crate) fn clear(&mut self, frames: usize) {
        self.frames = frames.min(self.dry.first().map_or(0, Vec::len));
        for buffer in &mut self.dry {
            buffer[..self.frames].fill(0.0);
        }
    }

    pub(crate) fn frames(&self) -> usize {
        self.frames
    }

    /// One MIDI channel's two sides in the block, counted from 0, to shape in place.
    pub(crate) fn channel_mut(&mut self, channel: usize) -> (&mut [f32], &mut [f32]) {
        let frames = self.frames;
        let left = STEREO * channel;
        let (before, after) = self.dry.split_at_mut(left + 1);
        (&mut before[left][..frames], &mut after[0][..frames])
    }
}

impl Drop for Fluid {
    fn drop(&mut self) {
        // SAFETY: the synth and settings are this Fluid's own and deleted once, synth first, as FluidSynth asks.
        unsafe {
            (self.calls.delete_synth)(self.synth);
            (self.calls.delete_settings)(self.settings);
        }
    }
}
