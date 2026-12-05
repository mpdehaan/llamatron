// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in instrument's sound: its parts, each part's settings and types, and the Mod Matrix's sources and
//! destinations.

use crate::spec;

pub struct SoundSetting;

impl SoundSetting {
    pub const ENGINE: &'static str = "engine";
    pub const VOLUME: &'static str = "volume";
    pub const VOICES: &'static str = "voices";
    pub const LEGATO: &'static str = "legato";
    pub const GLIDE: &'static str = "glide";
    pub const FILTER_SHARING: &'static str = "filter_sharing";
    pub const OSCILLATORS: &'static str = "oscillators";
    pub const ENVELOPES: &'static str = "envelopes";
    pub const FILTER: &'static str = "filter";
    pub const LFOS: &'static str = "lfos";
    pub const EFFECTS: &'static str = "effects";
    pub const MATRIX: &'static str = "matrix";
}

pub struct SoundPart;

impl SoundPart {
    pub const OSCILLATORS: &'static str = "oscillators";
    pub const ENV1: &'static str = "env1";
    pub const ENV2: &'static str = "env2";
    pub const ENV3: &'static str = "env3";
    pub const FILTER: &'static str = "filter";
}

pub struct PartSetting;

impl PartSetting {
    pub const TYPE: &'static str = "type";
    pub const OSCILLATORS: &'static str = "oscillators";
    pub const WAVE: &'static str = "wave";
    pub const PULSE_WIDTH: &'static str = "pulse_width";
    pub const MODULATION: &'static str = "modulation";
    pub const INTERVAL: &'static str = "interval";
    pub const ARPEGGIO: &'static str = "arpeggio";
    pub const CHIP_VOICE: &'static str = "chip_voice";
    pub const DUTY: &'static str = "duty";
    pub const WAVE_SHAPE: &'static str = "wave_shape";
    pub const NOISE: &'static str = "noise";
    pub const SWEEP_PACE: &'static str = "sweep_pace";
    pub const SWEEP_DIRECTION: &'static str = "sweep_direction";
    pub const SWEEP_STEP: &'static str = "sweep_step";
    pub const ACID_WAVE: &'static str = "acid_wave";
    pub const TUNING: &'static str = "tuning";
    pub const MACHINE: &'static str = "machine";
    pub const KNOBS: &'static str = "knobs";
    pub const CHOKE: &'static str = "choke";
    pub const OVERLAP: &'static str = "overlap";
    pub const ATTACK: &'static str = "attack";
    pub const ATTACK_CURVE: &'static str = "attack_curve";
    pub const HOLD: &'static str = "hold";
    pub const DECAY: &'static str = "decay";
    pub const SNAP: &'static str = "snap";
    pub const SUSTAIN: &'static str = "sustain";
    pub const RELEASE: &'static str = "release";
    pub const TRIGGER: &'static str = "trigger";
    pub const TRIGGER_TIME: &'static str = "trigger_time";
    pub const RESPONSE: &'static str = "response";
    pub const MEMORY: &'static str = "memory";
    pub const AGE: &'static str = "age";
    pub const STABILITY: &'static str = "stability";
    pub const ACCENT: &'static str = "accent";
    pub const ACCENT_THRESHOLD: &'static str = "accent_threshold";
    pub const ACCENT_SWEEP: &'static str = "accent_sweep";
    pub const ACCENT_DECAY: &'static str = "accent_decay";
    pub const AMP_DECAY: &'static str = "amp_decay";
    pub const SOFT_ATTACK: &'static str = "soft_attack";
    pub const START_LEVEL: &'static str = "start_level";
    pub const LEVEL_PACE: &'static str = "level_pace";
    pub const LEVEL_DIRECTION: &'static str = "level_direction";
    pub const CUTOFF: &'static str = "cutoff";
    pub const RESONANCE: &'static str = "resonance";
    pub const SLOPE: &'static str = "slope";
    pub const MODE: &'static str = "mode";
    pub const ENV_AMOUNT: &'static str = "env_amount";
    pub const KEY_TRACK: &'static str = "key_track";
    pub const DRIVE: &'static str = "drive";
    pub const GATE_MODE: &'static str = "gate_mode";
    pub const OPEN: &'static str = "open";
    pub const SIGNAL: &'static str = "signal";
    pub const PING_TIME: &'static str = "ping_time";
}

pub struct OscillatorType;

impl OscillatorType {
    pub const BASIC: &'static str = "basic";
    pub const ASHEVILLE: &'static str = "asheville";
    pub const SID: &'static str = "sid";
    pub const POCKET: &'static str = "pocket";
    pub const ACID: &'static str = "acid";
    pub const DRUM: &'static str = "drum";
}

pub struct EnvelopeType;

impl EnvelopeType {
    pub const ADSR: &'static str = "adsr";
    pub const AR: &'static str = "ar";
    pub const ASR: &'static str = "asr";
    pub const SID_ADSR: &'static str = "sid_adsr";
    pub const VACTROL: &'static str = "vactrol";
    pub const ACID_GATE: &'static str = "acid_gate";
    pub const CHIP_STEPS: &'static str = "chip_steps";
}

pub struct VactrolCell;

impl VactrolCell {
    pub const FAST: &'static str = "fast";
    pub const CLASSIC: &'static str = "classic";
    pub const SLOW: &'static str = "slow";
    pub const LAZY: &'static str = "lazy";
}

pub struct VactrolLight;

impl VactrolLight {
    pub const STRIKE: &'static str = "strike";
    pub const GATE: &'static str = "gate";
}

pub struct FilterSharing;

impl FilterSharing {
    pub const PER_NOTE: &'static str = "per_note";
    pub const SHARED: &'static str = "shared";
}

pub struct GlideShape;

impl GlideShape {
    pub const FIXED_LOG: &'static str = "fixed_log";
    pub const FIXED_LINEAR: &'static str = "fixed_linear";
    pub const LINEAR: &'static str = "linear";
}

pub static GLIDE_SHAPES: &[&str] = &[
    GlideShape::FIXED_LOG,
    GlideShape::FIXED_LINEAR,
    GlideShape::LINEAR,
];

pub struct GateMode;

impl GateMode {
    pub const VCA: &'static str = "vca";
    pub const LOWPASS: &'static str = "lowpass";
    pub const BOTH: &'static str = "both";
}

pub struct GateInput;

impl GateInput {
    pub const OSCILLATOR: &'static str = "oscillator";
    pub const PING: &'static str = "ping";
    pub const BOTH: &'static str = "both";
}

pub struct MatrixSetting;

impl MatrixSetting {
    pub const SOURCE: &'static str = "source";
    pub const VIA: &'static str = "via";
    pub const DESTINATION: &'static str = "destination";
    pub const AMOUNT: &'static str = "amount";
}

pub struct MatrixSource;

impl MatrixSource {
    pub const NONE: &'static str = "none";
    pub const ENV1: &'static str = "env1";
    pub const ENV2: &'static str = "env2";
    pub const ENV3: &'static str = "env3";
    pub const LFO1: &'static str = "lfo1";
    pub const LFO2: &'static str = "lfo2";
    pub const LFO3: &'static str = "lfo3";
    pub const LFO4: &'static str = "lfo4";
    pub const VELOCITY: &'static str = "velocity";
    pub const KEY: &'static str = "key";
    pub const RANDOM: &'static str = "random";
}

pub struct MatrixDestination;

impl MatrixDestination {
    pub const NONE: &'static str = "none";
    pub const PITCH: &'static str = "pitch";
    pub const PULSE_WIDTH: &'static str = "pulse_width";
    pub const DETUNE: &'static str = "detune";
    pub const CUTOFF: &'static str = "cutoff";
    pub const RESONANCE: &'static str = "resonance";
    pub const AMP: &'static str = "amp";
}

pub struct OscillatorSetting;

impl OscillatorSetting {
    pub const WAVEFORM: &'static str = "waveform";
    pub const DETUNE: &'static str = "detune";
    pub const LEVEL: &'static str = "level";
}

pub struct EffectSetting;

impl EffectSetting {
    pub const EFFECT: &'static str = "effect";
    pub const BITS: &'static str = "bits";
    pub const RATE: &'static str = "rate";
    pub const CURVE: &'static str = "curve";
    pub const AMOUNT: &'static str = "amount";
    pub const MIX: &'static str = "mix";
}

pub struct SoundEngine;

impl SoundEngine {
    pub const BASIC: &'static str = "basic";
    pub const DRUM: &'static str = "drum";
    pub const ASHEVILLE: &'static str = "asheville";
    pub const SID: &'static str = "sid";
    pub const POCKET: &'static str = "pocket";
    pub const OH3: &'static str = "oh3";
}

pub struct AcidWave;

impl AcidWave {
    pub const SAW: &'static str = "saw";
    pub const SQUARE: &'static str = "square";
}

pub struct Waveform;

impl Waveform {
    pub const OFF: &'static str = "off";
    pub const SQUARE: &'static str = "square";
    pub const SAW: &'static str = "saw";
    pub const SINE: &'static str = "sine";
    pub const TRIANGLE: &'static str = "triangle";
    pub const PULSE: &'static str = "pulse";
}

pub struct SidWave;

impl SidWave {
    pub const TRIANGLE: &'static str = "triangle";
    pub const SAW: &'static str = "saw";
    pub const PULSE: &'static str = "pulse";
    pub const NOISE: &'static str = "noise";
}

pub struct Modulation;

impl Modulation {
    pub const OFF: &'static str = "off";
    pub const RING: &'static str = "ring";
    pub const SYNC: &'static str = "sync";
}

pub struct ChipVoice;

impl ChipVoice {
    pub const PULSE: &'static str = "pulse";
    pub const WAVE: &'static str = "wave";
    pub const NOISE: &'static str = "noise";
}

pub struct Duty;

impl Duty {
    pub const EIGHTH: &'static str = "eighth";
    pub const QUARTER: &'static str = "quarter";
    pub const HALF: &'static str = "half";
    pub const THREE_QUARTERS: &'static str = "three_quarters";
}

pub struct ChipDirection;

impl ChipDirection {
    pub const UP: &'static str = "up";
    pub const DOWN: &'static str = "down";
}

pub struct WaveShape;

impl WaveShape {
    pub const TRIANGLE: &'static str = "triangle";
    pub const SAW: &'static str = "saw";
    pub const SQUARE: &'static str = "square";
    pub const SINE: &'static str = "sine";
    pub const ORGAN: &'static str = "organ";
}

pub struct Noise;

impl Noise {
    pub const LONG: &'static str = "long";
    pub const SHORT: &'static str = "short";
}

pub struct LfoSetting;

impl LfoSetting {
    pub const ON: &'static str = "on";
    pub const SHAPE: &'static str = "shape";
    pub const RATE: &'static str = "rate";
    pub const RESTART: &'static str = "restart";
}

pub struct LfoShape;

impl LfoShape {
    pub const SINE: &'static str = "sine";
    pub const TRIANGLE: &'static str = "triangle";
    pub const SAW_UP: &'static str = "saw_up";
    pub const SAW_DOWN: &'static str = "saw_down";
    pub const SQUARE: &'static str = "square";
    pub const SAMPLE_AND_HOLD: &'static str = "sample_and_hold";
}

pub struct FilterType;

impl FilterType {
    pub const NONE: &'static str = "none";
    pub const LADDER: &'static str = "ladder";
    pub const MULTIMODE: &'static str = "multimode";
    pub const SALLEN_KEY: &'static str = "sallen_key";
    pub const DIODE: &'static str = "diode";
    pub const OTA: &'static str = "ota";
    pub const LOW_PASS_GATE: &'static str = "low_pass_gate";
}

pub struct FilterMode;

impl FilterMode {
    pub const LOW: &'static str = "low";
    pub const BAND: &'static str = "band";
    pub const HIGH: &'static str = "high";
    pub const NOTCH: &'static str = "notch";
}

pub struct Curve;

impl Curve {
    pub const SOFT: &'static str = "soft";
    pub const WARM: &'static str = "warm";
    pub const HARD: &'static str = "hard";
    pub const FOLD: &'static str = "fold";
    pub const WRAP: &'static str = "wrap";
}

pub struct DrumMachine;

impl DrumMachine {
    pub const KICK: &'static str = "kick";
}

pub static SOUND_ENGINES: &[&str] = &["basic", "drum", "asheville", "sid", "pocket", "oh3"];

pub static ENGINES_OF_ROLE: &[(&str, &[&str])] = &[
    ("normal", &["basic", "asheville", "sid", "pocket", "oh3"]),
    ("percussion", &["drum"]),
];

pub static ACID_WAVES: &[&str] = &["saw", "square"];

pub static WAVEFORMS: &[&str] = &["square", "saw", "sine", "triangle", "pulse"];

pub static OSCILLATOR_WAVEFORMS: &[&str] = &["off", "square", "saw", "sine", "triangle", "pulse"];

pub static SID_WAVES: &[&str] = &["triangle", "saw", "pulse", "noise"];

pub static MODULATIONS: &[&str] = &["off", "ring", "sync"];

pub static CHIP_VOICES: &[&str] = &["pulse", "wave", "noise"];

pub static DUTIES: &[&str] = &["eighth", "quarter", "half", "three_quarters"];

pub static CHIP_DIRECTIONS: &[&str] = &["down", "up"];

pub static WAVE_SHAPES: &[&str] = &["triangle", "saw", "square", "sine", "organ"];

pub static NOISES: &[&str] = &["long", "short"];

pub static LFO_SHAPES: &[&str] = &[
    "sine",
    "triangle",
    "saw_up",
    "saw_down",
    "square",
    "sample_and_hold",
    "smooth_random",
];

/// When a modulator's cycle starts again.
pub static LFO_TYPES: &[&str] = &["lfo", "snail"];

pub static LFO_RESTARTS: &[&str] = &["each_note", "each_scene", "on_play", "never"];

pub static FILTER_TYPES: &[&str] = &[
    "none",
    "ladder",
    "multimode",
    "sallen_key",
    "diode",
    "ota",
    "low_pass_gate",
];

pub static AMP_TYPES: &[&str] = &["clean", "transistor", "ota_vca", "low_pass_gate_amp"];

pub static OSCILLATOR_TYPES: &[&str] = &["basic", "asheville", "sid", "pocket", "acid", "drum"];

pub static ENVELOPE_TYPES: &[&str] = &[
    "none",
    "adsr",
    "ar",
    "asr",
    "sid_adsr",
    "vactrol",
    "acid_gate",
    "chip_steps",
];

pub static PARTS: &[&str] = &["oscillators", "env1", "env2", "env3", "filter"];

pub static ENVELOPE_PARTS: &[&str] = &["env1", "env2", "env3"];

pub static VACTROL_TRIGGERS: &[&str] = &["trigger", "gate"];

pub static FILTER_SHARINGS: &[&str] = &["per_note", "shared"];

pub static GATE_MODES: &[&str] = &["vca", "lowpass", "both"];

pub static GATE_INPUTS: &[&str] = &["oscillator", "ping", "both"];

pub static LADDER_SLOPES: &[i64] = &[6, 12, 18, 24];

pub static MATRIX_SOURCES: &[&str] = &[
    "none",
    "env1",
    "env2",
    "env3",
    "lfo1",
    "lfo2",
    "lfo3",
    "lfo4",
    "lfo1_slow_x",
    "lfo1_slow_y",
    "lfo1_slow_z",
    "lfo1_slower_x",
    "lfo1_slower_y",
    "lfo1_slower_z",
    "lfo1_slowest_x",
    "lfo1_slowest_y",
    "lfo1_slowest_z",
    "lfo2_slow_x",
    "lfo2_slow_y",
    "lfo2_slow_z",
    "lfo2_slower_x",
    "lfo2_slower_y",
    "lfo2_slower_z",
    "lfo2_slowest_x",
    "lfo2_slowest_y",
    "lfo2_slowest_z",
    "lfo3_slow_x",
    "lfo3_slow_y",
    "lfo3_slow_z",
    "lfo3_slower_x",
    "lfo3_slower_y",
    "lfo3_slower_z",
    "lfo3_slowest_x",
    "lfo3_slowest_y",
    "lfo3_slowest_z",
    "lfo4_slow_x",
    "lfo4_slow_y",
    "lfo4_slow_z",
    "lfo4_slower_x",
    "lfo4_slower_y",
    "lfo4_slower_z",
    "lfo4_slowest_x",
    "lfo4_slowest_y",
    "lfo4_slowest_z",
    "velocity",
    "random",
    "osc",
    "osc1",
    "osc2",
    "osc3",
];

/// How a Mod Matrix route reads its source: from minus its amount to plus it, or from nothing to its amount.
pub static MATRIX_POLARITIES: &[&str] = &["bipolar", "unipolar"];

/// The sources that swing from -1 to 1 rather than rising from 0 to 1.
pub static BIPOLAR_SOURCES: &[&str] = &[
    "lfo1",
    "lfo2",
    "lfo3",
    "lfo4",
    "lfo1_slow_x",
    "lfo1_slow_y",
    "lfo1_slow_z",
    "lfo1_slower_x",
    "lfo1_slower_y",
    "lfo1_slower_z",
    "lfo1_slowest_x",
    "lfo1_slowest_y",
    "lfo1_slowest_z",
    "lfo2_slow_x",
    "lfo2_slow_y",
    "lfo2_slow_z",
    "lfo2_slower_x",
    "lfo2_slower_y",
    "lfo2_slower_z",
    "lfo2_slowest_x",
    "lfo2_slowest_y",
    "lfo2_slowest_z",
    "lfo3_slow_x",
    "lfo3_slow_y",
    "lfo3_slow_z",
    "lfo3_slower_x",
    "lfo3_slower_y",
    "lfo3_slower_z",
    "lfo3_slowest_x",
    "lfo3_slowest_y",
    "lfo3_slowest_z",
    "lfo4_slow_x",
    "lfo4_slow_y",
    "lfo4_slow_z",
    "lfo4_slower_x",
    "lfo4_slower_y",
    "lfo4_slower_z",
    "lfo4_slowest_x",
    "lfo4_slowest_y",
    "lfo4_slowest_z",
    "random",
    "osc",
    "osc1",
    "osc2",
    "osc3",
];

pub static MATRIX_DESTINATIONS: &[&str] = &[
    "none",
    "pitch",
    "pulse_width",
    "detune",
    "fine",
    "interval",
    "level",
    "osc1_pitch",
    "osc1_pulse_width",
    "osc1_detune",
    "osc1_fine",
    "osc1_mix",
    "osc2_pitch",
    "osc2_pulse_width",
    "osc2_detune",
    "osc2_fine",
    "osc2_mix",
    "osc3_pitch",
    "osc3_pulse_width",
    "osc3_detune",
    "osc3_fine",
    "osc3_mix",
    "tone",
    "driven_by",
    "fold_over",
    "blur",
    "shred",
    "low_pass",
    "envelope",
    "env_mod",
    "octave_up",
    "octave_down",
    "sub",
    "drive",
    "harmonics",
    "spread",
    "morph",
    "fold",
    "attack",
    "hold",
    "decay",
    "curve",
    "bend",
    "bend_time",
    "grain",
    "cutoff",
    "resonance",
    "amp",
    "lfo1_rate",
    "lfo2_rate",
    "lfo3_rate",
    "lfo4_rate",
    "lfo1_slow",
    "lfo1_slower",
    "lfo2_slow",
    "lfo2_slower",
    "lfo3_slow",
    "lfo3_slower",
    "lfo4_slow",
    "lfo4_slower",
    "fx1_speed",
    "fx2_speed",
    "fx3_speed",
    "fx4_speed",
    spec::FX1_LOW_BOOST,
    spec::FX1_LOW_ATTEN,
    spec::FX1_HIGH_BOOST,
    spec::FX1_BANDWIDTH,
    spec::FX1_HIGH_ATTEN,
    spec::FX2_LOW_BOOST,
    spec::FX2_LOW_ATTEN,
    spec::FX2_HIGH_BOOST,
    spec::FX2_BANDWIDTH,
    spec::FX2_HIGH_ATTEN,
    spec::FX3_LOW_BOOST,
    spec::FX3_LOW_ATTEN,
    spec::FX3_HIGH_BOOST,
    spec::FX3_BANDWIDTH,
    spec::FX3_HIGH_ATTEN,
    spec::FX4_LOW_BOOST,
    spec::FX4_LOW_ATTEN,
    spec::FX4_HIGH_BOOST,
    spec::FX4_BANDWIDTH,
    spec::FX4_HIGH_ATTEN,
    spec::FX1_LOW_FREQ,
    spec::FX1_HIGH_FREQ,
    spec::FX1_SHELF,
    spec::FX1_LOW_GAIN,
    spec::FX1_HIGH_GAIN,
    spec::FX1_TILT,
    spec::FX1_PIVOT,
    spec::FX2_LOW_FREQ,
    spec::FX2_HIGH_FREQ,
    spec::FX2_SHELF,
    spec::FX2_LOW_GAIN,
    spec::FX2_HIGH_GAIN,
    spec::FX2_TILT,
    spec::FX2_PIVOT,
    spec::FX3_LOW_FREQ,
    spec::FX3_HIGH_FREQ,
    spec::FX3_SHELF,
    spec::FX3_LOW_GAIN,
    spec::FX3_HIGH_GAIN,
    spec::FX3_TILT,
    spec::FX3_PIVOT,
    spec::FX4_LOW_FREQ,
    spec::FX4_HIGH_FREQ,
    spec::FX4_SHELF,
    spec::FX4_LOW_GAIN,
    spec::FX4_HIGH_GAIN,
    spec::FX4_TILT,
    spec::FX4_PIVOT,
    spec::FX1_VOWEL,
    spec::FX2_VOWEL,
    spec::FX3_VOWEL,
    spec::FX4_VOWEL,
];

pub static FILTER_MODES: &[&str] = &["low", "band", "high", "notch"];

pub static SALLEN_KEY_MODES: &[&str] = &["low", "high"];

pub static CURVES: &[&str] = &["soft", "warm", "hard", "fold", "wrap"];
