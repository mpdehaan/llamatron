// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer: a tone made by stepping a register of bits, from plain to wild.

mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;
pub(crate) mod tones;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting::Setting;

use self::settings::{Driver, GlitchTone};
pub(crate) use self::sound::*;
use super::pictures::long_note;
use super::{
    built, no_techniques, offers, tuned, type_move, Aliasing, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::settings::MAX_VOICES;
use crate::{MatrixOffers, Part};

pub(crate) static TONE: Setting<ChoiceKind<GlitchTone>> =
    Setting::new(spec::TONE, text::MSG_TONE, ChoiceKind::named(&text::MSG_TONE_NAMES))
        .defaulting_to(GlitchTone::D);
pub(crate) static DRIVEN_BY: Setting<ChoiceKind<Driver>> = Setting::new(
    spec::DRIVEN_BY,
    text::MSG_DRIVEN_BY,
    ChoiceKind::named(&text::MSG_DRIVEN_BY_NAMES),
)
.defaulting_to(Driver::Off);

pub(crate) static GLITCH_COMPUTER: Part = Part {
    name: spec::GLITCH_COMPUTER,
    shown_name: text::MSG_GLITCH_COMPUTER_NAME,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            DestinationOffer::new(
                spec::TONE,
                text::MSG_TONE_OFFER,
                Destination::OfType(type_move::TONE),
            ),
            DestinationOffer::new(
                spec::DRIVEN_BY,
                text::MSG_DRIVEN_BY_OFFER,
                Destination::OfType(type_move::DRIVEN_BY),
            ),
            offers::GRAIN,
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: GLITCH_COMPUTER.name,
    part: &GLITCH_COMPUTER,
    build: built::<settings::GlitchComputerOscillators>,
    tuning: tuned::<settings::GlitchComputerOscillators>,
    editor: SavedObjectAccess::of::<settings::GlitchComputerOscillators>(),
    plays: Polyphony::Voices(MAX_VOICES),
    count: OscillatorCount::One,
    range: Suitability::Any,
    suggested_range: |_| Some(0..=127),
    register_octaves: |_| 0,
    // Its aliasing is the instrument's own sound (3863 A).
    aliasing: Aliasing::OwnSound,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&super::ONE_VOICE),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[long_note(MovedBy::Every)]),
    gain_decibels: -2.5,
    techniques: no_techniques,
};
