// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus: up to 64 stacked saws in stereo, with more an octave up and down, a sub, saturation and a chorus.

pub mod settings;
mod sound;
mod stack;
pub mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::settings::{ChorusAmount, Saws, Width};
pub use self::sound::*;
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part, Preset};

/// How far the saws are detuned from one another where they start, in percent.
const STARTING_SPREAD: i64 = 50;

pub static SAWS: SettingDeclaration<ChoiceKind<Saws>> =
    SettingDeclaration::new(spec::SAWS, text::MSG_SAWS, ChoiceKind::named(text::MSG_SAWS_NAMES))
        .defaulting_to(Saws::SixtyFour);
pub static SPREAD: SettingDeclaration<WholeKind> =
    declared::percent(spec::SPREAD, text::MSG_SPREAD, STARTING_SPREAD);
pub static WIDTH: SettingDeclaration<ChoiceKind<Width>> = SettingDeclaration::new(
    spec::STEREO_WIDTH,
    text::MSG_WIDTH,
    ChoiceKind::named(text::MSG_WIDTH_NAMES),
)
.defaulting_to(Width::Wide);
pub static LOW_CUT: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::LOW_CUT, text::MSG_LOW_CUT, FlagKind);
pub static OCTAVE_UP: SettingDeclaration<WholeKind> =
    declared::percent(spec::OCTAVE_UP, text::MSG_OCTAVE_UP, 0);
pub static OCTAVE_DOWN: SettingDeclaration<WholeKind> =
    declared::percent(spec::OCTAVE_DOWN, text::MSG_OCTAVE_DOWN, 0);
pub static SUB: SettingDeclaration<WholeKind> = declared::percent(spec::SUB, text::MSG_SUB, 0);
pub static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIVE, text::MSG_DRIVE, 0);
pub static CHORUS: SettingDeclaration<ChoiceKind<ChorusAmount>> = SettingDeclaration::new(
    spec::CHORUS,
    text::MSG_CHORUS,
    ChoiceKind::named(text::MSG_CHORUS_NAMES),
)
.defaulting_to(ChorusAmount::Off);

pub static ULTRASAWRUS: Part = Part {
    name: spec::ULTRASAWRUS,
    shown_name: text::MSG_ULTRASAWRUS_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(8))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[
            spec::PITCH,
            spec::SPREAD,
            spec::OCTAVE_UP,
            spec::OCTAVE_DOWN,
            spec::SUB,
            spec::DRIVE,
        ],
    },
    unhooks: &[],
};
