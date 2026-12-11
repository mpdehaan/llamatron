// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO: a cycle of its Shape, free at a Rate across its Speed's span, synced to a division of the beat, or at
//! audio rate following the key at a ratio to the note; its depth fading in after a note, its cycle restarting as its
//! Restart says.

mod settings;

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::format::{Format, ReadoutKind};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::synths;
use llamatron_strings::text::fill;

pub use self::settings::LfoModulator;
use super::{constants, text, LfoRestart};
use crate::constants::spec;
use crate::synth::speeds as speed;
use crate::{declared, Layout, MatrixOffers, Part, Unit, FULL_PERCENT};

/// A new LFO's Rate, in percent across its Speed's span; and the longest it fades in, in milliseconds.
const DEFAULT_RATE_PERCENT: i64 = 74;
const LONGEST_FADE_IN: i64 = 10_000;

pub static SHAPE: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    spec::SHAPE,
    text::MSG_SHAPE,
    WordListKind::named(text::MSG_SHAPE_NAMES),
)
.short(text::MSG_SHORT_SHAPE);
pub static SYNC: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::SYNC, text::MSG_SYNC, FlagKind).short(text::MSG_SHORT_SYNC);
pub static SPEED: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    spec::SPEED,
    text::MSG_SPEED,
    WordListKind::named(text::MSG_SPEED_NAMES),
)
.defaulting_to(speed::DEFAULT_SPEED)
.short(text::MSG_SHORT_SPEED);
pub static DIVISION: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    spec::DIVISION,
    text::MSG_DIVISION,
    WordListKind::named(text::MSG_DIVISION_NAMES),
)
.defaulting_to(speed::DEFAULT_DIVISION)
.short(text::MSG_SHORT_RATE);
/// The Rate, in percent across its Speed's span, shown with the hertz it gives there.
pub static RATE: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    spec::RATE_PERCENT,
    text::MSG_RATE,
    WholeKind::between(0, FULL_PERCENT),
)
.drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
.shown_as(
    Format::filled(synths::MSG_LFO_RATE_SHOWN, fill::PERCENT)
        .measured(fill::HERTZ, ReadoutKind::Hertz),
)
.defaulting_to(DEFAULT_RATE_PERCENT)
.short(text::MSG_SHORT_RATE);
pub static RATIO: SettingDeclaration<WordListKind> =
    SettingDeclaration::new(spec::RATIO, text::MSG_RATIO, WordListKind::as_written(speed::RATIOS))
        .defaulting_to(speed::DEFAULT_RATIO)
        .short(text::MSG_SHORT_RATE);
pub static KEY: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::KEY, text::MSG_KEY, FlagKind).short(text::MSG_SHORT_KEY);
/// How long its depth takes to rise after a note, in milliseconds, none shown as off.
pub static FADE_IN: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::FADE_IN, text::MSG_FADE_IN, (0, LONGEST_FADE_IN))
        .shown_as(
            Format::filled(Unit::Milliseconds.template(), fill::NUMBER)
                .with_zero(Some(text::MSG_FADE_IN_OFF)),
        )
        .short(text::MSG_SHORT_FADE_IN);
pub static RESTART: SettingDeclaration<ChoiceKind<LfoRestart>> = SettingDeclaration::new(
    spec::RESTART,
    text::MSG_RESTART,
    ChoiceKind::named(text::MSG_RESTART_NAMES),
)
.defaulting_to(LfoRestart::OnPlay)
.short(text::MSG_SHORT_RESTART);

pub static LFO: Part = Part {
    name: spec::LFO,
    shown_name: text::MSG_LFO_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    // The LFO's value to read, and its rate to move.
    offers: MatrixOffers { sources: &[constants::SLOT_ITSELF], destinations: &[constants::RATE] },
    unhooks: &[],
};
