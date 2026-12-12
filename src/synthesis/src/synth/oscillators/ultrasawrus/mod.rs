// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus: up to 64 stacked saws in stereo, with more an octave up and down, a sub, saturation and a chorus.

pub(crate) mod settings;
mod sound;
mod stack;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::settings::{ChorusAmount, Saws, Width};
pub(crate) use self::sound::*;
use super::{
    built, offers, tuned, type_move, GlideSupport, OscillatorEntry, Polyphony, Suitability,
};
use crate::constants::spec;
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part};

/// How far the saws are detuned from one another where they start, in percent.
const STARTING_SPREAD: i64 = 50;

pub(crate) static SAWS: SettingDeclaration<ChoiceKind<Saws>> =
    SettingDeclaration::new(spec::SAWS, text::MSG_SAWS, ChoiceKind::named(text::MSG_SAWS_NAMES))
        .defaulting_to(Saws::SixtyFour);
pub(crate) static SPREAD: SettingDeclaration<WholeKind> =
    declared::percent(spec::SPREAD, synth_text::MSG_SPREAD, STARTING_SPREAD);
pub(crate) static WIDTH: SettingDeclaration<ChoiceKind<Width>> = SettingDeclaration::new(
    spec::STEREO_WIDTH,
    text::MSG_WIDTH,
    ChoiceKind::named(text::MSG_WIDTH_NAMES),
)
.defaulting_to(Width::Wide);
pub(crate) static LOW_CUT: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::LOW_CUT, text::MSG_LOW_CUT, FlagKind);
pub(crate) static OCTAVE_UP: SettingDeclaration<WholeKind> =
    declared::percent(spec::OCTAVE_UP, text::MSG_OCTAVE_UP, 0);
pub(crate) static OCTAVE_DOWN: SettingDeclaration<WholeKind> =
    declared::percent(spec::OCTAVE_DOWN, text::MSG_OCTAVE_DOWN, 0);
pub(crate) static SUB: SettingDeclaration<WholeKind> =
    declared::percent(spec::SUB, text::MSG_SUB, 0);
pub(crate) static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIVE, synth_text::MSG_DRIVE, 0);
pub(crate) static CHORUS: SettingDeclaration<ChoiceKind<ChorusAmount>> = SettingDeclaration::new(
    spec::CHORUS,
    text::MSG_CHORUS,
    ChoiceKind::named(text::MSG_CHORUS_NAMES),
)
.defaulting_to(ChorusAmount::Off);

pub(crate) static ULTRASAWRUS: Part = Part {
    name: spec::ULTRASAWRUS,
    shown_name: text::MSG_ULTRASAWRUS_NAME,
    offers: MatrixOffers {
        sources: &[offers::OSC],
        destinations: &[
            offers::PITCH,
            offers::SPREAD,
            DestinationOffer::new(
                spec::OCTAVE_UP,
                text::MSG_OCTAVE_UP_OFFER,
                Destination::OfType(type_move::OCTAVE_UP),
            ),
            DestinationOffer::new(
                spec::OCTAVE_DOWN,
                text::MSG_OCTAVE_DOWN_OFFER,
                Destination::OfType(type_move::OCTAVE_DOWN),
            ),
            DestinationOffer::new(
                spec::SUB,
                text::MSG_SUB_OFFER,
                Destination::OfType(type_move::SUB),
            ),
            DestinationOffer::new(
                spec::DRIVE,
                text::MSG_DRIVE_OFFER,
                Destination::OfType(type_move::DRIVE),
            ),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: ULTRASAWRUS.name,
    part: &ULTRASAWRUS,
    build: built::<settings::UltrasawrusOscillators>,
    tuning: tuned::<settings::UltrasawrusOscillators>,
    editor: SavedObjectAccess::of::<settings::UltrasawrusOscillators>(),
    plays: Polyphony::Voices,
    range: Suitability::Chords,
    glide: GlideSupport::Offered,
    part_config: None,
    voices: Some(8),
};
