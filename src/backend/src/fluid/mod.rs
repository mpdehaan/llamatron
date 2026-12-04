// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! FluidSynth as an engine of the daemon: the General MIDI sampler that plays every demo with no synthesizer, rendered in
//! the daemon's own audio callback, so that it and the built-in synths share one stream and one clock, sample for sample.
//!
//! The library is loaded at run time, from the path the tracker gives, never linked at build time, so that building the
//! daemon never needs FluidSynth; without it, FluidSynth's tracks are silent as the song plays, and only the WAV export
//! plays them, through the installed `fluidsynth` program. Each MIDI channel renders into a stereo pair of its own, which
//! the engine adds to the submixer its instrument chose. The synth is made and its SoundFont loaded on the reader thread, then handed whole to the
//! audio thread, the only thread that touches it afterwards, which is why FluidSynth's own locking is turned off.

#![expect(
    unsafe_code,
    reason = "the sampler library is loaded at run time and called through its C functions, each block saying why it is sound"
)]

use std::ffi::{c_char, c_double, c_int, c_void, CString};

use libloading::Library;
use llamatron_names::fluid_calls;
use llamatron_names::midi::{CHANNEL_MASK, KIND_MASK};

/// The end of a C string, which a value passed to FluidSynth may not hold.
const NUL: char = '\0';

/// A pitch bend's high byte stands seven bits up, MIDI's data bytes being seven bits each; and the two channels of
/// FluidSynth's scratch, left and right.
const SEVEN_BITS: i32 = 7;

const SAMPLE_RATE: &str = "synth.sample-rate";
const GAIN: &str = "synth.gain";
const THREAD_SAFE: &str = "synth.threadsafe-api";
/// The settings that give each MIDI channel a stereo pair of its own: as many audio channels as groups, a group a
/// MIDI channel.
const AUDIO_CHANNELS: &str = "synth.audio-channels";
const AUDIO_GROUPS: &str = "synth.audio-groups";
const FAILED: c_int = -1;

/// The MIDI channels FluidSynth plays, each into a stereo pair of its own.
pub const FLUID_CHANNELS: usize = 16;
/// The buffers of FluidSynth's own effects, each a stereo pair: its reverb's, then its chorus's.
const EFFECT_BUFFERS: usize = 4;
use llamatron_names::midi::{
    CHANNEL_PRESSURE, CONTROL_CHANGE, NOTE_OFF, NOTE_ON, PITCH_BEND, PROGRAM_CHANGE,
};
use llamatron_names::wav::STEREO;

/// Why FluidSynth could not be made ready.
#[derive(Debug, thiserror::Error)]
pub enum FluidProblem {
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
fn call<T: Copy>(library: &Library, name: &'static str) -> Result<T, FluidProblem> {
    let symbol = format!("{name}\0");
    // SAFETY: the type each call is read as is the one FluidSynth's public header declares for that name.
    unsafe {
        library
            .get::<T>(symbol.as_bytes())
            .map(|found| *found)
            .map_err(|problem| FluidProblem::Missing {
                name,
                reason: problem.to_string(),
            })
    }
}

fn calls_of(library: &Library) -> Result<Calls, FluidProblem> {
    Ok(Calls {
        new_settings: call(library, fluid_calls::NEW_FLUID_SETTINGS)?,
        set_number: call(library, fluid_calls::FLUID_SETTINGS_SETNUM)?,
        set_whole: call(library, fluid_calls::FLUID_SETTINGS_SETINT)?,
        new_synth: call(library, fluid_calls::NEW_FLUID_SYNTH)?,
        load_soundfont: call(library, fluid_calls::FLUID_SYNTH_SFLOAD)?,
        note_on: call(library, fluid_calls::FLUID_SYNTH_NOTEON)?,
        note_off: call(library, fluid_calls::FLUID_SYNTH_NOTEOFF)?,
        control_change: call(library, fluid_calls::FLUID_SYNTH_CC)?,
        program_change: call(library, fluid_calls::FLUID_SYNTH_PROGRAM_CHANGE)?,
        pitch_bend: call(library, fluid_calls::FLUID_SYNTH_PITCH_BEND)?,
        channel_pressure: call(library, fluid_calls::FLUID_SYNTH_CHANNEL_PRESSURE)?,
        all_sounds_off: call(library, fluid_calls::FLUID_SYNTH_ALL_SOUNDS_OFF)?,
        process: call(library, fluid_calls::FLUID_SYNTH_PROCESS)?,
        delete_synth: call(library, fluid_calls::DELETE_FLUID_SYNTH)?,
        delete_settings: call(library, fluid_calls::DELETE_FLUID_SETTINGS)?,
    })
}

/// The first of a library's bare names that the system's loader finds, searching its own folders and those its
/// environment adds (LD_LIBRARY_PATH on Linux, DYLD_LIBRARY_PATH on macOS); the library is let go again at once.
pub fn loadable_library<'a>(names: &[&'a str]) -> Option<&'a str> {
    // SAFETY: loading a library runs its initializers; FluidSynth's do nothing but set up its own tables.
    let loads = |name: &str| unsafe { Library::new(name) }.is_ok();
    names.iter().copied().find(|name| loads(name))
}

fn text(value: &str) -> CString {
    // The names and paths given never hold a zero byte; one that did would be cut there, and the call would fail and say so.
    CString::new(value.replace(NUL, "")).unwrap_or_default()
}

impl Fluid {
    /// Load the library, make a synth at a sample rate and gain, and load a SoundFont into it.
    pub fn load(
        library_path: &str,
        soundfont: &str,
        rate: f64,
        gain: f64,
    ) -> Result<Fluid, FluidProblem> {
        // SAFETY: loading a library runs its initializers; FluidSynth's do nothing but set up its own tables.
        let library =
            unsafe { Library::new(library_path) }.map_err(|problem| FluidProblem::Library {
                path: library_path.to_string(),
                reason: problem.to_string(),
            })?;
        let calls = calls_of(&library)?;
        // SAFETY: every call below is made with the pointers FluidSynth itself returned, checked for null, and with C strings
        // that live until the call returns.
        unsafe {
            let settings = (calls.new_settings)();
            if settings.is_null() {
                return Err(FluidProblem::NoSynth);
            }
            (calls.set_number)(settings, text(SAMPLE_RATE).as_ptr(), rate);
            (calls.set_number)(settings, text(GAIN).as_ptr(), gain);
            (calls.set_whole)(settings, text(THREAD_SAFE).as_ptr(), 0);
            let pairs = FLUID_CHANNELS as c_int;
            (calls.set_whole)(settings, text(AUDIO_CHANNELS).as_ptr(), pairs);
            (calls.set_whole)(settings, text(AUDIO_GROUPS).as_ptr(), pairs);
            let synth = (calls.new_synth)(settings);
            if synth.is_null() {
                (calls.delete_settings)(settings);
                return Err(FluidProblem::NoSynth);
            }
            let fluid = Fluid {
                calls,
                settings,
                synth,
                _library: library,
            };
            if (fluid.calls.load_soundfont)(synth, text(soundfont).as_ptr(), 1) == FAILED {
                return Err(FluidProblem::SoundFont {
                    path: soundfont.to_string(),
                });
            }
            Ok(fluid)
        }
    }

    /// Play one MIDI message, its status byte and two data bytes.
    pub fn play(&mut self, status: u8, first: u8, second: u8) {
        let channel = (status & CHANNEL_MASK) as c_int;
        let (first, second) = (first as c_int, second as c_int);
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
    pub fn silence(&mut self) {
        // SAFETY: as in play; -1 is FluidSynth's every channel.
        unsafe {
            (self.calls.all_sounds_off)(self.synth, -1);
        }
    }

    /// Add the synth's next samples, from one place in the block to another, to the block's buffers: each MIDI channel
    /// to its own pair, and FluidSynth's reverb and chorus to theirs.
    pub fn render(&mut self, block: &mut FluidBlock, from: usize, to: usize) {
        let to = to.min(block.frames());
        if to <= from {
            return;
        }
        let mut dry: [*mut f32; FLUID_CHANNELS * STEREO] =
            std::array::from_fn(|index| block.dry[index][from..].as_mut_ptr());
        let mut effects: [*mut f32; EFFECT_BUFFERS] =
            std::array::from_fn(|index| block.effects[index][from..].as_mut_ptr());
        // SAFETY: every buffer holds the block's frames, so each pointer has at least to - from floats after it; FluidSynth
        // adds exactly that many to each, and the synth is this Fluid's own.
        unsafe {
            (self.calls.process)(
                self.synth,
                (to - from) as c_int,
                EFFECT_BUFFERS as c_int,
                effects.as_mut_ptr(),
                dry.len() as c_int,
                dry.as_mut_ptr(),
            );
        }
    }
}

/// The buffers one block of FluidSynth fills, made once with the engine so that the audio thread never allocates: a
/// stereo pair for each MIDI channel, left then right, and a pair for each of its own effects.
pub struct FluidBlock {
    dry: Vec<Vec<f32>>,
    effects: Vec<Vec<f32>>,
    frames: usize,
}

impl FluidBlock {
    /// Buffers for blocks of up to a number of frames.
    pub fn new(most_frames: usize) -> FluidBlock {
        FluidBlock {
            dry: vec![vec![0.0; most_frames]; FLUID_CHANNELS * STEREO],
            effects: vec![vec![0.0; most_frames]; EFFECT_BUFFERS],
            frames: 0,
        }
    }

    /// Silence the buffers for a block of a number of frames, which FluidSynth then adds to.
    pub fn clear(&mut self, frames: usize) {
        self.frames = frames.min(self.dry.first().map_or(0, Vec::len));
        for buffer in self.dry.iter_mut().chain(self.effects.iter_mut()) {
            buffer[..self.frames].fill(0.0);
        }
    }

    pub fn frames(&self) -> usize {
        self.frames
    }

    /// One MIDI channel's two sides in the block, counted from 0.
    pub fn channel(&self, channel: usize) -> (&[f32], &[f32]) {
        let left = STEREO * channel;
        (
            &self.dry[left][..self.frames],
            &self.dry[left + 1][..self.frames],
        )
    }

    /// One MIDI channel's two sides in the block, counted from 0, to shape in place.
    pub fn channel_mut(&mut self, channel: usize) -> (&mut [f32], &mut [f32]) {
        let frames = self.frames;
        let left = STEREO * channel;
        let (before, after) = self.dry.split_at_mut(left + 1);
        (&mut before[left][..frames], &mut after[0][..frames])
    }

    /// Add FluidSynth's reverb and chorus to two channels, which stand outside every mixer.
    pub fn add_effects(&self, left: &mut [f32], right: &mut [f32]) {
        for pair in self.effects.chunks(STEREO) {
            let [effect_left, effect_right] = pair else {
                continue;
            };
            for place in 0..self.frames.min(left.len()).min(right.len()) {
                left[place] += effect_left[place];
                right[place] += effect_right[place];
            }
        }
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
