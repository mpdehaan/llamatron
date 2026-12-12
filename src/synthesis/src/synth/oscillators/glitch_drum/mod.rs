// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1: six tones struck together, for kicks above all, with an envelope of their own.

pub(crate) mod settings;
mod sound;
pub(crate) mod text;
pub(crate) mod waves;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::format::Zone;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::settings::GlitchDrumMode;
pub(crate) use self::sound::*;
use self::waves::WaveSource;
use super::{
    built, offers, tuned, type_move, GlideSupport, OscillatorEntry, Polyphony, Suitability,
};
use crate::constants::spec;
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::settings::DISCONNECT_AMP;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, FULL_PERCENT};

pub(crate) const MOST_BEND: i64 = 72;
pub(crate) const LONGEST_HOLD_MS: i64 = 500;
pub(crate) const SHORTEST_DECAY_MS: i64 = 10;
pub(crate) const LONGEST_DECAY_MS: i64 = 8000;
pub(crate) const SHORTEST_BEND_MS: i64 = 5;
pub(crate) const LONGEST_BEND_MS: i64 = 1000;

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

pub(crate) static MODE: SettingDeclaration<ChoiceKind<GlitchDrumMode>> = SettingDeclaration::new(
    spec::MODE,
    synth_text::MSG_MODE,
    ChoiceKind::named(text::MSG_MODE_NAMES),
)
.defaulting_to(GlitchDrumMode::Bent);
pub(crate) static SOURCE: SettingDeclaration<ChoiceKind<WaveSource>> = SettingDeclaration::new(
    spec::SOURCE,
    text::MSG_SOURCE,
    ChoiceKind::named(text::MSG_SOURCE_NAMES),
)
.defaulting_to(WaveSource::Waves);
pub(crate) static HARMONICS: SettingDeclaration<WholeKind> =
    declared::percent(spec::HARMONICS, text::MSG_HARMONICS, STARTING_HARMONICS);
pub(crate) static SPREAD: SettingDeclaration<WholeKind> =
    declared::percent(spec::SPREAD, synth_text::MSG_SPREAD, 0);
pub(crate) static MORPH: SettingDeclaration<WholeKind> =
    declared::percent(spec::MORPH, text::MSG_MORPH, 0);
pub(crate) static FOLD: SettingDeclaration<WholeKind> =
    declared::percent(spec::FOLD, text::MSG_FOLD, STARTING_FOLD);
pub(crate) static ATTACK: SettingDeclaration<WholeKind> =
    declared::zoned(spec::ATTACK, synth_text::MSG_ATTACK, FULL_PERCENT, &ATTACK_ZONES)
        .defaulting_to(STARTING_ATTACK);
pub(crate) static HOLD: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::HOLD, synth_text::MSG_HOLD, (0, LONGEST_HOLD_MS))
        .defaulting_to(STARTING_HOLD_MS);
pub(crate) static DECAY: SettingDeclaration<WholeKind> = declared::milliseconds(
    spec::DECAY,
    synth_text::MSG_DECAY,
    (SHORTEST_DECAY_MS, LONGEST_DECAY_MS),
)
.defaulting_to(STARTING_DECAY_MS);
pub(crate) static CURVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::CURVE, text::MSG_CURVE, STARTING_CURVE);
pub(crate) static BEND: SettingDeclaration<WholeKind> =
    declared::bounded(spec::BEND, text::MSG_BEND, (0, MOST_BEND), text::MSG_SEMITONES)
        .defaulting_to(STARTING_BEND);
pub(crate) static BEND_TIME: SettingDeclaration<WholeKind> = declared::milliseconds(
    spec::BEND_TIME,
    text::MSG_BEND_TIME,
    (SHORTEST_BEND_MS, LONGEST_BEND_MS),
)
.defaulting_to(STARTING_BEND_MS);

pub(crate) static GLITCH_DRUM: Part = Part {
    name: spec::GLITCH_DRUM,
    shown_name: text::MSG_GLITCH_DRUM_NAME,
    offers: MatrixOffers {
        sources: &[offers::OSC],
        destinations: &[
            offers::PITCH,
            DestinationOffer::new(
                spec::HARMONICS,
                text::MSG_HARMONICS_OFFER,
                Destination::OfType(type_move::HARMONICS),
            ),
            offers::SPREAD,
            DestinationOffer::new(
                spec::MORPH,
                text::MSG_MORPH_OFFER,
                Destination::OfType(type_move::MORPH),
            ),
            DestinationOffer::new(
                spec::FOLD,
                text::MSG_FOLD_OFFER,
                Destination::OfType(type_move::FOLD),
            ),
            offers::GRAIN,
            DestinationOffer::new(
                spec::ATTACK,
                text::MSG_ATTACK_OFFER,
                Destination::OfType(type_move::ATTACK),
            ),
            DestinationOffer::new(
                spec::HOLD,
                text::MSG_HOLD_OFFER,
                Destination::OfType(type_move::HOLD),
            ),
            DestinationOffer::new(
                spec::DECAY,
                text::MSG_DECAY_OFFER,
                Destination::OfType(type_move::DECAY),
            ),
            DestinationOffer::new(
                spec::CURVE,
                text::MSG_CURVE_OFFER,
                Destination::OfType(type_move::CURVE),
            ),
            DestinationOffer::new(
                spec::BEND,
                text::MSG_BEND_OFFER,
                Destination::OfType(type_move::BEND),
            ),
            DestinationOffer::new(
                spec::BEND_TIME,
                text::MSG_BEND_TIME_OFFER,
                Destination::OfType(type_move::BEND_TIME),
            ),
        ],
    },
    unhooks: &[DISCONNECT_AMP.id()],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: GLITCH_DRUM.name,
    part: &GLITCH_DRUM,
    build: built::<settings::GlitchDrumOscillators>,
    tuning: tuned::<settings::GlitchDrumOscillators>,
    editor: SavedObjectAccess::of::<settings::GlitchDrumOscillators>(),
    plays: Polyphony::Voices,
    range: Suitability::Drum,
    glide: GlideSupport::Never,
    part_config: None,
    voices: Some(1),
};
