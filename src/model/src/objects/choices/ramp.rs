// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ramps a clip's velocity, a scene's tempo and a scene's and a pattern's fades take in and out: a ramp's keys,
//! their parts and the tab of a ramp in and a ramp out.

use llamatron_core::editing::described::{HasSettings, ObjectSetting, SettingsTab};
use llamatron_core::editing::format::{Format, Zone};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::tab_name::TabName;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks};

use crate::constants::tabs;
use crate::values::note::{MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};

/// The fewest bars a ramp takes.
const MIN_RAMP_BARS: i64 = 1;
/// The most bars a ramp takes.
const MAX_RAMP_BARS: i64 = 9999;
const RAMP_BARS: WholeKind = WholeKind::between(MIN_RAMP_BARS, MAX_RAMP_BARS);
/// A ramp of one bar is said in the singular.
static BARS_ZONES: [Zone; 2] = [
    Zone::from(MIN_RAMP_BARS, marks::MSG_RAMP_ONE_BAR_SHOWN),
    Zone::from(MIN_RAMP_BARS + 1, marks::MSG_RAMP_BARS_SHOWN),
];
/// A loudness as a percentage, a velocity's or a fade's.
pub(crate) const LOUDNESS_PERCENT: WholeKind =
    WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT);
pub(crate) const PERCENT_SHOWN: Format = Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT);

/// A tab's ramps: the ramp in and the ramp out.
pub(crate) const RAMPS_IN_A_TAB: usize = 2;
/// The headings of a tab's ramp in and ramp out.
pub(crate) const RAMP_HEADINGS: [&str; RAMPS_IN_A_TAB] =
    [labels::MSG_RAMP_IN_HEADING, labels::MSG_RAMP_OUT_HEADING];
/// The headings of a Fades tab's fade in and fade out.
const FADE_HEADINGS: [&str; RAMPS_IN_A_TAB] =
    [labels::MSG_FADE_IN_HEADING, labels::MSG_FADE_OUT_HEADING];
/// The lines under a Fades tab's settings.
static FADES_REMARKS: [&str; 1] = [labels::MSG_FADES_REMARK];

/// A ramp's three keys: the percent it starts and ends at, of a kind of its own, and the bars it takes.
pub struct RampSettings<K: ValueKind> {
    pub start: Setting<K>,
    pub end: Setting<K>,
    pub over: Setting<WholeKind>,
}

impl<K: ValueKind> RampSettings<K> {
    /// The keys of its parts, in the file's order.
    pub(crate) fn ids(&self) -> Vec<SettingId> {
        vec![self.start.id(), self.end.id(), self.over.id()]
    }

    /// The ramp's entries, in the file's order.
    pub(crate) fn entries<O: HasSettings, C>(&'static self) -> Vec<ObjectSetting<O, C>> {
        vec![
            ObjectSetting::of(&self.start),
            ObjectSetting::of(&self.end),
            ObjectSetting::of(&self.over),
        ]
    }
}

/// The bars a ramp takes.
pub(crate) const fn bars(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(name, label, RAMP_BARS)
        .error_text(errors::ERR_BAD_RAMP_BARS)
        .short(labels::MSG_OVER_RAMP_PART)
        .formatted_as(Format::zoned(&BARS_ZONES, fill::BARS))
}

/// An end of a loudness ramp, a velocity's or a fade's, as a percentage, unchanged while it is left out.
pub(crate) const fn loudness(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(name, label, LOUDNESS_PERCENT)
        .with_unset_value(UNCHANGED_PERCENT)
        .formatted_as(PERCENT_SHOWN)
}

/// A tab of a ramp in and a ramp out, each a column of its keys under its heading, below the keys above them.
pub(crate) fn ramps_tab(
    name: TabName,
    top: Vec<SettingId>,
    headings: [&'static str; RAMPS_IN_A_TAB],
    ramps: [Vec<SettingId>; RAMPS_IN_A_TAB],
) -> SettingsTab {
    let columns = headings.into_iter().map(Some).zip(ramps).collect();
    SettingsTab { name, top, columns, remarks: &[] }
}

/// The Fades tab a scene and a pattern show: a column of the fade in's keys and one of the fade out's, and what fades
/// leave alone under them.
pub(crate) fn fades_tab(fades: [Vec<SettingId>; RAMPS_IN_A_TAB]) -> SettingsTab {
    let tab = ramps_tab(tabs::FADES, Vec::new(), FADE_HEADINGS, fades);
    SettingsTab { remarks: &FADES_REMARKS, ..tab }
}
