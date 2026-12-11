// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SID: the home computer chip's voice, its four waves, ring modulation and sync, and an arpeggio of its own.

pub mod arpeggio;
pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{marks, synths};

use self::arpeggio::{ArpeggioKind, MOST_INTERVAL};
pub use self::sound::*;
use super::{text, SidWave};
use crate::constants::spec;
use crate::{declared, Layout, Part};

/// The pulse's width it starts on, in percent of a cycle: a square; and the half steps its second oscillator starts
/// from the first: a fifth.
const STARTING_PULSE_WIDTH: i64 = 50;
const STARTING_INTERVAL: i64 = 7;

pub static WAVE: SettingDeclaration<ChoiceKind<SidWave>> = SettingDeclaration::new(
    spec::WAVE,
    text::MSG_WAVE,
    ChoiceKind::named(text::MSG_SID_WAVE_NAMES),
)
.defaulting_to(SidWave::Pulse);
pub static PULSE_WIDTH: SettingDeclaration<WholeKind> =
    declared::percent(spec::PULSE_WIDTH, text::MSG_PULSE_WIDTH, STARTING_PULSE_WIDTH);
pub static RING_ON: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::RING_ON, text::MSG_RING_ON, FlagKind);
pub static SYNC_ON: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::SYNC_ON, text::MSG_SYNC_ON, FlagKind);
pub static INTERVAL: SettingDeclaration<WholeKind> = declared::bounded(
    spec::INTERVAL,
    text::MSG_INTERVAL,
    (-MOST_INTERVAL, MOST_INTERVAL),
    marks::MSG_SEMITONES_SHOWN,
)
.defaulting_to(STARTING_INTERVAL);
pub static ARPEGGIO: SettingDeclaration<ArpeggioKind> =
    SettingDeclaration::new(spec::ARPEGGIO, text::MSG_ARPEGGIO, ArpeggioKind)
        .short(synths::MSG_ARPEGGIO_LABEL);

pub static SID: Part = Part {
    name: spec::SID,
    shown_name: text::MSG_SID_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
