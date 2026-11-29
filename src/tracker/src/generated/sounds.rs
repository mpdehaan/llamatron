// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

/// A piece of a set's data as a preset or a default holds it.
#[derive(Clone, Copy, Debug)]
pub enum Preset {
    Null,
    Flag(bool),
    Whole(i64),
    Text(&'static str),
    List(&'static [Preset]),
    Map(&'static [(&'static str, Preset)]),
}

/// How the instrument page shows one of a part's settings.
#[derive(Clone, Copy, Debug)]
pub enum SettingKind {
    Choice {
        choices: &'static [&'static str],
        names: &'static [&'static str],
    },
    Toggle,
    Number {
        lowest: i64,
        highest: i64,
        unit: &'static str,
        zero: Option<&'static str>,
    },
    SidTime {
        highest: i64,
        times: i64,
    },
    Gauge {
        lowest: i64,
        highest: i64,
        what: &'static str,
    },
}

/// Each engine's preset sound, by the engine's name.
pub static ENGINE_PRESETS: &[(&str, Preset)] = &[
    (
        spec::ASHEVILLE,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (spec::GLIDE, Preset::Whole(0)),
            (spec::FILTER_SHARING, Preset::Text(spec::PER_NOTE)),
            (
                spec::OSCILLATORS,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::ASHEVILLE))]),
            ),
            (
                spec::ENV1,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(2)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(600)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(80)),
                    (spec::RELEASE, Preset::Whole(200)),
                ]),
            ),
            (
                spec::ENV2,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(2)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(400)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(30)),
                    (spec::RELEASE, Preset::Whole(300)),
                ]),
            ),
            (
                spec::ENV3,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))]),
            ),
            (
                spec::FILTER,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::LADDER)),
                    (spec::CUTOFF, Preset::Whole(900)),
                    (spec::RESONANCE, Preset::Whole(30)),
                    (spec::SLOPE, Preset::Whole(24)),
                    (spec::ENV_AMOUNT, Preset::Whole(55)),
                    (spec::KEY_TRACK, Preset::Whole(33)),
                    (spec::DRIVE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::AMP,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::TRANSISTOR))]),
            ),
            (spec::EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::BASIC,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(4)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (spec::FILTER_SHARING, Preset::Text(spec::PER_NOTE)),
            (
                spec::OSCILLATORS,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::BASIC))]),
            ),
            (
                spec::ENV1,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::ADSR))]),
            ),
            (
                spec::ENV2,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(250)),
                    (spec::SUSTAIN, Preset::Whole(20)),
                ]),
            ),
            (
                spec::ENV3,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::FILTER,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::LADDER))]),
            ),
            (
                spec::AMP,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))]),
            ),
            (spec::EFFECTS, Preset::List(&[])),
            (
                spec::MATRIX,
                Preset::List(&[Preset::Map(&[
                    (spec::SOURCE, Preset::Text(spec::VELOCITY)),
                    (spec::VIA, Preset::Text(spec::NONE)),
                    (spec::DESTINATION, Preset::Text(spec::CUTOFF)),
                    (spec::AMOUNT, Preset::Whole(15)),
                ])]),
            ),
        ]),
    ),
    (
        spec::SID,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (
                spec::FILTER_SHARING,
                Preset::Text(file_format::FilterSharing::SHARED),
            ),
            (
                spec::OSCILLATORS,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::SID))]),
            ),
            (
                spec::ENV1,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::SID_ADSR))]),
            ),
            (
                spec::ENV2,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::ENV3,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::FILTER,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))]),
            ),
            (
                spec::AMP,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))]),
            ),
            (spec::EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::POCKET,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (
                spec::FILTER_SHARING,
                Preset::Text(file_format::FilterSharing::SHARED),
            ),
            (
                spec::OSCILLATORS,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::POCKET))]),
            ),
            (
                spec::ENV1,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::CHIP_STEPS))]),
            ),
            (
                spec::ENV2,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::ENV3,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::FILTER,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))]),
            ),
            (
                spec::AMP,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))]),
            ),
            (spec::EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::OH3,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(true)),
            (spec::GLIDE, Preset::Whole(60)),
            (spec::FILTER_SHARING, Preset::Text(spec::PER_NOTE)),
            (
                spec::OSCILLATORS,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ACID)),
                    (spec::ACID_WAVE, Preset::Text(spec::SAW)),
                ]),
            ),
            (
                spec::ENV1,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::ACID_GATE))]),
            ),
            (
                spec::ENV2,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(400)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(400)),
                ]),
            ),
            (
                spec::ENV3,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::FILTER,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::DIODE)),
                    (spec::CUTOFF, Preset::Whole(400)),
                    (spec::RESONANCE, Preset::Whole(70)),
                    (spec::ENV_AMOUNT, Preset::Whole(45)),
                    (spec::KEY_TRACK, Preset::Whole(0)),
                    (spec::DRIVE, Preset::Whole(0)),
                ]),
            ),
            (
                spec::EFFECTS,
                Preset::List(&[Preset::Map(&[
                    (spec::EFFECT, Preset::Text(spec::DRIVE)),
                    (spec::CURVE, Preset::Text(spec::SOFT)),
                    (spec::AMOUNT, Preset::Whole(8)),
                ])]),
            ),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::DRUM,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (
                spec::FILTER_SHARING,
                Preset::Text(file_format::FilterSharing::SHARED),
            ),
            (
                spec::OSCILLATORS,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::DRUM))]),
            ),
            (
                spec::ENV1,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::ENV2,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::ENV3,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::ADSR)),
                    (spec::ATTACK, Preset::Whole(0)),
                    (spec::HOLD, Preset::Whole(0)),
                    (spec::DECAY, Preset::Whole(10)),
                    (spec::SNAP, Preset::Whole(0)),
                    (spec::SUSTAIN, Preset::Whole(0)),
                    (spec::RELEASE, Preset::Whole(10)),
                ]),
            ),
            (
                spec::FILTER,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))]),
            ),
            (
                spec::AMP,
                Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))]),
            ),
            (spec::EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
];
/// What each type of part holds where its settings leave it out, by the type's name.
pub static TYPE_DEFAULTS: &[(&str, Preset)] = &[
    (
        spec::CLEAN,
        Preset::Map(&[
            (spec::RESPONSE, Preset::Whole(0)),
            (spec::AMP_CHARACTER, Preset::Whole(0)),
        ]),
    ),
    (
        spec::TRANSISTOR,
        Preset::Map(&[
            (spec::RESPONSE, Preset::Whole(30)),
            (spec::DRIVE, Preset::Whole(25)),
            (spec::BLEED, Preset::Whole(5)),
        ]),
    ),
    (
        spec::OTA_VCA,
        Preset::Map(&[
            (spec::RESPONSE, Preset::Whole(60)),
            (spec::DRIVE, Preset::Whole(10)),
        ]),
    ),
    (
        spec::ASHEVILLE,
        Preset::Map(&[
            (spec::MODEL, Preset::Text(spec::CLASSIC)),
            (spec::CHARACTER, Preset::Text(spec::WARM)),
            (spec::OSC1_SPEED, Preset::Text(words::AUDIO)),
            (spec::OSC1_RATE, Preset::Whole(74)),
            (spec::OSC1_RANGE, Preset::Text("16")),
            (spec::OSC1_WAVE, Preset::Text(spec::SAW)),
            (spec::OSC1_SHAPE, Preset::Whole(33)),
            (spec::OSC1_TUNE, Preset::Whole(0)),
            (spec::OSC1_FINE, Preset::Whole(0)),
            (spec::OSC1_MIX, Preset::Whole(8)),
            (spec::OSC1_SUB, Preset::Text(spec::OFF)),
            (spec::OSC1_ON, Preset::Flag(true)),
            (spec::OSC2_SPEED, Preset::Text(words::AUDIO)),
            (spec::OSC2_RATE, Preset::Whole(74)),
            (spec::OSC2_RANGE, Preset::Text("16")),
            (spec::OSC2_WAVE, Preset::Text(spec::SAW)),
            (spec::OSC2_SHAPE, Preset::Whole(33)),
            (spec::OSC2_TUNE, Preset::Whole(8)),
            (spec::OSC2_FINE, Preset::Whole(0)),
            (spec::OSC2_MIX, Preset::Whole(6)),
            (spec::OSC2_SUB, Preset::Text(spec::OFF)),
            (spec::OSC2_ON, Preset::Flag(true)),
            (spec::OSC3_SPEED, Preset::Text(words::AUDIO)),
            (spec::OSC3_RATE, Preset::Whole(74)),
            (spec::OSC3_RANGE, Preset::Text("32")),
            (spec::OSC3_WAVE, Preset::Text(spec::SQUARE)),
            (spec::OSC3_SHAPE, Preset::Whole(33)),
            (spec::OSC3_TUNE, Preset::Whole(-5)),
            (spec::OSC3_FINE, Preset::Whole(0)),
            (spec::OSC3_MIX, Preset::Whole(5)),
            (spec::OSC3_SUB, Preset::Text(spec::OFF)),
            (spec::OSC3_ON, Preset::Flag(true)),
            (spec::NOISE_LEVEL, Preset::Whole(0)),
            (spec::RING, Preset::Whole(0)),
            (spec::TUNE_SNAP, Preset::Flag(false)),
            (spec::DRIFT, Preset::Whole(3)),
            (spec::FEEDBACK_ON, Preset::Flag(false)),
            (spec::FEEDBACK, Preset::Whole(0)),
        ]),
    ),
    (
        spec::BASIC,
        Preset::Map(&[(
            spec::OSCILLATORS,
            Preset::List(&[Preset::Map(&[(spec::WAVEFORM, Preset::Text(spec::SAW))])]),
        )]),
    ),
    (
        spec::SID,
        Preset::Map(&[
            (spec::WAVE, Preset::Text(spec::PULSE)),
            (spec::PULSE_WIDTH, Preset::Whole(50)),
            (spec::RING_ON, Preset::Flag(false)),
            (spec::SYNC_ON, Preset::Flag(false)),
            (spec::INTERVAL, Preset::Whole(7)),
            (spec::ARPEGGIO, Preset::List(&[])),
            (spec::DETUNE, Preset::Whole(0)),
            (spec::FINE, Preset::Whole(0)),
        ]),
    ),
    (
        spec::POCKET,
        Preset::Map(&[
            (spec::CHIP_VOICE, Preset::Text(spec::PULSE)),
            (spec::DUTY, Preset::Text(file_format::Duty::QUARTER)),
            (spec::WAVE_SHAPE, Preset::Text(spec::TRIANGLE)),
            (spec::NOISE, Preset::Text(spec::LONG)),
            (spec::SWEEP_PACE, Preset::Whole(0)),
            (
                spec::SWEEP_DIRECTION,
                Preset::Text(file_format::ChipDirection::DOWN),
            ),
            (spec::SWEEP_STEP, Preset::Whole(3)),
            (spec::DETUNE, Preset::Whole(0)),
            (spec::FINE, Preset::Whole(0)),
        ]),
    ),
    (
        spec::ACID,
        Preset::Map(&[
            (spec::ACID_WAVE, Preset::Text(spec::SAW)),
            (spec::TUNING, Preset::Whole(0)),
            (spec::DETUNE, Preset::Whole(0)),
            (spec::FINE, Preset::Whole(0)),
        ]),
    ),
    (
        spec::DRUM,
        Preset::Map(&[
            (spec::MACHINE, Preset::Text(spec::KICK)),
            (
                spec::KNOBS,
                Preset::List(&[
                    Preset::Whole(64),
                    Preset::Whole(64),
                    Preset::Whole(64),
                    Preset::Whole(64),
                    Preset::Whole(64),
                ]),
            ),
            (spec::CHOKE, Preset::Whole(0)),
            (spec::OVERLAP, Preset::Flag(false)),
        ]),
    ),
    (
        spec::ADSR,
        Preset::Map(&[
            (spec::ATTACK, Preset::Whole(5)),
            (spec::ATTACK_CURVE, Preset::Whole(50)),
            (spec::RELEASE, Preset::Whole(200)),
            (spec::HOLD, Preset::Whole(0)),
            (spec::DECAY, Preset::Whole(300)),
            (spec::SNAP, Preset::Whole(0)),
            (spec::SUSTAIN, Preset::Whole(60)),
        ]),
    ),
    (
        spec::AR,
        Preset::Map(&[
            (spec::ATTACK, Preset::Whole(5)),
            (spec::ATTACK_CURVE, Preset::Whole(50)),
            (spec::RELEASE, Preset::Whole(200)),
        ]),
    ),
    (
        spec::ASR,
        Preset::Map(&[
            (spec::ATTACK, Preset::Whole(5)),
            (spec::ATTACK_CURVE, Preset::Whole(50)),
            (spec::RELEASE, Preset::Whole(200)),
        ]),
    ),
    (
        spec::SID_ADSR,
        Preset::Map(&[
            (spec::ATTACK, Preset::Whole(0)),
            (spec::DECAY, Preset::Whole(9)),
            (spec::SUSTAIN, Preset::Whole(10)),
            (spec::RELEASE, Preset::Whole(9)),
        ]),
    ),
    (
        spec::VACTROL,
        Preset::Map(&[
            (spec::TRIGGER, Preset::Text(spec::TRIGGER)),
            (spec::TRIGGER_TIME, Preset::Whole(20)),
            (spec::RESPONSE, Preset::Whole(67)),
            (spec::MEMORY, Preset::Whole(30)),
            (spec::AGE, Preset::Whole(0)),
            (spec::STABILITY, Preset::Whole(100)),
        ]),
    ),
    (
        spec::ACID_GATE,
        Preset::Map(&[
            (words::CIRCUIT, Preset::Text(spec::STOCK)),
            (spec::ACCENT, Preset::Whole(60)),
            (spec::ACCENT_THRESHOLD, Preset::Whole(110)),
            (spec::ACCENT_SWEEP, Preset::Whole(50)),
            (spec::ACCENT_DECAY, Preset::Whole(200)),
            (spec::AMP_DECAY, Preset::Whole(1500)),
            (spec::SOFT_ATTACK, Preset::Whole(30)),
        ]),
    ),
    (
        spec::CHIP_STEPS,
        Preset::Map(&[
            (spec::START_LEVEL, Preset::Whole(15)),
            (spec::LEVEL_PACE, Preset::Whole(0)),
            (
                spec::LEVEL_DIRECTION,
                Preset::Text(file_format::ChipDirection::DOWN),
            ),
        ]),
    ),
    (spec::NONE, Preset::Map(&[])),
    (
        spec::LADDER,
        Preset::Map(&[
            (spec::CUTOFF, Preset::Whole(1200)),
            (spec::RESONANCE, Preset::Whole(25)),
            (spec::ENV_AMOUNT, Preset::Whole(50)),
            (spec::KEY_TRACK, Preset::Whole(50)),
            (spec::DRIVE, Preset::Whole(0)),
            (spec::SLOPE, Preset::Whole(24)),
            (spec::BASS_COMPENSATION, Preset::Whole(80)),
        ]),
    ),
    (
        spec::MULTIMODE,
        Preset::Map(&[
            (spec::CUTOFF, Preset::Whole(1200)),
            (spec::RESONANCE, Preset::Whole(25)),
            (spec::ENV_AMOUNT, Preset::Whole(50)),
            (spec::KEY_TRACK, Preset::Whole(50)),
            (spec::DRIVE, Preset::Whole(0)),
            (spec::MODE, Preset::Text(spec::LOW)),
        ]),
    ),
    (
        spec::SALLEN_KEY,
        Preset::Map(&[
            (spec::CUTOFF, Preset::Whole(1200)),
            (spec::RESONANCE, Preset::Whole(25)),
            (spec::ENV_AMOUNT, Preset::Whole(50)),
            (spec::KEY_TRACK, Preset::Whole(50)),
            (spec::DRIVE, Preset::Whole(0)),
            (spec::MODE, Preset::Text(spec::LOW)),
        ]),
    ),
    (
        spec::DIODE,
        Preset::Map(&[
            (words::CIRCUIT, Preset::Text(spec::STOCK)),
            (spec::CUTOFF, Preset::Whole(1200)),
            (spec::RESONANCE, Preset::Whole(25)),
            (spec::ENV_AMOUNT, Preset::Whole(50)),
            (spec::FILTER_FM, Preset::Whole(0)),
            (spec::KEY_TRACK, Preset::Whole(50)),
            (spec::DRIVE, Preset::Whole(0)),
        ]),
    ),
    (
        spec::OTA,
        Preset::Map(&[
            (spec::CUTOFF, Preset::Whole(1200)),
            (spec::RESONANCE, Preset::Whole(25)),
            (spec::ENV_AMOUNT, Preset::Whole(50)),
            (spec::KEY_TRACK, Preset::Whole(50)),
            (spec::DRIVE, Preset::Whole(0)),
        ]),
    ),
    (
        spec::LOW_PASS_GATE,
        Preset::Map(&[
            (spec::TRIGGER, Preset::Text(spec::TRIGGER)),
            (spec::TRIGGER_TIME, Preset::Whole(20)),
            (spec::GATE_MODE, Preset::Text(spec::BOTH)),
            (spec::SIGNAL, Preset::Text(spec::OSCILLATOR)),
            (spec::PING_TIME, Preset::Whole(10)),
            (spec::RESONANCE, Preset::Whole(0)),
            (spec::OPEN, Preset::Whole(7000)),
            (spec::KEY_TRACK, Preset::Whole(0)),
            (spec::RESPONSE, Preset::Whole(67)),
            (spec::MEMORY, Preset::Whole(30)),
            (spec::AGE, Preset::Whole(0)),
            (spec::STABILITY, Preset::Whole(100)),
        ]),
    ),
    (
        words::LOW_PASS_GATE_AMP,
        Preset::Map(&[
            (spec::TRIGGER, Preset::Text(spec::TRIGGER)),
            (spec::TRIGGER_TIME, Preset::Whole(20)),
            (spec::GATE_MODE, Preset::Text(spec::BOTH)),
            (spec::SIGNAL, Preset::Text(spec::OSCILLATOR)),
            (spec::PING_TIME, Preset::Whole(10)),
            (spec::RESONANCE, Preset::Whole(0)),
            (spec::OPEN, Preset::Whole(7000)),
            (spec::KEY_TRACK, Preset::Whole(0)),
            (spec::RESPONSE, Preset::Whole(67)),
            (spec::MEMORY, Preset::Whole(30)),
            (spec::AGE, Preset::Whole(0)),
            (spec::STABILITY, Preset::Whole(100)),
        ]),
    ),
];
pub static OSCILLATOR_DEFAULTS: Preset = Preset::Map(&[
    (spec::WAVEFORM, Preset::Text(spec::OFF)),
    (spec::DETUNE, Preset::Whole(0)),
    (spec::FINE, Preset::Whole(0)),
    (spec::LEVEL, Preset::Whole(100)),
]);
pub static LFO_DEFAULTS: Preset = Preset::Map(&[
    (spec::TYPE, Preset::Text(spec::LFO)),
    (spec::ON, Preset::Flag(true)),
    (spec::SLOW, Preset::Whole(0)),
    (spec::SLOWER, Preset::Whole(0)),
    (spec::SLOW_SPEED, Preset::Whole(30)),
    (spec::SLOWER_SPEED, Preset::Whole(50)),
    (spec::SLOWEST_SPEED, Preset::Whole(30)),
    (spec::SYNC, Preset::Flag(false)),
    (spec::FADE_IN, Preset::Whole(0)),
    (spec::DIVISION, Preset::Text("1/4")),
    (spec::SHAPE, Preset::Text(spec::SINE)),
    (spec::SPEED, Preset::Text(spec::MEDIUM)),
    (spec::RATE_PERCENT, Preset::Whole(74)),
    (spec::KEY, Preset::Flag(false)),
    (spec::RATIO, Preset::Text("1:1")),
    (spec::RESTART, Preset::Text(spec::ON_PLAY)),
]);
pub static EFFECT_DEFAULTS: Preset = Preset::Map(&[
    (spec::EFFECT, Preset::Text(spec::NONE)),
    (spec::BITS, Preset::Whole(8)),
    (spec::DITHER, Preset::Flag(false)),
    (spec::RATE, Preset::Whole(0)),
    (spec::CURVE, Preset::Text(spec::WARM)),
    (spec::AMOUNT, Preset::Whole(33)),
    (spec::BASS, Preset::Whole(0)),
    (spec::TREBLE, Preset::Whole(0)),
    (spec::SYNC, Preset::Flag(true)),
    (spec::TAP1_DIVISION, Preset::Text("1/8")),
    (spec::TAP2_DIVISION, Preset::Text("1/4")),
    (spec::TAP3_DIVISION, Preset::Text("1/4d")),
    (spec::TAP4_DIVISION, Preset::Text("1/2")),
    (spec::TAP1_MS, Preset::Whole(250)),
    (spec::TAP2_MS, Preset::Whole(500)),
    (spec::TAP3_MS, Preset::Whole(750)),
    (spec::TAP4_MS, Preset::Whole(1000)),
    (spec::TAP1_LEVEL, Preset::Whole(70)),
    (spec::TAP2_LEVEL, Preset::Whole(50)),
    (spec::TAP3_LEVEL, Preset::Whole(35)),
    (spec::TAP4_LEVEL, Preset::Whole(25)),
    (spec::TAP1_ON, Preset::Flag(true)),
    (spec::TAP2_ON, Preset::Flag(true)),
    (spec::TAP3_ON, Preset::Flag(true)),
    (spec::TAP4_ON, Preset::Flag(true)),
    (spec::TIME_CHANGE, Preset::Text(spec::FADE)),
    (spec::FEEDBACK_FROM, Preset::Text("4")),
    (spec::LOW_CUT, Preset::Whole(80)),
    (spec::MODE, Preset::Text(spec::DIGITAL)),
    (spec::DARKNESS, Preset::Whole(35)),
    (spec::NOISE, Preset::Whole(15)),
    (spec::DRIVE, Preset::Whole(30)),
    (spec::WOW, Preset::Whole(10)),
    (spec::FLUTTER, Preset::Whole(5)),
    (spec::FEEDBACK, Preset::Whole(25)),
    (spec::TONE, Preset::Whole(6000)),
    (spec::MIX, Preset::Whole(100)),
]);
/// The settings an effect starts on that differ from every effect's: MultiTap's echoes mixed in under the sound.
pub static EFFECT_OWN_DEFAULTS: &[(&str, &str, Preset)] =
    &[(spec::MULTITAP, spec::MIX, Preset::Whole(35))];
pub static SLOT_DEFAULTS: Preset = Preset::Map(&[
    (spec::SOURCE, Preset::Text(spec::NONE)),
    (spec::VIA, Preset::Text(spec::NONE)),
    (spec::DESTINATION, Preset::Text(spec::NONE)),
    (spec::POLARITY, Preset::Text(spec::BIPOLAR)),
    (spec::AMOUNT, Preset::Whole(0)),
]);
pub static SOUND_DEFAULTS: Preset = Preset::Map(&[
    (spec::ENGINE, Preset::Text(spec::BASIC)),
    (spec::VOLUME, Preset::Whole(90)),
    (spec::LFOS, Preset::List(&[])),
]);
/// The engines an instrument of each role may play, the first the role's own.
pub static ENGINES_OF_ROLE: &[(&str, &[&str])] = &[
    (
        file_format::InstrumentRole::NORMAL,
        &[
            spec::BASIC,
            spec::ASHEVILLE,
            spec::SID,
            spec::POCKET,
            spec::OH3,
        ],
    ),
    (spec::PERCUSSION, &[spec::DRUM]),
];
/// The settings each type of part shows, in order.
pub static TYPE_SETTINGS: &[(&str, &[&str])] = &[
    (spec::BASIC, &[]),
    (
        spec::SID,
        &[
            spec::WAVE,
            spec::PULSE_WIDTH,
            spec::RING_ON,
            spec::SYNC_ON,
            spec::INTERVAL,
            spec::ARPEGGIO,
            spec::DETUNE,
            spec::FINE,
        ],
    ),
    (
        spec::POCKET,
        &[
            spec::CHIP_VOICE,
            spec::DUTY,
            spec::WAVE_SHAPE,
            spec::NOISE,
            spec::SWEEP_PACE,
            spec::SWEEP_DIRECTION,
            spec::SWEEP_STEP,
            spec::DETUNE,
            spec::FINE,
        ],
    ),
    (
        spec::ACID,
        &[spec::ACID_WAVE, spec::TUNING, spec::DETUNE, spec::FINE],
    ),
    (
        spec::ASHEVILLE,
        &[
            spec::MODEL,
            spec::CHARACTER,
            spec::OSC1_SPEED,
            spec::OSC1_RATE,
            spec::OSC1_RANGE,
            spec::OSC1_WAVE,
            spec::OSC1_SHAPE,
            spec::OSC1_TUNE,
            spec::OSC1_FINE,
            spec::OSC1_MIX,
            spec::OSC1_SUB,
            spec::OSC1_ON,
            spec::OSC2_SPEED,
            spec::OSC2_RATE,
            spec::OSC2_RANGE,
            spec::OSC2_WAVE,
            spec::OSC2_SHAPE,
            spec::OSC2_TUNE,
            spec::OSC2_FINE,
            spec::OSC2_MIX,
            spec::OSC2_SUB,
            spec::OSC2_ON,
            spec::OSC3_SPEED,
            spec::OSC3_RATE,
            spec::OSC3_RANGE,
            spec::OSC3_WAVE,
            spec::OSC3_SHAPE,
            spec::OSC3_TUNE,
            spec::OSC3_FINE,
            spec::OSC3_MIX,
            spec::OSC3_SUB,
            spec::OSC3_ON,
            spec::NOISE_LEVEL,
            spec::RING,
            spec::TUNE_SNAP,
            spec::DRIFT,
            spec::FEEDBACK_ON,
            spec::FEEDBACK,
        ],
    ),
    (spec::DRUM, &[spec::MACHINE, spec::CHOKE, spec::OVERLAP]),
    (
        spec::ADSR,
        &[
            spec::ATTACK,
            spec::ATTACK_CURVE,
            spec::HOLD,
            spec::DECAY,
            spec::SNAP,
            spec::SUSTAIN,
            spec::RELEASE,
        ],
    ),
    (spec::AR, &[spec::ATTACK, spec::ATTACK_CURVE, spec::RELEASE]),
    (
        spec::ASR,
        &[spec::ATTACK, spec::ATTACK_CURVE, spec::RELEASE],
    ),
    (
        spec::SID_ADSR,
        &[spec::ATTACK, spec::DECAY, spec::SUSTAIN, spec::RELEASE],
    ),
    (
        spec::VACTROL,
        &[
            spec::TRIGGER,
            spec::TRIGGER_TIME,
            spec::RESPONSE,
            spec::MEMORY,
            spec::AGE,
            spec::STABILITY,
        ],
    ),
    (
        spec::ACID_GATE,
        &[
            words::CIRCUIT,
            spec::ACCENT,
            spec::ACCENT_THRESHOLD,
            spec::ACCENT_SWEEP,
            spec::ACCENT_DECAY,
            spec::AMP_DECAY,
            spec::SOFT_ATTACK,
        ],
    ),
    (
        spec::CHIP_STEPS,
        &[spec::START_LEVEL, spec::LEVEL_PACE, spec::LEVEL_DIRECTION],
    ),
    (spec::NONE, &[]),
    (
        spec::LADDER,
        &[
            spec::CUTOFF,
            spec::RESONANCE,
            spec::SLOPE,
            spec::ENV_AMOUNT,
            spec::KEY_TRACK,
            spec::DRIVE,
            spec::BASS_COMPENSATION,
        ],
    ),
    (
        spec::MULTIMODE,
        &[
            spec::CUTOFF,
            spec::RESONANCE,
            spec::MODE,
            spec::ENV_AMOUNT,
            spec::KEY_TRACK,
            spec::DRIVE,
        ],
    ),
    (
        spec::SALLEN_KEY,
        &[
            spec::CUTOFF,
            spec::RESONANCE,
            spec::MODE,
            spec::ENV_AMOUNT,
            spec::KEY_TRACK,
            spec::DRIVE,
        ],
    ),
    (
        spec::DIODE,
        &[
            words::CIRCUIT,
            spec::CUTOFF,
            spec::RESONANCE,
            spec::ENV_AMOUNT,
            spec::FILTER_FM,
            spec::KEY_TRACK,
            spec::DRIVE,
        ],
    ),
    (
        spec::OTA,
        &[
            spec::CUTOFF,
            spec::RESONANCE,
            spec::ENV_AMOUNT,
            spec::KEY_TRACK,
            spec::DRIVE,
        ],
    ),
    (
        spec::LOW_PASS_GATE,
        &[
            spec::TRIGGER,
            spec::TRIGGER_TIME,
            spec::GATE_MODE,
            spec::SIGNAL,
            spec::PING_TIME,
            spec::RESONANCE,
            spec::OPEN,
            spec::KEY_TRACK,
            spec::RESPONSE,
            spec::MEMORY,
            spec::AGE,
            spec::STABILITY,
        ],
    ),
    (
        words::LOW_PASS_GATE_AMP,
        &[
            spec::TRIGGER,
            spec::TRIGGER_TIME,
            spec::GATE_MODE,
            spec::SIGNAL,
            spec::PING_TIME,
            spec::RESONANCE,
            spec::OPEN,
            spec::KEY_TRACK,
            spec::RESPONSE,
            spec::MEMORY,
            spec::AGE,
            spec::STABILITY,
        ],
    ),
];
/// The settings a part shows only with its Circuit set to Modded, the classic modifications of the acid bass: on Stock
/// the circuit's own values play.
pub static MODDED_SETTINGS: &[(&str, &str)] = &[
    (spec::ACID_GATE, spec::ACCENT_SWEEP),
    (spec::ACID_GATE, spec::ACCENT_DECAY),
    (spec::ACID_GATE, spec::AMP_DECAY),
    (spec::ACID_GATE, spec::SOFT_ATTACK),
    (spec::DIODE, spec::FILTER_FM),
];

/// How each setting is shown, and where a type of part shows one its own way, how it shows it there.
pub static SETTING_KINDS: &[(&str, SettingKind)] = &[
    (
        spec::RESPONSE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::BLEED,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::AMP_CHARACTER,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::OSC1_SPEED,
        SettingKind::Choice {
            choices: &[words::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
            names: &["Audio", "Low", "Medium", "High"],
        },
    ),
    (
        spec::OSC1_RATE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::OSC2_SPEED,
        SettingKind::Choice {
            choices: &[words::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
            names: &["Audio", "Low", "Medium", "High"],
        },
    ),
    (
        spec::OSC2_RATE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::OSC3_SPEED,
        SettingKind::Choice {
            choices: &[words::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
            names: &["Audio", "Low", "Medium", "High"],
        },
    ),
    (
        spec::OSC3_RATE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::MODEL,
        SettingKind::Choice {
            choices: &[spec::CLASSIC, spec::CONTINUOUS],
            names: &["Classic", "Continuous"],
        },
    ),
    (
        spec::CHARACTER,
        SettingKind::Choice {
            choices: &[spec::WARM, spec::COLD_START, spec::WORN],
            names: &["Warm", "Cold Start", "Worn"],
        },
    ),
    (
        spec::OSC1_RANGE,
        SettingKind::Choice {
            choices: &["32", "16", "8", "4", "2"],
            names: &["32'", "16'", "8'", "4'", "2'"],
        },
    ),
    (
        spec::OSC1_WAVE,
        SettingKind::Choice {
            choices: &[
                spec::TRIANGLE,
                spec::SHARK,
                spec::SAW,
                spec::SQUARE,
                spec::WIDE,
                spec::NARROW,
            ],
            names: &[
                "Triangle",
                "Shark tooth",
                "Saw",
                "Square",
                "Wide pulse",
                "Narrow pulse",
            ],
        },
    ),
    (
        spec::OSC1_SHAPE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::OSC1_FINE,
        SettingKind::Gauge {
            lowest: -100,
            highest: 100,
            what: spec::TENTH_CENTS,
        },
    ),
    (
        spec::OSC2_FINE,
        SettingKind::Gauge {
            lowest: -100,
            highest: 100,
            what: spec::TENTH_CENTS,
        },
    ),
    (
        spec::OSC3_FINE,
        SettingKind::Gauge {
            lowest: -100,
            highest: 100,
            what: spec::TENTH_CENTS,
        },
    ),
    (
        spec::OSC1_TUNE,
        SettingKind::Number {
            lowest: -2400,
            highest: 2400,
            unit: "{number:+d} ct",
            zero: None,
        },
    ),
    (
        spec::OSC1_MIX,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (
        spec::OSC1_SUB,
        SettingKind::Choice {
            choices: &[spec::OFF, "1", "2"],
            names: &["Off", "-1 octave", "-2 octaves"],
        },
    ),
    (spec::OSC1_ON, SettingKind::Toggle),
    (
        spec::OSC2_RANGE,
        SettingKind::Choice {
            choices: &["32", "16", "8", "4", "2"],
            names: &["32'", "16'", "8'", "4'", "2'"],
        },
    ),
    (
        spec::OSC2_WAVE,
        SettingKind::Choice {
            choices: &[
                spec::TRIANGLE,
                spec::SHARK,
                spec::SAW,
                spec::SQUARE,
                spec::WIDE,
                spec::NARROW,
            ],
            names: &[
                "Triangle",
                "Shark tooth",
                "Saw",
                "Square",
                "Wide pulse",
                "Narrow pulse",
            ],
        },
    ),
    (
        spec::OSC2_SHAPE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::OSC2_TUNE,
        SettingKind::Number {
            lowest: -2400,
            highest: 2400,
            unit: "{number:+d} ct",
            zero: None,
        },
    ),
    (
        spec::OSC2_MIX,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (
        spec::OSC2_SUB,
        SettingKind::Choice {
            choices: &[spec::OFF, "1", "2"],
            names: &["Off", "-1 octave", "-2 octaves"],
        },
    ),
    (spec::OSC2_ON, SettingKind::Toggle),
    (
        spec::OSC3_RANGE,
        SettingKind::Choice {
            choices: &[spec::LO, "32", "16", "8", "4", "2"],
            names: &["LO", "32'", "16'", "8'", "4'", "2'"],
        },
    ),
    (
        spec::OSC3_WAVE,
        SettingKind::Choice {
            choices: &[
                spec::TRIANGLE,
                spec::REVERSE_SAW,
                spec::SAW,
                spec::SQUARE,
                spec::WIDE,
                spec::NARROW,
            ],
            names: &[
                "Triangle",
                "Reverse saw",
                "Saw",
                "Square",
                "Wide pulse",
                "Narrow pulse",
            ],
        },
    ),
    (
        spec::OSC3_SHAPE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::OSC3_TUNE,
        SettingKind::Number {
            lowest: -2400,
            highest: 2400,
            unit: "{number:+d} ct",
            zero: None,
        },
    ),
    (
        spec::OSC3_MIX,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (
        spec::OSC3_SUB,
        SettingKind::Choice {
            choices: &[spec::OFF, "1", "2"],
            names: &["Off", "-1 octave", "-2 octaves"],
        },
    ),
    (spec::OSC3_ON, SettingKind::Toggle),
    (
        spec::NOISE_LEVEL,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (
        spec::RING,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (spec::TUNE_SNAP, SettingKind::Toggle),
    (
        spec::DRIFT,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (spec::FEEDBACK_ON, SettingKind::Toggle),
    (
        spec::FEEDBACK,
        SettingKind::Number {
            lowest: 0,
            highest: 10,
            unit: "{number}",
            zero: None,
        },
    ),
    (
        words::CIRCUIT,
        SettingKind::Choice {
            choices: &[spec::STOCK, words::MODDED],
            names: &["Stock", "Modded"],
        },
    ),
    (
        spec::FILTER_FM,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::WAVE,
        SettingKind::Choice {
            choices: &[spec::TRIANGLE, spec::SAW, spec::PULSE, spec::NOISE],
            names: &["Triangle", "Saw", "Pulse", "Noise"],
        },
    ),
    (
        spec::PULSE_WIDTH,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::DETUNE,
        SettingKind::Number {
            lowest: -100,
            highest: 100,
            unit: "{number:+d} c",
            zero: None,
        },
    ),
    (
        spec::FINE,
        SettingKind::Gauge {
            lowest: -100,
            highest: 100,
            what: spec::TENTH_CENTS,
        },
    ),
    (spec::RING_ON, SettingKind::Toggle),
    (spec::SYNC_ON, SettingKind::Toggle),
    (
        spec::INTERVAL,
        SettingKind::Number {
            lowest: -24,
            highest: 24,
            unit: "{number:+d} st",
            zero: None,
        },
    ),
    (
        spec::CHIP_VOICE,
        SettingKind::Choice {
            choices: &[spec::PULSE, spec::WAVE, spec::NOISE],
            names: &["Pulse", "Wave", "Noise"],
        },
    ),
    (
        spec::DUTY,
        SettingKind::Choice {
            choices: &[
                file_format::Duty::EIGHTH,
                file_format::Duty::QUARTER,
                file_format::Duty::HALF,
                file_format::Duty::THREE_QUARTERS,
            ],
            names: &["12.5%", "25%", "50%", "75%"],
        },
    ),
    (
        spec::WAVE_SHAPE,
        SettingKind::Choice {
            choices: &[
                spec::TRIANGLE,
                spec::SAW,
                spec::SQUARE,
                spec::SINE,
                spec::ORGAN,
            ],
            names: &["Triangle", "Saw", "Square", "Sine", "Organ"],
        },
    ),
    (
        spec::NOISE,
        SettingKind::Choice {
            choices: &[spec::LONG, spec::SHORT],
            names: &["Long", "Short"],
        },
    ),
    (
        spec::SWEEP_PACE,
        SettingKind::Number {
            lowest: 0,
            highest: 7,
            unit: "every {number}",
            zero: Some(file_format::ReadyBar::HELD),
        },
    ),
    (
        spec::SWEEP_DIRECTION,
        SettingKind::Choice {
            choices: &[
                file_format::ChipDirection::DOWN,
                file_format::ChipDirection::UP,
            ],
            names: &["Down", "Up"],
        },
    ),
    (
        spec::SWEEP_STEP,
        SettingKind::Number {
            lowest: 1,
            highest: 7,
            unit: "{number}",
            zero: None,
        },
    ),
    (
        spec::ACID_WAVE,
        SettingKind::Choice {
            choices: &[spec::SAW, spec::SQUARE],
            names: &["Saw", "Square"],
        },
    ),
    (
        spec::TUNING,
        SettingKind::Number {
            lowest: -12,
            highest: 12,
            unit: "{number:+d} st",
            zero: None,
        },
    ),
    (
        spec::MACHINE,
        SettingKind::Choice {
            choices: &[
                spec::KICK,
                spec::HARD_KICK,
                spec::SYNTH_KICK,
                spec::SNARE,
                spec::CLAP,
                spec::RIM,
                spec::HATS,
                spec::COWBELL,
                spec::ACOUSTIC_TOM,
                spec::KARPLUS_DRUM,
            ],
            names: &[
                "Kick",
                "Hard Kick",
                "Synth Kick",
                "Snare",
                "Clap",
                "Rim",
                "Hats",
                "Cowbell",
                "Acoustic Tom",
                "Karplus Drum",
            ],
        },
    ),
    (
        spec::CHOKE,
        SettingKind::Number {
            lowest: 0,
            highest: 16,
            unit: "{number}",
            zero: Some(spec::NONE),
        },
    ),
    (spec::OVERLAP, SettingKind::Toggle),
    (
        spec::ATTACK,
        SettingKind::Gauge {
            lowest: 0,
            highest: 10000,
            what: spec::MILLISECONDS,
        },
    ),
    (
        spec::ATTACK_CURVE,
        SettingKind::Number {
            lowest: -100,
            highest: 100,
            unit: "{number:+d}",
            zero: None,
        },
    ),
    (
        spec::HOLD,
        SettingKind::Gauge {
            lowest: 0,
            highest: 2000,
            what: spec::MILLISECONDS,
        },
    ),
    (
        spec::DECAY,
        SettingKind::Gauge {
            lowest: 0,
            highest: 10000,
            what: spec::MILLISECONDS,
        },
    ),
    (
        spec::SNAP,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::SUSTAIN,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::RELEASE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 10000,
            what: spec::MILLISECONDS,
        },
    ),
    (
        spec::TRIGGER,
        SettingKind::Choice {
            choices: &[spec::TRIGGER, spec::GATE],
            names: &["Trigger", "Gate"],
        },
    ),
    (
        spec::TRIGGER_TIME,
        SettingKind::Gauge {
            lowest: 5,
            highest: 500,
            what: spec::TENTHS,
        },
    ),
    (
        spec::MEMORY,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::AGE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::STABILITY,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::ACCENT,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::ACCENT_THRESHOLD,
        SettingKind::Number {
            lowest: 1,
            highest: 127,
            unit: "velocity {number}",
            zero: None,
        },
    ),
    (
        spec::ACCENT_SWEEP,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::ACCENT_DECAY,
        SettingKind::Gauge {
            lowest: 30,
            highest: 1000,
            what: spec::MILLISECONDS,
        },
    ),
    (
        spec::AMP_DECAY,
        SettingKind::Gauge {
            lowest: 200,
            highest: 8000,
            what: spec::MILLISECONDS,
        },
    ),
    (
        spec::SOFT_ATTACK,
        SettingKind::Gauge {
            lowest: 3,
            highest: 300,
            what: spec::TENTHS,
        },
    ),
    (
        spec::START_LEVEL,
        SettingKind::Number {
            lowest: 0,
            highest: 15,
            unit: "{number}/15",
            zero: None,
        },
    ),
    (
        spec::LEVEL_PACE,
        SettingKind::Number {
            lowest: 0,
            highest: 7,
            unit: "every {number}",
            zero: Some(file_format::ReadyBar::HELD),
        },
    ),
    (
        spec::LEVEL_DIRECTION,
        SettingKind::Choice {
            choices: &[
                file_format::ChipDirection::DOWN,
                file_format::ChipDirection::UP,
            ],
            names: &["Down", "Up"],
        },
    ),
    (
        spec::CUTOFF,
        SettingKind::Gauge {
            lowest: 20,
            highest: 18000,
            what: spec::HERTZ,
        },
    ),
    (
        spec::RESONANCE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::SLOPE,
        SettingKind::Choice {
            choices: &["6", "12", "18", "24"],
            names: &["6 dB", "12 dB", "18 dB", "24 dB"],
        },
    ),
    (
        spec::MODE,
        SettingKind::Choice {
            choices: &[spec::LOW, spec::BAND, spec::HIGH, spec::NOTCH],
            names: &["Low-pass", "Band-pass", "High-pass", "Notch"],
        },
    ),
    (
        spec::ENV_AMOUNT,
        SettingKind::Number {
            lowest: -100,
            highest: 100,
            unit: "{number:+}%",
            zero: None,
        },
    ),
    (
        spec::BASS_COMPENSATION,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::KEY_TRACK,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::DRIVE,
        SettingKind::Gauge {
            lowest: 0,
            highest: 100,
            what: spec::PERCENT,
        },
    ),
    (
        spec::GATE_MODE,
        SettingKind::Choice {
            choices: &[spec::VCA, spec::LOWPASS, spec::BOTH],
            names: &["VCA", "Lowpass", "Both"],
        },
    ),
    (
        spec::OPEN,
        SettingKind::Gauge {
            lowest: 100,
            highest: 16000,
            what: spec::HERTZ,
        },
    ),
    (
        spec::SIGNAL,
        SettingKind::Choice {
            choices: &[spec::OSCILLATOR, spec::PING, spec::BOTH],
            names: &["Oscillator", "Ping", "Both"],
        },
    ),
    (
        spec::PING_TIME,
        SettingKind::Gauge {
            lowest: 5,
            highest: 200,
            what: spec::TENTHS,
        },
    ),
];
pub static TYPE_SETTING_KINDS: &[(&str, &str, SettingKind)] = &[
    (
        spec::LOW_PASS_GATE,
        spec::TRIGGER,
        SettingKind::Choice {
            choices: &[
                spec::TRIGGER,
                spec::GATE,
                spec::ENV1,
                spec::ENV2,
                spec::ENV3,
            ],
            names: &["Trigger", "Gate", "Env 1", "Env 2", "Env 3"],
        },
    ),
    (
        spec::LOW_PASS_GATE,
        spec::GATE_MODE,
        SettingKind::Choice {
            choices: &[spec::LOWPASS, spec::BOTH],
            names: &["Lowpass", "Both"],
        },
    ),
    (
        words::LOW_PASS_GATE_AMP,
        spec::TRIGGER,
        SettingKind::Choice {
            choices: &[spec::TRIGGER, spec::GATE, spec::ENV1],
            names: &["Trigger", "Gate", "Env 1"],
        },
    ),
    (
        spec::SID_ADSR,
        spec::ATTACK,
        SettingKind::SidTime {
            highest: 15,
            times: 1,
        },
    ),
    (
        spec::SID_ADSR,
        spec::DECAY,
        SettingKind::SidTime {
            highest: 15,
            times: 3,
        },
    ),
    (
        spec::SID_ADSR,
        spec::RELEASE,
        SettingKind::SidTime {
            highest: 15,
            times: 3,
        },
    ),
    (
        spec::SID_ADSR,
        spec::SUSTAIN,
        SettingKind::Number {
            lowest: 0,
            highest: 15,
            unit: "{number}/15",
            zero: None,
        },
    ),
    (
        spec::SALLEN_KEY,
        spec::MODE,
        SettingKind::Choice {
            choices: &[spec::LOW, spec::HIGH],
            names: &["Low-pass", "High-pass"],
        },
    ),
];
/// The types each part may be, with their names on screen.
use llamatron_names::spec;
use llamatron_names::{file_format, words};
pub static PART_TYPES: &[(&str, &[&str], &[&str])] = &[
    (
        spec::OSCILLATORS,
        &[
            spec::BASIC,
            spec::ASHEVILLE,
            spec::SID,
            spec::POCKET,
            spec::ACID,
            spec::DRUM,
        ],
        &["Basic", "Asheville", "SID", "Pocket", "Oh3", "MechaDrum"],
    ),
    (
        spec::AMP,
        &[
            spec::CLEAN,
            spec::TRANSISTOR,
            spec::OTA_VCA,
            words::LOW_PASS_GATE_AMP,
        ],
        &["Clean", "Transistor", "OTA", "Low-pass gate"],
    ),
    (
        spec::FILTER,
        &[
            spec::NONE,
            spec::LADDER,
            spec::MULTIMODE,
            spec::SALLEN_KEY,
            spec::DIODE,
            spec::OTA,
            spec::LOW_PASS_GATE,
        ],
        &[
            "(none)",
            "Ladder",
            "Multimode",
            "Sallen-Key",
            "Diode",
            "OTA",
            "Low-pass gate",
        ],
    ),
    (
        spec::ENV1,
        &[
            spec::ADSR,
            spec::AR,
            spec::ASR,
            spec::SID_ADSR,
            spec::VACTROL,
            spec::ACID_GATE,
            spec::CHIP_STEPS,
        ],
        &[
            "ADSR",
            "AR",
            "ASR",
            "SID ADSR",
            "Vactrol",
            "Acid gate",
            "Chip steps",
        ],
    ),
    (
        spec::ENV2,
        &[
            spec::NONE,
            spec::ADSR,
            spec::AR,
            spec::ASR,
            spec::SID_ADSR,
            spec::VACTROL,
            spec::ACID_GATE,
            spec::CHIP_STEPS,
        ],
        &[
            "Off",
            "ADSR",
            "AR",
            "ASR",
            "SID ADSR",
            "Vactrol",
            "Acid gate",
            "Chip steps",
        ],
    ),
    (
        spec::ENV3,
        &[
            spec::NONE,
            spec::ADSR,
            spec::AR,
            spec::ASR,
            spec::SID_ADSR,
            spec::VACTROL,
            spec::ACID_GATE,
            spec::CHIP_STEPS,
        ],
        &[
            "Off",
            "ADSR",
            "AR",
            "ASR",
            "SID ADSR",
            "Vactrol",
            "Acid gate",
            "Chip steps",
        ],
    ),
];
pub static SID_ATTACK_MS: &[i64] = &[
    2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000,
];
