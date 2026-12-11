// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1: six tones struck together, for kicks above all, with an envelope of their own.

pub mod settings;
mod sound;
pub mod text;
pub mod waves;

use llamatron_core::editing::format::Zone;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::settings::GlitchDrumMode;
pub use self::sound::*;
use self::waves::WaveSource;
use crate::constants::spec;
use crate::{declared, Disconnection, Layout, MatrixOffers, Part, Preset, FULL_PERCENT};

pub const MOST_BEND: i64 = 72;
pub const LONGEST_HOLD_MS: i64 = 500;
pub const SHORTEST_DECAY_MS: i64 = 10;
pub const LONGEST_DECAY_MS: i64 = 8000;
pub const SHORTEST_BEND_MS: i64 = 5;
pub const LONGEST_BEND_MS: i64 = 1000;

/// Where each setting starts: its Harmonics, Fold and Curve in percent, its Attack in percent from noise to slow, its
/// Hold, Decay and Bend time in milliseconds, and its Bend in half steps.
const STARTING_HARMONICS: i64 = 10;
const STARTING_FOLD: i64 = 10;
const STARTING_CURVE: i64 = 60;
const STARTING_ATTACK: i64 = 50;
const STARTING_HOLD_MS: i64 = 12;
const STARTING_DECAY_MS: i64 = 420;
const STARTING_BEND: i64 = 36;
const STARTING_BEND_MS: i64 = 40;

/// Where the Attack's pop and its slow attack begin, in percent.
const POP_FROM: i64 = 40;
const SLOW_FROM: i64 = 70;
static ATTACK_ZONES: [Zone; 3] = [
    Zone::from(0, text::MSG_NOISE),
    Zone::from(POP_FROM, text::MSG_POP),
    Zone::from(SLOW_FROM, text::MSG_SLOW),
];

pub static MODE: SettingDeclaration<ChoiceKind<GlitchDrumMode>> =
    SettingDeclaration::new(spec::MODE, text::MSG_MODE, ChoiceKind::named(text::MSG_MODE_NAMES))
        .defaulting_to(GlitchDrumMode::Bent);
pub static SOURCE: SettingDeclaration<ChoiceKind<WaveSource>> = SettingDeclaration::new(
    spec::SOURCE,
    text::MSG_SOURCE,
    ChoiceKind::named(text::MSG_SOURCE_NAMES),
)
.defaulting_to(WaveSource::Waves);
pub static HARMONICS: SettingDeclaration<WholeKind> =
    declared::percent(spec::HARMONICS, text::MSG_HARMONICS, STARTING_HARMONICS);
pub static SPREAD: SettingDeclaration<WholeKind> =
    declared::percent(spec::SPREAD, text::MSG_SPREAD, 0);
pub static MORPH: SettingDeclaration<WholeKind> =
    declared::percent(spec::MORPH, text::MSG_MORPH, 0);
pub static FOLD: SettingDeclaration<WholeKind> =
    declared::percent(spec::FOLD, text::MSG_FOLD, STARTING_FOLD);
pub static ATTACK: SettingDeclaration<WholeKind> =
    declared::zoned(spec::ATTACK, text::MSG_ATTACK, FULL_PERCENT, &ATTACK_ZONES)
        .defaulting_to(STARTING_ATTACK);
pub static HOLD: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::HOLD, text::MSG_HOLD, (0, LONGEST_HOLD_MS))
        .defaulting_to(STARTING_HOLD_MS);
pub static DECAY: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::DECAY, text::MSG_DECAY, (SHORTEST_DECAY_MS, LONGEST_DECAY_MS))
        .defaulting_to(STARTING_DECAY_MS);
pub static CURVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::CURVE, text::MSG_CURVE, STARTING_CURVE);
pub static BEND: SettingDeclaration<WholeKind> =
    declared::bounded(spec::BEND, text::MSG_BEND, (0, MOST_BEND), text::MSG_SEMITONES)
        .defaulting_to(STARTING_BEND);
pub static BEND_TIME: SettingDeclaration<WholeKind> = declared::milliseconds(
    spec::BEND_TIME,
    text::MSG_BEND_TIME,
    (SHORTEST_BEND_MS, LONGEST_BEND_MS),
)
.defaulting_to(STARTING_BEND_MS);

pub static GLITCH_DRUM: Part = Part {
    name: spec::GLITCH_DRUM,
    shown_name: text::MSG_GLITCH_DRUM_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[
            spec::PITCH,
            spec::HARMONICS,
            spec::SPREAD,
            spec::MORPH,
            spec::FOLD,
            spec::GRAIN,
            spec::ATTACK,
            spec::HOLD,
            spec::DECAY,
            spec::CURVE,
            spec::BEND,
            spec::BEND_TIME,
        ],
    },
    unhooks: &[Disconnection::always(spec::DISCONNECT_AMP)],
};
