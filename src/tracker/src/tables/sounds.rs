// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

use llamatron_backend::parts::{Condition, Layout, LayoutItem, Part};
pub use llamatron_backend::parts::{Control, Preset, Unit};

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
                    (
                        spec::EFFECT,
                        Preset::Text(llamatron_backend::parts::effects::drive::names::NAME),
                    ),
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

/// The description of a type of a voice's part, where its kind has moved into the parts' subtree.
pub fn described(kind: &str) -> Option<&'static Part> {
    use llamatron_backend::parts::synth::{amp, envelopes, filters, oscillators};
    oscillators::oscillator(kind)
        .or_else(|| filters::filter(kind))
        .or_else(|| amp::amp_type(kind))
        .or_else(|| envelopes::envelope(kind))
}

/// A type's settings, in order.
pub fn type_settings(kind: &str) -> Vec<&'static str> {
    described(kind).map_or_else(Vec::new, |part| {
        part.settings.iter().map(|setting| setting.key).collect()
    })
}

/// How a type shows one of its settings.
pub fn setting_control(kind: &str, name: &str) -> Option<Control> {
    described(kind)?
        .settings
        .iter()
        .find(|setting| setting.key == name)
        .map(|setting| setting.control)
}

/// The default of one of a type's settings.
pub fn type_default(kind: &str, name: &str) -> Option<Preset> {
    described(kind)?.default_of(name)
}

/// Whether a setting of a type shows only with the part's Circuit set to Modded.
pub fn modded_only(kind: &str, name: &str) -> bool {
    let Some(Layout::Items(items)) = described(kind).map(|part| part.layout) else {
        return false;
    };
    items.iter().any(|item| {
        matches!(item, LayoutItem::When(Condition::Is(key, value), setting)
            if *key == words::CIRCUIT && *value == words::MODDED && setting.key == name)
    })
}
