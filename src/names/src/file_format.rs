// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's names: its sections, each object's settings, and the values a setting takes, each a constant every
//! crate reads from here.

pub struct Section;

impl Section {
    pub const SCALES: &'static str = "scales";
    pub const PATTERNS: &'static str = "patterns";
    pub const TRACKS: &'static str = "tracks";
    pub const CHAINS: &'static str = "chains";
    pub const GROOVES: &'static str = "grooves";
    pub const INSTRUMENTS: &'static str = "instruments";
    pub const DRAWS: &'static str = "draws";
    pub const SONGS: &'static str = "songs";
    pub const SCENES: &'static str = "scenes";
}

pub struct SetlistSetting;

impl SetlistSetting {
    pub const VERSION: &'static str = "version";
    pub const TITLE: &'static str = "title";
    pub const AUTHOR: &'static str = "author";
    pub const DESCRIPTION: &'static str = "description";
    pub const NOTES: &'static str = "notes";
    pub const STEP_SIZE: &'static str = "step_size";
    pub const DEFAULT_OCTAVE: &'static str = "default_octave";
    pub const DEFAULT_DRUM_OCTAVE: &'static str = "default_drum_octave";
    pub const OCTAVE_LABELS: &'static str = "octave_labels";
    pub const DEFAULT_FOLLOW_ACTION: &'static str = "default_follow_action";
    pub const REAL_TIME: &'static str = "real_time";
    pub const VISUALIZER: &'static str = "visualizer";
    pub const HIDDEN_VISUALIZERS: &'static str = "hidden_visualizers";
    pub const GENERATOR_ORDER: &'static str = "generator_order";
    pub const PROTECTED: &'static str = "protected";
}

pub const OPEN_GENERATOR_TYPES: &str = "open_generator_types";
pub struct SongSetting;

impl SongSetting {
    pub const TEMPO: &'static str = "tempo";
    pub const TIME_SIGNATURE: &'static str = "time_signature";
    pub const ENTRY_SIZE: &'static str = "entry_size";
    pub const SCALE: &'static str = "scale";
    pub const GROOVE: &'static str = "groove";
    pub const GENRE: &'static str = "genre";
    pub const SUBGENRE: &'static str = "subgenre";
    pub const VARIANT: &'static str = "variant";
    pub const LIVE_RESPONSIVENESS: &'static str = "live_responsiveness";
    pub const VISUALIZER: &'static str = "visualizer";
    pub const PREVIEW_INSTRUMENT: &'static str = "preview_instrument";
    pub const WIZARD: &'static str = "wizard";
}

pub struct LiveResponsiveness;

impl LiveResponsiveness {
    pub const NEXT_BAR: &'static str = "next_bar";
    pub const CLIP_RESTART: &'static str = "clip_restart";
    pub const ASAP: &'static str = "asap";
}

pub static LIVE_RESPONSIVENESSES: &[&str] = &["next_bar", "clip_restart", "asap"];
pub static VISUALIZER_NAMES: &[&str] = &[
    "lava_lamp",
    "piano_roll",
    "spectrum",
    "llamas",
    "hypercube",
    "pipes",
    "plasma",
    "maze",
    "mystify",
    "laser_llama",
    "mandelbrot",
    "digital_rain",
    "cycle",
];
pub struct ScaleSetting;

impl ScaleSetting {
    pub const ROOT: &'static str = "root";
    pub const TYPE: &'static str = "type";
}

pub struct GrooveSetting;

impl GrooveSetting {
    pub const CELLS: &'static str = "cells";
    pub const CELL_LENGTH: &'static str = "cell_length";
    /// The groove a set, song or scene names to play straight, with no groove.
    pub const NO_GROOVE: &'static str = "none";
}

pub struct TrackSetting;

impl TrackSetting {
    pub const DRUM: &'static str = "drum";
    pub const MUTE: &'static str = "mute";
    pub const SOLO: &'static str = "solo";
    pub const TRANSPOSE: &'static str = "transpose";
    pub const LOWEST_OCTAVE: &'static str = "lowest_octave";
    pub const HIGHEST_OCTAVE: &'static str = "highest_octave";
    pub const CC: &'static str = "cc";
    pub const GROOVE: &'static str = "groove";
    pub const INSTRUMENT: &'static str = "instrument";
    pub const DEFAULT_VELOCITY: &'static str = "default_velocity";
    pub const ACCENT: &'static str = "accent";
    pub const VELOCITY: &'static str = "velocity";
    pub const CHAINS: &'static str = "chains";
    pub const BUILT_IN: &'static str = "built_in";
}

pub struct PatternSetting;

impl PatternSetting {
    pub const STEPS: &'static str = "steps";
    pub const STEP_SIZE: &'static str = "step_size";
    pub const TIME_SIGNATURE: &'static str = "time_signature";
    pub const ENTRY_SIZE: &'static str = "entry_size";
    pub const DRUM: &'static str = "drum";
    pub const DIRECTION: &'static str = "direction";
    pub const GROUP: &'static str = "group";
    pub const SCALE_LENGTH: &'static str = "scale_length";
}

pub struct Row;

impl Row {
    pub const DEGREE: &'static str = "degree";
    pub const GATE: &'static str = "gate";
    pub const DOT: &'static str = "dot";
    pub const ACCIDENTAL: &'static str = "accidental";
    pub const OCTAVE: &'static str = "octave";
    pub const CHORD: &'static str = "chord";
    pub const INVERSION: &'static str = "inversion";
    pub const DOUBLE: &'static str = "double";
    pub const OMIT: &'static str = "omit";
    pub const BASS: &'static str = "bass";
    pub const BASS_OCTAVE: &'static str = "bass_octave";
    pub const TENSION: &'static str = "tension";
    pub const CHORD_SCALE: &'static str = "chord_scale";
    pub const VELOCITY: &'static str = "velocity";
    pub const ACCENT: &'static str = "accent";
    pub const PROBABILITY: &'static str = "probability";
    pub const GLIDE: &'static str = "glide";
    pub const TIE: &'static str = "tie";
    pub const RATCHET: &'static str = "ratchet";
    pub const RATCHET_OFFSET: &'static str = "ratchet_offset";
    pub const GRAB: &'static str = "grab";
    pub const KEYSWITCH: &'static str = "keyswitch";
    pub const CC1: &'static str = "cc1";
    pub const CC2: &'static str = "cc2";
    pub const CC3: &'static str = "cc3";
    pub const CC4: &'static str = "cc4";
    pub const SLIDE: &'static str = "slide";
    pub const AD_NOTE: &'static str = "ad_note";
    pub const BD_NOTE: &'static str = "bd_note";
    pub const CD_NOTE: &'static str = "cd_note";
    pub const DD_NOTE: &'static str = "dd_note";
    pub const ED_NOTE: &'static str = "ed_note";
    pub const FD_NOTE: &'static str = "fd_note";
    pub const GD_NOTE: &'static str = "gd_note";
    pub const HD_NOTE: &'static str = "hd_note";
    pub const AD_VELOCITY: &'static str = "ad_velocity";
    pub const BD_VELOCITY: &'static str = "bd_velocity";
    pub const CD_VELOCITY: &'static str = "cd_velocity";
    pub const DD_VELOCITY: &'static str = "dd_velocity";
    pub const ED_VELOCITY: &'static str = "ed_velocity";
    pub const FD_VELOCITY: &'static str = "fd_velocity";
    pub const GD_VELOCITY: &'static str = "gd_velocity";
    pub const HD_VELOCITY: &'static str = "hd_velocity";
    pub const AD_RESET: &'static str = "ad_reset";
    pub const BD_RESET: &'static str = "bd_reset";
    pub const CD_RESET: &'static str = "cd_reset";
    pub const DD_RESET: &'static str = "dd_reset";
    pub const ED_RESET: &'static str = "ed_reset";
    pub const FD_RESET: &'static str = "fd_reset";
    pub const GD_RESET: &'static str = "gd_reset";
    pub const HD_RESET: &'static str = "hd_reset";
    pub const STOP_C1: &'static str = "stop_c1";
    pub const STOP_C2: &'static str = "stop_c2";
    pub const STOP_C3: &'static str = "stop_c3";
    pub const STOP_C4: &'static str = "stop_c4";
    pub const STOP_C5: &'static str = "stop_c5";
    pub const RESTART_C1: &'static str = "restart_c1";
    pub const RESTART_C2: &'static str = "restart_c2";
    pub const RESTART_C3: &'static str = "restart_c3";
    pub const RESTART_C4: &'static str = "restart_c4";
    pub const RESTART_C5: &'static str = "restart_c5";
    pub const MUTE_C1: &'static str = "mute_c1";
    pub const MUTE_C2: &'static str = "mute_c2";
    pub const MUTE_C3: &'static str = "mute_c3";
    pub const MUTE_C4: &'static str = "mute_c4";
    pub const MUTE_C5: &'static str = "mute_c5";
}

pub struct ClipSlotSetting;

impl ClipSlotSetting {
    pub const NAME: &'static str = "name";
    pub const PATTERN: &'static str = "pattern";
    pub const PATTERNS: &'static str = "patterns";
    pub const PATTERN_ORDER: &'static str = "pattern_order";
    pub const CHAINS: &'static str = "chains";
    pub const DENSITY_START: &'static str = "density_start";
    pub const DENSITY_END: &'static str = "density_end";
    pub const DENSITY_OVER: &'static str = "density_over";
    pub const DENSITY_THEN: &'static str = "density_then";
    pub const ARTICULATE_START: &'static str = "articulate_start";
    pub const ARTICULATE_END: &'static str = "articulate_end";
    pub const ARTICULATE_OVER: &'static str = "articulate_over";
    pub const ARTICULATE_THEN: &'static str = "articulate_then";
    pub const LOOP: &'static str = "loop";
    pub const REPEAT: &'static str = "repeat";
    pub const DIRECTION: &'static str = "direction";
    pub const MORPH_TO: &'static str = "morph_to";
    pub const MORPH_STYLE: &'static str = "morph_style";
    pub const GRAB_TRACK: &'static str = "grab_track";
    pub const FOLLOW_ACTION: &'static str = "follow_action";
    pub const SCALE: &'static str = "scale";
    pub const BUILT_IN: &'static str = "built_in";
    pub const RESET_DRAWS: &'static str = "reset_draws";
}

pub struct SceneSetting;

impl SceneSetting {
    pub const NAME: &'static str = "name";
    pub const REPEAT: &'static str = "repeat";
    pub const SCALE: &'static str = "scale";
    pub const TEMPO: &'static str = "tempo";
    pub const TEMPO_IN_START: &'static str = "tempo_in_start";
    pub const TEMPO_IN_END: &'static str = "tempo_in_end";
    pub const TEMPO_IN_OVER: &'static str = "tempo_in_over";
    pub const TEMPO_OUT_START: &'static str = "tempo_out_start";
    pub const TEMPO_OUT_END: &'static str = "tempo_out_end";
    pub const TEMPO_OUT_OVER: &'static str = "tempo_out_over";
    pub const RESET_DRAWS: &'static str = "reset_draws";
    pub const GROOVE: &'static str = "groove";
    pub const LAUNCH_TOGETHER: &'static str = "launch_together";
    pub const SECTION: &'static str = "section";
    pub const CHAINS: &'static str = "chains";
    pub const DENSITY_START: &'static str = "density_start";
    pub const DENSITY_END: &'static str = "density_end";
    pub const DENSITY_OVER: &'static str = "density_over";
    pub const DENSITY_THEN: &'static str = "density_then";
    pub const ARTICULATE_START: &'static str = "articulate_start";
    pub const ARTICULATE_END: &'static str = "articulate_end";
    pub const ARTICULATE_OVER: &'static str = "articulate_over";
    pub const ARTICULATE_THEN: &'static str = "articulate_then";
    pub const TRACKS: &'static str = "tracks";
}

pub struct RampWay;

impl RampWay {
    pub const IN: &'static str = "in";
    pub const OUT: &'static str = "out";
}

pub struct RampPart;

impl RampPart {
    pub const START: &'static str = "start";
    pub const END: &'static str = "end";
    pub const OVER: &'static str = "over";
}

pub static RAMP_WAYS: &[&str] = &["in", "out"];
pub static RAMP_PARTS: &[&str] = &["start", "end", "over"];
pub struct VelocitySetting;

impl VelocitySetting {
    pub const LEVEL: &'static str = "velocity";
    pub const IN_START: &'static str = "velocity_in_start";
    pub const IN_END: &'static str = "velocity_in_end";
    pub const IN_OVER: &'static str = "velocity_in_over";
    pub const OUT_START: &'static str = "velocity_out_start";
    pub const OUT_END: &'static str = "velocity_out_end";
    pub const OUT_OVER: &'static str = "velocity_out_over";
}

pub static VELOCITY_RAMP_SETTINGS: &[(&[&str], &str)] = &[
    (&["in", "start"], "velocity_in_start"),
    (&["in", "end"], "velocity_in_end"),
    (&["in", "over"], "velocity_in_over"),
    (&["out", "start"], "velocity_out_start"),
    (&["out", "end"], "velocity_out_end"),
    (&["out", "over"], "velocity_out_over"),
];
pub static VELOCITY_SETTINGS: &[&str] = &[
    "velocity",
    "velocity_in_start",
    "velocity_in_end",
    "velocity_in_over",
    "velocity_out_start",
    "velocity_out_end",
    "velocity_out_over",
];
pub static TEMPO_RAMP_SETTINGS: &[(&[&str], &str)] = &[
    (&["in", "start"], "tempo_in_start"),
    (&["in", "end"], "tempo_in_end"),
    (&["in", "over"], "tempo_in_over"),
    (&["out", "start"], "tempo_out_start"),
    (&["out", "end"], "tempo_out_end"),
    (&["out", "over"], "tempo_out_over"),
];
pub struct DrawName;

impl DrawName {
    pub const AD: &'static str = "AD";
    pub const BD: &'static str = "BD";
    pub const CD: &'static str = "CD";
    pub const DD: &'static str = "DD";
    pub const ED: &'static str = "ED";
    pub const FD: &'static str = "FD";
    pub const GD: &'static str = "GD";
    pub const HD: &'static str = "HD";
}

pub struct DrawSetting;

impl DrawSetting {
    pub const DIRECTION: &'static str = "direction";
    pub const SLOTS: &'static str = "slots";
    pub const VALUE_MIN: &'static str = "value_min";
    pub const VALUE_MAX: &'static str = "value_max";
    pub const CONDITIONS_REDRAW: &'static str = "conditions_redraw";
}

pub struct DrawDirection;

impl DrawDirection {
    pub const SERIAL: &'static str = "serial";
    pub const ANY: &'static str = "any";
}

pub struct RegisterUse;

impl RegisterUse {
    pub const ADD: i64 = 1;
    pub const SUBTRACT: i64 = -1;
    pub const OFF: i64 = 0;
}

pub static REGISTER_USES: &[i64] = &[1, -1];
pub struct StatementPart;

impl StatementPart {
    pub const REGISTER: &'static str = "register";
    pub const OPERATOR: &'static str = "operator";
    pub const VALUE: &'static str = "value";
    pub const COMPARISON: &'static str = "comparison";
    pub const AGAINST: &'static str = "against";
}

pub struct Operator;

impl Operator {
    pub const LESS: &'static str = "<";
    pub const AT_MOST: &'static str = "<=";
    pub const SAME: &'static str = "=";
    pub const AT_LEAST: &'static str = ">=";
    pub const MORE: &'static str = ">";
    pub const ODD: &'static str = "odd";
    pub const EVEN: &'static str = "even";
    pub const DIFFERENT: &'static str = "!=";
    pub const PLUS: &'static str = "+";
    pub const MINUS: &'static str = "-";
    pub const REMAINDER: &'static str = "%";
    pub const TIMES: &'static str = "*";
    pub const DIVIDED_BY: &'static str = "/";
}

pub static COMPARING_OPERATORS: &[&str] = &["<", "<=", "=", ">=", ">", "!="];
pub static PARITY_OPERATORS: &[&str] = &["odd", "even"];
pub static ARITHMETIC_OPERATORS: &[&str] = &["+", "-", "%", "*", "/"];
pub static DIVIDING_OPERATORS: &[&str] = &["%", "/"];
pub static OPERATORS: &[&str] = &[
    "<", "<=", "=", ">=", ">", "odd", "even", "!=", "+", "-", "%", "*", "/",
];
pub static RESULT_COMPARISONS: &[&str] = &["<=", "<", "=", ">", ">=", "!="];
pub struct ChainSetting;

impl ChainSetting {
    pub const STEPS: &'static str = "steps";
}

pub struct Direction;

impl Direction {
    pub const FORWARD: &'static str = "forward";
    pub const REVERSE_A: &'static str = "reverse_a";
    pub const REVERSE_B: &'static str = "reverse_b";
    pub const ALTERNATE: &'static str = "alternate";
    pub const PENDULUM: &'static str = "pendulum";
    pub const RANDOM: &'static str = "random";
    pub const BROWNIAN: &'static str = "brownian";
    pub const EITHERWAY: &'static str = "eitherway";
}

pub struct PatternOrder;

impl PatternOrder {
    pub const FORWARD: &'static str = "forward";
    pub const REVERSE_A: &'static str = "reverse_a";
    pub const REVERSE_B: &'static str = "reverse_b";
    pub const ALTERNATE: &'static str = "alternate";
    pub const PENDULUM: &'static str = "pendulum";
    pub const RANDOM: &'static str = "random";
    pub const FIRST_THEN_RANDOM: &'static str = "first_then_random";
}

pub static PATTERN_ORDERS: &[&str] = &[
    "forward",
    "reverse_a",
    "reverse_b",
    "alternate",
    "pendulum",
    "random",
    "first_then_random",
];
pub static STEP_SIZE_CHOICES: &[&str] = &["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1"];
pub const ONE_BAR_WRITTEN: &str = "1 bar";
pub const BARS_WRITTEN: &str = "{count} bars";
pub static TIME_CHOICES: &[&str] = &[
    "1/64", "1/32", "1/16", "1/24", "3/32", "1/8", "1/12", "3/16", "1/4", "1/6", "1/2", "1 bar",
    "2 bars", "4 bars", "8 bars", "16 bars",
];
pub static TIME_SIGNATURE_CHOICES: &[&str] =
    &["2/4", "3/4", "4/4", "5/4", "6/8", "7/8", "9/8", "12/8"];
pub static GATE_LENGTH_CHOICES: &[&str] =
    &["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1", "2", "4"];
pub struct GateModifier;

impl GateModifier {
    pub const DOTTED: &'static str = "d";
    pub const TRIPLET: &'static str = "t";
}

pub struct Accidental;

impl Accidental {
    pub const SHARP: &'static str = "#";
    pub const FLAT: &'static str = "b";
}

pub struct InstrumentSetting;

impl InstrumentSetting {
    pub const DEVICE: &'static str = "device";
    pub const CHANNEL: &'static str = "channel";
    pub const GM_SOUND: &'static str = "gm_sound";
    pub const PAN: &'static str = "pan";
    pub const KEYSWITCHES: &'static str = "keyswitches";
    pub const KEYSWITCH_LEAD: &'static str = "keyswitch_lead";
    pub const DEFAULT_VELOCITY: &'static str = "default_velocity";
    pub const ACCENT: &'static str = "accent";
    pub const VELOCITY: &'static str = "velocity";
    pub const KIND: &'static str = "kind";
    pub const LATENCY: &'static str = "latency";
    pub const SOUND: &'static str = "sound";
    pub const PREVIEW: &'static str = "preview";
    pub const ROLE: &'static str = "role";
}

pub struct InstrumentRole;

impl InstrumentRole {
    pub const NORMAL: &'static str = "normal";
    pub const PERCUSSION: &'static str = "percussion";
}

pub struct InstrumentKind;

impl InstrumentKind {
    pub const OFF: &'static str = "off";
    pub const MIDI: &'static str = "midi";
    pub const BUILT_IN: &'static str = "built_in";
}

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
    pub const HARD_KICK: &'static str = "hard_kick";
    pub const SYNTH_KICK: &'static str = "synth_kick";
    pub const SNARE: &'static str = "snare";
    pub const CLAP: &'static str = "clap";
    pub const RIM: &'static str = "rim";
    pub const HATS: &'static str = "hats";
    pub const COWBELL: &'static str = "cowbell";
    pub const ACOUSTIC_TOM: &'static str = "acoustic_tom";
    pub const KARPLUS_DRUM: &'static str = "karplus_drum";
}

pub static INSTRUMENT_KINDS: &[&str] = &["off", "midi", "built_in"];
pub static INSTRUMENT_ROLES: &[&str] = &["normal", "percussion"];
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
];
pub static FILTER_MODES: &[&str] = &["low", "band", "high", "notch"];
pub static SALLEN_KEY_MODES: &[&str] = &["low", "high"];
pub static CURVES: &[&str] = &["soft", "warm", "hard", "fold", "wrap"];
pub static DRUM_MACHINES: &[&str] = &[
    "kick",
    "hard_kick",
    "synth_kick",
    "snare",
    "clap",
    "rim",
    "hats",
    "cowbell",
    "acoustic_tom",
    "karplus_drum",
];
pub struct KeyswitchSetting;

impl KeyswitchSetting {
    pub const NAME: &'static str = "name";
    pub const NOTE: &'static str = "note";
}

pub const KEYSWITCH_SLOT_COUNT: i64 = 10;
pub static KEYSWITCH_SLOTS: &[i64] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
pub const FLUIDSYNTH_DEVICE: &str = "*FluidSynth";
pub struct SectionKind;

impl SectionKind {
    pub const INTRO: &'static str = "intro";
    pub const VERSE: &'static str = "verse";
    pub const PRE_CHORUS: &'static str = "pre-chorus";
    pub const CHORUS: &'static str = "chorus";
    pub const POST_CHORUS: &'static str = "post-chorus";
    pub const BRIDGE: &'static str = "bridge";
    pub const SOLO: &'static str = "solo";
    pub const BREAKDOWN: &'static str = "breakdown";
    pub const BUILD: &'static str = "build";
    pub const DROP: &'static str = "drop";
    pub const GROOVE: &'static str = "groove";
    pub const INTERLUDE: &'static str = "interlude";
    pub const THEME: &'static str = "theme";
    pub const VARIATION: &'static str = "variation";
    pub const DEVELOPMENT: &'static str = "development";
    pub const ENDING: &'static str = "ending";
}

pub static SECTION_KINDS: &[&str] = &[
    "intro",
    "verse",
    "pre-chorus",
    "chorus",
    "post-chorus",
    "bridge",
    "solo",
    "breakdown",
    "build",
    "drop",
    "groove",
    "interlude",
    "theme",
    "variation",
    "development",
    "ending",
];
pub struct FollowAction;

impl FollowAction {
    pub const WITH_SCENE: &'static str = "with_scene";
    pub const NEXT: &'static str = "next";
    pub const OFF: &'static str = "off";
}

pub static FOLLOW_ACTION_CHOICES: &[&str] = &["with_scene", "next", "off"];
/// Where a clip's morph sweeps in from, in the order its picker lists them.
pub static MORPH_STYLE_CHOICES: &[&str] = &[
    crate::words::LEFT,
    crate::words::MIDDLE,
    crate::words::RIGHT,
];
pub struct OctaveLabels;

impl OctaveLabels {
    pub const LIVE: &'static str = "live";
    pub const LLAMATRON: &'static str = "llamatron";
}

pub static OCTAVE_LABEL_CHOICES: &[&str] = &["live", "llamatron"];
pub const LIVE_OCTAVE_OFFSET: i64 = 2;
pub static OCTAVE_LABEL_OFFSETS: &[(&str, i64)] = &[("live", 2), ("llamatron", 0)];
pub struct FileLayout;

impl FileLayout {
    pub const NAME: &'static str = "name";
    pub const KIND: &'static str = "kind";
    pub const GENERATORS: &'static str = "generators";
    pub const CHAIN: &'static str = "chain";
    pub const CLIPS: &'static str = "clips";
    pub const TRACK: &'static str = "track";
}

pub static DRAW_NAMES: &[&str] = &["AD", "BD", "CD", "DD", "ED", "FD", "GD", "HD"];
pub static VALUE_NAMES: &[&str] = &["AD", "BD", "CD", "DD", "ED", "FD", "GD", "HD"];
pub static DRAW_NOTE_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_note"),
    ("BD", "bd_note"),
    ("CD", "cd_note"),
    ("DD", "dd_note"),
    ("ED", "ed_note"),
    ("FD", "fd_note"),
    ("GD", "gd_note"),
    ("HD", "hd_note"),
];
pub static DRAW_VELOCITY_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_velocity"),
    ("BD", "bd_velocity"),
    ("CD", "cd_velocity"),
    ("DD", "dd_velocity"),
    ("ED", "ed_velocity"),
    ("FD", "fd_velocity"),
    ("GD", "gd_velocity"),
    ("HD", "hd_velocity"),
];
pub static DRAW_RESET_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_reset"),
    ("BD", "bd_reset"),
    ("CD", "cd_reset"),
    ("DD", "dd_reset"),
    ("ED", "ed_reset"),
    ("FD", "fd_reset"),
    ("GD", "gd_reset"),
    ("HD", "hd_reset"),
];
pub struct StepStatement;

impl StepStatement {
    pub const STOP: &'static str = "stop";
    pub const RESTART: &'static str = "restart";
    pub const MUTE: &'static str = "mute";
}

pub static STATEMENT_PARTS: &[&str] = &["register", "operator", "value", "comparison", "against"];
pub static STATEMENT_ROWS: &[(&str, &[&str])] = &[
    (
        "stop",
        &["stop_c1", "stop_c2", "stop_c3", "stop_c4", "stop_c5"],
    ),
    (
        "restart",
        &[
            "restart_c1",
            "restart_c2",
            "restart_c3",
            "restart_c4",
            "restart_c5",
        ],
    ),
    (
        "mute",
        &["mute_c1", "mute_c2", "mute_c3", "mute_c4", "mute_c5"],
    ),
];
pub static STATEMENT_OF_ROW: &[(&str, &[&str])] = &[
    ("stop_c1", &["stop", "register"]),
    ("stop_c2", &["stop", "operator"]),
    ("stop_c3", &["stop", "value"]),
    ("stop_c4", &["stop", "comparison"]),
    ("stop_c5", &["stop", "against"]),
    ("restart_c1", &["restart", "register"]),
    ("restart_c2", &["restart", "operator"]),
    ("restart_c3", &["restart", "value"]),
    ("restart_c4", &["restart", "comparison"]),
    ("restart_c5", &["restart", "against"]),
    ("mute_c1", &["mute", "register"]),
    ("mute_c2", &["mute", "operator"]),
    ("mute_c3", &["mute", "value"]),
    ("mute_c4", &["mute", "comparison"]),
    ("mute_c5", &["mute", "against"]),
];
pub static STATEMENTS_CUTTING_A_PASS: &[&str] = &["stop", "restart"];
pub static CHORD_ROWS: &[&str] = &[
    "chord",
    "tension",
    "chord_scale",
    "inversion",
    "double",
    "omit",
    "bass",
    "bass_octave",
];
pub static PITCH_ROWS: &[&str] = &[
    "degree",
    "octave",
    "accidental",
    "chord",
    "tension",
    "chord_scale",
    "inversion",
    "double",
    "omit",
    "bass",
    "bass_octave",
];
pub static PATTERN_ROWS: &[&str] = &[
    "degree",
    "gate",
    "dot",
    "accidental",
    "octave",
    "chord",
    "inversion",
    "double",
    "omit",
    "bass",
    "bass_octave",
    "tension",
    "chord_scale",
    "velocity",
    "accent",
    "probability",
    "glide",
    "tie",
    "ratchet",
    "ratchet_offset",
    "grab",
    "keyswitch",
    "cc1",
    "cc2",
    "cc3",
    "cc4",
    "slide",
    "ad_note",
    "bd_note",
    "cd_note",
    "dd_note",
    "ed_note",
    "fd_note",
    "gd_note",
    "hd_note",
    "ad_velocity",
    "bd_velocity",
    "cd_velocity",
    "dd_velocity",
    "ed_velocity",
    "fd_velocity",
    "gd_velocity",
    "hd_velocity",
    "ad_reset",
    "bd_reset",
    "cd_reset",
    "dd_reset",
    "ed_reset",
    "fd_reset",
    "gd_reset",
    "hd_reset",
    "stop_c1",
    "stop_c2",
    "stop_c3",
    "stop_c4",
    "stop_c5",
    "restart_c1",
    "restart_c2",
    "restart_c3",
    "restart_c4",
    "restart_c5",
    "mute_c1",
    "mute_c2",
    "mute_c3",
    "mute_c4",
    "mute_c5",
];
pub static CC_ROWS: &[&str] = &["cc1", "cc2", "cc3", "cc4"];
pub const FORWARD: &str = "forward";
pub static DIRECTIONS: &[&str] = &[
    "forward",
    "reverse_a",
    "reverse_b",
    "alternate",
    "pendulum",
    "random",
    "brownian",
    "eitherway",
];
pub static DRAW_DIRECTIONS: &[&str] = &[
    "forward",
    "reverse_a",
    "reverse_b",
    "alternate",
    "pendulum",
    "random",
    "brownian",
    "eitherway",
    "serial",
    "any",
];
pub const NOTE_LETTERS: &str = "ABCDEFG";
pub static ACCIDENTALS: &[(&str, i64)] = &[("#", 1), ("b", -1)];
pub struct ChordSymbol;

impl ChordSymbol {
    pub const MAJOR: &'static str = "M";
    pub const MINOR: &'static str = "m";
    pub const OCTAVE: &'static str = "+P8";
    pub const MINOR_THIRD: &'static str = "+m3";
    pub const MAJOR_THIRD: &'static str = "+M3";
    pub const FOURTH: &'static str = "+P4";
    pub const MINOR_SIXTH: &'static str = "+m6";
    pub const MAJOR_SIXTH: &'static str = "+M6";
    pub const DIMINISHED: &'static str = "dim";
    pub const AUGMENTED: &'static str = "aug";
    pub const SUS2: &'static str = "sus2";
    pub const SUS4: &'static str = "sus4";
    pub const POWER: &'static str = "pow";
    pub const MAJOR6: &'static str = "M6";
    pub const MINOR6: &'static str = "m6";
    pub const DOMINANT7: &'static str = "dom7";
    pub const MAJOR7: &'static str = "M7";
    pub const MINOR7: &'static str = "m7";
    pub const MINOR_MAJOR7: &'static str = "mM7";
    pub const DIMINISHED7: &'static str = "dim7";
    pub const HALF_DIMINISHED7: &'static str = "m7b5";
    pub const AUGMENTED7: &'static str = "aug7";
    pub const AUGMENTED_MAJOR7: &'static str = "augM7";
    pub const DOMINANT7_SUS4: &'static str = "7sus4";
    pub const DOMINANT9: &'static str = "dom9";
    pub const MAJOR9: &'static str = "M9";
    pub const MINOR9: &'static str = "m9";
    pub const ADD9: &'static str = "add9";
    pub const MINOR_ADD9: &'static str = "madd9";
    pub const DOMINANT11: &'static str = "dom11";
    pub const MAJOR11: &'static str = "M11";
    pub const MINOR11: &'static str = "m11";
    pub const DOMINANT13: &'static str = "dom13";
    pub const MAJOR13: &'static str = "M13";
    pub const MINOR13: &'static str = "m13";
    pub const SCALE_FIFTH: &'static str = "5";
    pub const SCALE_TRIAD: &'static str = "3";
    pub const SCALE_SEVENTH: &'static str = "7";
    pub const SCALE_NINTH: &'static str = "9";
    pub const SCALE_ELEVENTH: &'static str = "11";
    pub const SCALE_THIRTEENTH: &'static str = "13";
}

pub static INTERVAL_CHORDS: &[&str] = &["+P8", "+m3", "+M3", "+P4", "+m6", "+M6"];
pub static PROGRESSION_CHORDS: &[&str] = &[
    "M", "m", "sus2", "sus4", "dim", "aug", "pow", "M6", "m6", "dom7", "M7", "m7", "mM7", "dim7",
    "m7b5", "aug7", "augM7", "7sus4", "add9", "madd9", "dom9", "M9", "m9", "dom11", "M11", "m11",
    "dom13", "M13", "m13",
];
pub static SCALE_CHORDS: &[(&str, &[i64])] = &[
    ("5", &[0, 4]),
    ("3", &[0, 2, 4]),
    ("7", &[0, 2, 4, 6]),
    ("9", &[0, 2, 4, 6, 8]),
    ("11", &[0, 2, 4, 6, 8, 10]),
    ("13", &[0, 2, 4, 6, 8, 10, 12]),
];
pub static CHORD_SYMBOLS: &[&str] = &[
    "M", "m", "sus2", "sus4", "dim", "aug", "pow", "M6", "m6", "dom7", "M7", "m7", "mM7", "dim7",
    "m7b5", "aug7", "augM7", "7sus4", "add9", "madd9", "dom9", "M9", "m9", "dom11", "M11", "m11",
    "dom13", "M13", "m13", "5", "3", "7", "9", "11", "13", "+P8", "+m3", "+M3", "+P4", "+m6",
    "+M6",
];
pub struct Doubling;

impl Doubling {
    pub const LOW_UP: &'static str = "low_up";
    pub const ALL_UP: &'static str = "all_up";
    pub const ALL_DOWN: &'static str = "all_down";
    pub const TOP_DOWN: &'static str = "top_down";
}

pub static DOUBLINGS: &[&str] = &["low_up", "all_up", "all_down", "top_down"];
pub struct Omission;

impl Omission {
    pub const NO_THIRD: &'static str = "no3";
    pub const NO_FIFTH: &'static str = "no5";
    pub const NO_ROOT: &'static str = "no1";
    pub const NO_THIRD_FIFTH: &'static str = "no35";
    pub const NO_ROOT_FIFTH: &'static str = "no15";
}

pub static OMISSIONS: &[&str] = &["no3", "no5", "no1", "no35", "no15"];
pub static OMITTED_ROLES: &[(&str, &[&str])] = &[
    ("no3", &["third"]),
    ("no5", &["fifth"]),
    ("no1", &["root"]),
    ("no35", &["third", "fifth"]),
    ("no15", &["root", "fifth"]),
];
pub struct BassNote;

impl BassNote {
    pub const FLAT_SECOND: &'static str = "b2";
    pub const SECOND: &'static str = "2";
    pub const SHARP_SECOND: &'static str = "#2";
    pub const FLAT_THIRD: &'static str = "b3";
    pub const THIRD: &'static str = "3";
    pub const SHARP_THIRD: &'static str = "#3";
    pub const FLAT_FOURTH: &'static str = "b4";
    pub const FOURTH: &'static str = "4";
    pub const SHARP_FOURTH: &'static str = "#4";
    pub const FLAT_FIFTH: &'static str = "b5";
    pub const FIFTH: &'static str = "5";
    pub const SHARP_FIFTH: &'static str = "#5";
    pub const FLAT_SIXTH: &'static str = "b6";
    pub const SIXTH: &'static str = "6";
    pub const SHARP_SIXTH: &'static str = "#6";
    pub const FLAT_SEVENTH: &'static str = "b7";
    pub const SEVENTH: &'static str = "7";
    pub const SHARP_SEVENTH: &'static str = "#7";
}

pub static BASS_NOTES: &[(&str, &[i64])] = &[
    ("b2", &[1, -1]),
    ("2", &[1, 0]),
    ("#2", &[1, 1]),
    ("b3", &[2, -1]),
    ("3", &[2, 0]),
    ("#3", &[2, 1]),
    ("b4", &[3, -1]),
    ("4", &[3, 0]),
    ("#4", &[3, 1]),
    ("b5", &[4, -1]),
    ("5", &[4, 0]),
    ("#5", &[4, 1]),
    ("b6", &[5, -1]),
    ("6", &[5, 0]),
    ("#6", &[5, 1]),
    ("b7", &[6, -1]),
    ("7", &[6, 0]),
    ("#7", &[6, 1]),
];
pub struct Tension;

impl Tension {
    pub const FLAT_NINTH: &'static str = "b9";
    pub const NINTH: &'static str = "9";
    pub const SHARP_NINTH: &'static str = "#9";
    pub const ELEVENTH: &'static str = "11";
    pub const SHARP_ELEVENTH: &'static str = "#11";
    pub const FLAT_THIRTEENTH: &'static str = "b13";
    pub const THIRTEENTH: &'static str = "13";
}

pub static TENSIONS: &[(&str, i64)] = &[
    ("b9", 13),
    ("9", 14),
    ("#9", 15),
    ("11", 17),
    ("#11", 18),
    ("b13", 20),
    ("13", 21),
];
pub const CHAIN_KIND: &str = "chain";
pub struct DriftDirection;

impl DriftDirection {
    pub const FORWARD: &'static str = "forward";
    pub const LOOP: &'static str = "loop";
    pub const PENDULUM: &'static str = "pendulum";
    pub const BROWNIAN: &'static str = "brownian";
}

pub static DRIFT_DIRECTIONS: &[&str] = &["forward", "loop", "pendulum", "brownian"];
pub struct NamedProgression;

impl NamedProgression {
    pub const POP: &'static str = "pop";
    pub const FIFTIES: &'static str = "fifties";
    pub const SAD_POP: &'static str = "sad_pop";
    pub const EPIC: &'static str = "epic";
    pub const HOPEFUL: &'static str = "hopeful";
    pub const ROCK: &'static str = "rock";
    pub const MIXOLYDIAN_ROCK: &'static str = "mixolydian_rock";
    pub const POWER_BALLAD: &'static str = "power_ballad";
    pub const GRUNGE: &'static str = "grunge";
    pub const PUNK: &'static str = "punk";
    pub const ROYAL_ROAD: &'static str = "royal_road";
    pub const HIP_HOP_LOOP: &'static str = "hip_hop_loop";
    pub const TWELVE_BAR_BLUES: &'static str = "twelve_bar_blues";
    pub const QUICK_CHANGE_BLUES: &'static str = "quick_change_blues";
    pub const EIGHT_BAR_BLUES: &'static str = "eight_bar_blues";
    pub const JAZZ_TURNAROUND: &'static str = "jazz_turnaround";
    pub const LONG_TURNAROUND: &'static str = "long_turnaround";
    pub const CIRCLE_OF_FIFTHS: &'static str = "circle_of_fifths";
    pub const RHYTHM_CHANGES: &'static str = "rhythm_changes";
    pub const FOLK: &'static str = "folk";
    pub const GOSPEL: &'static str = "gospel";
    pub const PACHELBEL: &'static str = "pachelbel";
    pub const ANDALUSIAN: &'static str = "andalusian";
    pub const MINOR: &'static str = "minor";
}

pub struct StrumDirection;

impl StrumDirection {
    pub const BY_THE_BEAT: &'static str = "by_the_beat";
    pub const DOWN: &'static str = "down";
    pub const UP: &'static str = "up";
    pub const DOWN_UP: &'static str = "down_up";
}

pub struct Tuning;

impl Tuning {
    pub const STANDARD: &'static str = "standard";
    pub const DROP_D: &'static str = "drop_d";
    pub const OPEN_G: &'static str = "open_g";
    pub const OPEN_D: &'static str = "open_d";
    pub const DADGAD: &'static str = "dadgad";
}

pub static TUNINGS: &[&str] = &["standard", "drop_d", "open_g", "open_d", "dadgad"];
pub struct SingleNotes;

impl SingleNotes {
    pub const LEAVE: &'static str = "leave";
    pub const POWER_CHORD: &'static str = "power_chord";
    pub const SCALE_CHORD: &'static str = "scale_chord";
    pub const OCTAVE: &'static str = "octave";
    pub const THIRD_ABOVE: &'static str = "third_above";
    pub const DOUBLE_STOP: &'static str = "double_stop";
}

pub static SINGLE_NOTES: &[&str] = &[
    "leave",
    "power_chord",
    "scale_chord",
    "octave",
    "third_above",
    "double_stop",
];
pub struct ChordColor;

impl ChordColor {
    pub const AS_WRITTEN: &'static str = "as_written";
    pub const ADD_9: &'static str = "add_9";
    pub const SUS_2: &'static str = "sus_2";
    pub const SUS_4: &'static str = "sus_4";
    pub const NO_THIRD: &'static str = "no_third";
}

pub static CHORD_COLORS: &[&str] = &["as_written", "add_9", "sus_2", "sus_4", "no_third"];
pub struct Approach;

impl Approach {
    pub const OFF: &'static str = "off";
    pub const FROM_BELOW: &'static str = "from_below";
    pub const FROM_ABOVE: &'static str = "from_above";
}

pub static APPROACHES: &[&str] = &["off", "from_below", "from_above"];
pub struct Stroke;

impl Stroke {
    pub const NOTHING: &'static str = "nothing";
    pub const DOWN: &'static str = "down";
    pub const UP: &'static str = "up";
    pub const MUTE: &'static str = "mute";
    pub const STAB: &'static str = "stab";
    pub const BASS: &'static str = "bass";
    pub const MUTED_BASS: &'static str = "muted_bass";
    pub const SQUEAL: &'static str = "squeal";
    pub const ALT_BASS: &'static str = "alt_bass";
    pub const STRING_1: &'static str = "string_1";
    pub const STRING_2: &'static str = "string_2";
    pub const STRING_3: &'static str = "string_3";
    pub const STRING_4: &'static str = "string_4";
}

pub static STROKES: &[&str] = &[
    "nothing",
    "down",
    "up",
    "mute",
    "stab",
    "bass",
    "muted_bass",
    "alt_bass",
    "squeal",
    "string_1",
    "string_2",
    "string_3",
    "string_4",
];
pub struct ReadyBar;

impl ReadyBar {
    pub const FOLK_STRUM: &'static str = "folk_strum";
    pub const BOOM_CHICK: &'static str = "boom_chick";
    pub const TRAVIS_PICK: &'static str = "travis_pick";
    pub const CROSSPICK: &'static str = "crosspick";
    pub const FOUR_TO_THE_BAR: &'static str = "four_to_the_bar";
    pub const BACKBEAT: &'static str = "backbeat";
    pub const BOOGIE: &'static str = "boogie";
    pub const SHUFFLE: &'static str = "shuffle";
    pub const SCRATCH: &'static str = "scratch";
    pub const ALL_DOWN: &'static str = "all_down";
    pub const ARENA: &'static str = "arena";
    pub const CHUG: &'static str = "chug";
    pub const GALLOP: &'static str = "gallop";
    pub const THRASH: &'static str = "thrash";
    pub const TREMOLO: &'static str = "tremolo";
    pub const CHIME: &'static str = "chime";
    pub const ROLL_UP: &'static str = "roll_up";
    pub const ROLL_DOWN: &'static str = "roll_down";
    pub const HELD: &'static str = "held";
    pub const SKANK: &'static str = "skank";
    pub const DISCO: &'static str = "disco";
    pub const PEDAL_RIFF: &'static str = "pedal_riff";
    pub const POWER_GROOVE: &'static str = "power_groove";
    pub const FIVE_BEAT: &'static str = "five_beat";
    pub const STRUM_AND_CLICK: &'static str = "strum_and_click";
    pub const SLOW_PICK: &'static str = "slow_pick";
    pub const FOUR_STOMPS: &'static str = "four_stomps";
}

pub struct Restart;

impl Restart {
    pub const EVERY_CLIP: &'static str = "every_clip";
    pub const ON_NEW_SCENE: &'static str = "on_new_scene";
    pub const WHOLE_SONG: &'static str = "whole_song";
}

pub static RESTARTS: &[&str] = &["every_clip", "on_new_scene", "whole_song"];
pub const GENERATOR_RESTART: &str = "restart";
pub const GENERATOR_ENABLED: &str = "enabled";
pub struct GuitarifySetting;

impl GuitarifySetting {
    pub const RESTART: &'static str = "restart";
    pub const MODE: &'static str = "mode";
    pub const DIRECTION: &'static str = "direction";
    pub const SHAPE: &'static str = "shape";
    pub const TUNING: &'static str = "tuning";
    pub const POSITION: &'static str = "position";
    pub const CAPO: &'static str = "capo";
    pub const STRINGS: &'static str = "strings";
    pub const SINGLE_NOTES: &'static str = "single_notes";
    pub const COLOR: &'static str = "color";
    pub const STROKES: &'static str = "strokes";
    pub const BAR: &'static str = "bar";
    pub const ACCENTS: &'static str = "accents";
    pub const CELL: &'static str = "cell";
    pub const LET_RING: &'static str = "let_ring";
    pub const SPREAD: &'static str = "spread";
    pub const FADE: &'static str = "fade";
    pub const LOOSE_TIMING: &'static str = "loose_timing";
    pub const UPSTROKE: &'static str = "upstroke";
    pub const APPROACH: &'static str = "approach";
}

pub struct Quality;

impl Quality {
    pub const MAJOR: &'static str = "major";
    pub const MINOR: &'static str = "minor";
    pub const DIMINISHED: &'static str = "diminished";
    pub const AUGMENTED: &'static str = "augmented";
}

pub struct Shape;

impl Shape {
    pub const DENSITY: &'static str = "density";
    pub const SWELL: &'static str = "swell";
    pub const ARTICULATE: &'static str = "articulate";
}

pub static SHAPES: &[&str] = &["density", "swell", "articulate"];
pub static PLACED_SHAPES: &[&str] = &["density", "articulate"];
pub struct ShapePart;

impl ShapePart {
    pub const START: &'static str = "start";
    pub const END: &'static str = "end";
    pub const OVER: &'static str = "over";
    pub const THEN: &'static str = "then";
}

pub static SHAPE_PARTS: &[&str] = &["start", "end", "over", "then"];
pub struct ShapeThen;

impl ShapeThen {
    pub const HOLD: &'static str = "hold";
    pub const REPEAT: &'static str = "repeat";
    pub const BOUNCE: &'static str = "bounce";
}

pub static SHAPE_THENS: &[&str] = &["hold", "repeat", "bounce"];
pub struct DriftVersion;

impl DriftVersion {
    pub const A: &'static str = "a";
    pub const B: &'static str = "b";
}

pub static DRIFT_VERSIONS: &[&str] = &["a", "b"];
pub struct DriftValue;

impl DriftValue {
    pub const VELOCITY: &'static str = "velocity";
    pub const PROBABILITY: &'static str = "probability";
    pub const DEGREE: &'static str = "degree";
    pub const DEGREE_RANDOM: &'static str = "degree_random";
    pub const SCALE: &'static str = "scale";
    pub const SCALE_PROBABILITY: &'static str = "scale_probability";
    pub const ROOT: &'static str = "root";
    pub const ROOT_PROBABILITY: &'static str = "root_probability";
}

pub struct ScaleKind;

impl ScaleKind {
    pub const MAJOR: &'static str = "major";
    pub const IONIAN: &'static str = "ionian";
    pub const DORIAN: &'static str = "dorian";
    pub const PHRYGIAN: &'static str = "phrygian";
    pub const LYDIAN: &'static str = "lydian";
    pub const MIXOLYDIAN: &'static str = "mixolydian";
    pub const MINOR: &'static str = "minor";
    pub const AEOLIAN: &'static str = "aeolian";
    pub const NATURAL_MINOR: &'static str = "natural_minor";
    pub const LOCRIAN: &'static str = "locrian";
    pub const HARMONIC_MINOR: &'static str = "harmonic_minor";
    pub const MELODIC_MINOR: &'static str = "melodic_minor";
    pub const HARMONIC_MAJOR: &'static str = "harmonic_major";
    pub const MAJOR_PENTATONIC: &'static str = "major_pentatonic";
    pub const MINOR_PENTATONIC: &'static str = "minor_pentatonic";
    pub const BLUES: &'static str = "blues";
    pub const MAJOR_BLUES: &'static str = "major_blues";
    pub const CHROMATIC: &'static str = "chromatic";
    pub const WHOLE_TONE: &'static str = "whole_tone";
    pub const WHOLE_HALF_DIMINISHED: &'static str = "whole_half_diminished";
    pub const HALF_WHOLE_DIMINISHED: &'static str = "half_whole_diminished";
    pub const AUGMENTED: &'static str = "augmented";
    pub const DORIAN_FLAT2: &'static str = "dorian_flat2";
    pub const LYDIAN_AUGMENTED: &'static str = "lydian_augmented";
    pub const LYDIAN_DOMINANT: &'static str = "lydian_dominant";
    pub const MIXOLYDIAN_FLAT6: &'static str = "mixolydian_flat6";
    pub const LOCRIAN_NATURAL2: &'static str = "locrian_natural2";
    pub const ALTERED: &'static str = "altered";
    pub const BEBOP_DOMINANT: &'static str = "bebop_dominant";
    pub const BEBOP_MAJOR: &'static str = "bebop_major";
    pub const PROMETHEUS: &'static str = "prometheus";
    pub const PHRYGIAN_DOMINANT: &'static str = "phrygian_dominant";
    pub const DOUBLE_HARMONIC: &'static str = "double_harmonic";
    pub const HUNGARIAN_MINOR: &'static str = "hungarian_minor";
    pub const HUNGARIAN_MAJOR: &'static str = "hungarian_major";
    pub const UKRAINIAN_DORIAN: &'static str = "ukrainian_dorian";
    pub const PERSIAN: &'static str = "persian";
    pub const NEAPOLITAN_MINOR: &'static str = "neapolitan_minor";
    pub const NEAPOLITAN_MAJOR: &'static str = "neapolitan_major";
    pub const ENIGMATIC: &'static str = "enigmatic";
    pub const EGYPTIAN: &'static str = "egyptian";
    pub const HIRAJOSHI: &'static str = "hirajoshi";
    pub const IN_SEN: &'static str = "in_sen";
    pub const IWATO: &'static str = "iwato";
    pub const KUMOI: &'static str = "kumoi";
    pub const YO: &'static str = "yo";
    pub const RYUKYU: &'static str = "ryukyu";
    pub const TODI: &'static str = "todi";
    pub const MARWA: &'static str = "marwa";
    pub const PURVI: &'static str = "purvi";
}

pub const SHAPE_SETTING: &str = "{shape}_{part}";
