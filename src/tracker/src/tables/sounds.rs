// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

use llamatron_backend::constants::spec::{FILTER, GLIDE_SHAPE, LFOS, VOLUME};
use llamatron_model::file::constants::file_format::InstrumentRole;
use llamatron_parts::constants::spec::{EFFECT, EFFECTS, OSCILLATORS};
use llamatron_parts::constants::{file_format, spec};
use llamatron_parts::Part;
pub use llamatron_parts::{Control, Preset, Unit};

use crate::constants::spec::{ENGINE, FILTER_SHARING, PERCUSSION, PER_NOTE};

/// Each engine's preset sound, by the engine's name.
pub static ENGINE_PRESETS: &[(&str, Preset)] = &[
    (
        spec::ASHEVILLE,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (spec::GLIDE, Preset::Whole(0)),
            (FILTER_SHARING, Preset::Text(PER_NOTE)),
            (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::ASHEVILLE))])),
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
            (spec::ENV3, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (
                FILTER,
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
            (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::TRANSISTOR))])),
            (EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::BASIC,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(4)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (FILTER_SHARING, Preset::Text(PER_NOTE)),
            (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::BASIC))])),
            (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::ADSR))])),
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
            (FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::LADDER))])),
            (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
            (EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::SID,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (FILTER_SHARING, Preset::Text(file_format::FilterSharing::SHARED)),
            (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::SID))])),
            (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::SID_ADSR))])),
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
            (FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
            (EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::POCKET,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(false)),
            (spec::GLIDE, Preset::Whole(0)),
            (FILTER_SHARING, Preset::Text(file_format::FilterSharing::SHARED)),
            (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::POCKET))])),
            (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CHIP_STEPS))])),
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
            (FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
            (EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        spec::OH3,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (file_format::SoundSetting::LEGATO, Preset::Flag(true)),
            (spec::GLIDE, Preset::Whole(60)),
            (FILTER_SHARING, Preset::Text(PER_NOTE)),
            (
                OSCILLATORS,
                Preset::Map(&[
                    (spec::TYPE, Preset::Text(spec::OH3)),
                    (spec::ACID_WAVE, Preset::Text(spec::SAW)),
                ]),
            ),
            (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::ACID_GATE))])),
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
                FILTER,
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
                EFFECTS,
                Preset::List(&[Preset::Map(&[
                    (EFFECT, Preset::Text(spec::DRIVE_EFFECT)),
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
            (FILTER_SHARING, Preset::Text(file_format::FilterSharing::SHARED)),
            (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::DRUM))])),
            (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::ENV2, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::ENV3, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
            (EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
    (
        KIT_ENGINE,
        Preset::Map(&[
            (spec::VOICES, Preset::Whole(1)),
            (FILTER_SHARING, Preset::Text(file_format::FilterSharing::SHARED)),
            (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::KIT))])),
            (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::ENV2, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::ENV3, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
            (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
            (EFFECTS, Preset::List(&[])),
            (spec::MATRIX, Preset::List(&[])),
        ]),
    ),
];

/// The engine a kit track's instrument starts on.
pub const KIT_ENGINE: &str = spec::KIT;

pub static SOUND_DEFAULTS: Preset = Preset::Map(&[
    (ENGINE, Preset::Text(spec::BASIC)),
    (VOLUME, Preset::Whole(90)),
    (GLIDE_SHAPE, Preset::Text(file_format::GlideShape::FIXED_LOG)),
    (LFOS, Preset::List(&[])),
]);
/// The engines an instrument of each role may play, the first the role's own.
/// The first engine a role offers, which a new instrument of that role plays: Basic for a main track's, MechaDrum for a
/// drum track's.
pub fn first_engine(role: &str) -> &'static str {
    ENGINES_OF_ROLE
        .iter()
        .find(|(found, _)| *found == role)
        .and_then(|(_, engines)| engines.first().copied())
        .unwrap_or_default()
}

pub static ENGINES_OF_ROLE: &[(&str, &[&str])] = &[
    (InstrumentRole::NORMAL, &[spec::BASIC, spec::ASHEVILLE, spec::SID, spec::POCKET, spec::OH3]),
    (PERCUSSION, &[spec::DRUM]),
];

/// An envelope that choosing a type of oscillators sets.
pub struct StartingEnvelope {
    pub oscillators: &'static str,
    pub slot: &'static str,
    pub envelope: &'static str,
}

pub static STARTING_ENVELOPES: &[StartingEnvelope] = &[StartingEnvelope {
    oscillators: spec::POWER_CART,
    slot: spec::ENV1,
    envelope: spec::CHIP_FALL,
}];

/// The parts of a voice whose types a person chooses, in the Instrument page's order.
pub const VOICE_PARTS: [&str; 6] =
    [OSCILLATORS, spec::AMP, FILTER, spec::ENV1, spec::ENV2, spec::ENV3];

/// The types a part of a voice offers, each its name and its name on the picker, from its kind's registry: Env 1,
/// which opens the Amp, is never off.
pub fn offered_types(part: &str) -> Vec<(&'static str, &'static str)> {
    use llamatron_parts::synth::{amp, envelopes, filters, oscillators};
    match part {
        OSCILLATORS => oscillators::offered(),
        spec::AMP => amp::offered(),
        FILTER => filters::offered(),
        spec::ENV1 => {
            envelopes::offered().into_iter().filter(|(name, _)| *name != envelopes::OFF).collect()
        }
        spec::ENV2 | spec::ENV3 => envelopes::offered(),
        _ => Vec::new(),
    }
}
pub static SID_ATTACK_MS: &[i64] =
    &[2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000];

/// The description of a type of a voice's part, where its kind has moved into the parts' subtree.
pub fn described(kind: &str) -> Option<&'static Part> {
    use llamatron_parts::synth::{amp, envelopes, filters, oscillators};
    oscillators::oscillator(kind)
        .or_else(|| filters::filter(kind))
        .or_else(|| amp::amp_type(kind))
        .or_else(|| envelopes::envelope(kind))
}

/// The default of one of a type's settings.
pub fn type_default(kind: &str, name: &str) -> Option<Preset> {
    described(kind)?.default_of(name)
}
