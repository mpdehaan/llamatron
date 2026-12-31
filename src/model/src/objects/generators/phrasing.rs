// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phrasing generator's settings, each declared once and reached through its declaration (`phrasing.get(&BREATH)`):
//! how long a line lasts, the breath after it, and how far its loudness rises and falls; and its layout, in its file's
//! order.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::{marks, shown};

use crate::constants::tabs;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, ENABLED,
};

pub const MSG_TAB_LABEL: &str = "Phrasing";
pub const MSG_LINE_LABEL: &str = "Line";
pub const MSG_LINES_HEADING: &str = "Lines";
pub const MSG_BREATH_LABEL: &str = "Breath";
pub const MSG_RISE_AND_FALL_LABEL: &str = "Rise and fall";

/// The bars a line may last, a two-bar line where the Phrasing names none.
const TWO_BARS: i64 = 2;
const FOUR_BARS: i64 = 4;
const LINE_LENGTHS: [i64; 3] = [1, TWO_BARS, FOUR_BARS];

/// The breath a Phrasing starts with, an eighth note; and the breaths there are, in whole notes, the first none.
const STARTING_BREATH: Rational = Rational::from_lowest_terms(1, 8);
static BREATHS: [Rational; 7] = [
    Rational::ZERO,
    Rational::from_lowest_terms(1, 64),
    Rational::from_lowest_terms(1, 32),
    Rational::from_lowest_terms(1, 16),
    STARTING_BREATH,
    Rational::from_lowest_terms(1, 4),
    Rational::from_lowest_terms(1, 2),
];
/// The rise and fall a Phrasing starts with, and the most there is, in velocity.
const STARTING_RISE_AND_FALL: i64 = 18;
const MAX_RISE_AND_FALL: i64 = 60;

fn breaths() -> &'static [Rational] {
    &BREATHS
}

/// The text a breath is shown as: none, or its note length.
fn breath_shown(breath: Rational) -> String {
    match breath == Rational::ZERO {
        true => marks::MSG_NONE_SHOWN.to_string(),
        false => breath.to_string(),
    }
}

/// The name a page shows a line's length by.
fn line_shown(bars: i64) -> String {
    shown::bars(Rational::whole(bars.into()))
}

/// How many bars a line lasts: one, two or four; two where left out.
pub static LINE_BARS: Setting<ListedNumberKind> = Setting::new(
    generators::LINE_BARS,
    MSG_LINE_LABEL,
    ListedNumberKind::shown_by(&LINE_LENGTHS, line_shown),
)
.defaulting_to(TWO_BARS);
/// The breath after a line, a note length.
pub static BREATH: Setting<ListedRationalKind> = Setting::new(
    generators::BREATH,
    MSG_BREATH_LABEL,
    ListedRationalKind::shown_by(breaths, breath_shown),
)
.defaulting_to(STARTING_BREATH)
.drawn(ControlKind::GAUGE);
/// How far a line's loudness rises to its main note and falls away: how much softer its last note is, in velocity.
pub static RISE_AND_FALL: Setting<WholeKind> = Setting::new(
    generators::RISE_AND_FALL,
    MSG_RISE_AND_FALL_LABEL,
    WholeKind::between(0, MAX_RISE_AND_FALL),
)
.defaulting_to(STARTING_RISE_AND_FALL)
.drawn(ControlKind::GAUGE);

/// A Phrasing's settings in its file's order, its page showing all but Enabled under its lines' heading.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let shown = vec![
        ObjectSetting::of(&LINE_BARS),
        ObjectSetting::of(&BREATH),
        ObjectSetting::of(&RISE_AND_FALL),
    ];
    let placed = shown.iter().map(ObjectSetting::id).collect();
    let mut entries = vec![enabled_entry()];
    entries.extend(shown);
    let tab = SettingsTab::new(tabs::PHRASING, vec![(MSG_LINES_HEADING, placed)]);
    ObjectLayout::filed(entries).with_tab(tab.with_switch(&ENABLED))
}
