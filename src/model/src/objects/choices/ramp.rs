// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ramps that a scene's and a clip's volume and velocity and a scene's tempo take in and out: a ramp's keys, the
//! switch of a ramp in and a ramp out, and the Fades tab, a box for each thing that ramps with its switch, its ramps and
//! their graph.

use llamatron_core::editing::column::{ColumnHeading, PlacedColumn, PlacedGroup};
use llamatron_core::editing::control::{ControlKind, Gauge, Growth, Strides};
use llamatron_core::editing::described::{HasSettings, ObjectSetting, SettingsTab};
use llamatron_core::editing::format::{Format, Template};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::ramp_graph::{LevelSpacing, RampGraph, RampSettingIds};
use llamatron_core::editing::setting::Setting;
use llamatron_math::constants::units::{PAIR, UNCHANGED_PERCENT};
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks};

use crate::constants::tabs;
use crate::kinds::length::LengthKind;
use crate::objects::choices::time_lengths::{over_lengths, IN_BARS};

/// The level a volume or a velocity ramps from or to, as a percentage of its own, which it never passes.
const RAMPED_LOUDNESS: WholeKind = WholeKind::between(0, UNCHANGED_PERCENT);
const DEFAULT_OVER: Rational = Rational::from_lowest_terms(1, 4);
/// A percentage as its row shows it.
pub(crate) const PERCENT_SHOWN: Format = Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT);

/// The lines under a Fades tab's settings.
static FADES_REMARKS: [&str; 1] = [labels::MSG_FADES_REMARK];

/// Which end of what an object plays a ramp is at: its start, which it ramps in from a level, or its end, which it ramps
/// out to one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RampSide {
    In,
    Out,
}

impl RampSide {
    /// The levels a ramp of a level of its own starts and ends at, the other of them the full level.
    pub fn ends<T>(self, level: T, full: T) -> (T, T) {
        match self {
            RampSide::In => (level, full),
            RampSide::Out => (full, level),
        }
    }
}

/// A ramp's two keys: the percent it starts from, of a ramp in, or ends at, of a ramp out, of a kind of its own; and how
/// long it takes. Its other end is the full level.
pub struct RampSettings<K: ValueKind> {
    pub side: RampSide,
    pub level: Setting<K>,
    pub over: Setting<LengthKind>,
}

impl<K: ValueKind> RampSettings<K> {
    /// The keys of its parts.
    fn ids(&self) -> RampSettingIds {
        RampSettingIds { level: self.level.id(), over: self.over.id() }
    }

    /// Its settings in a box of a Fades tab, under its side.
    fn placed(&self) -> PlacedGroup {
        let heading = match self.side {
            RampSide::In => labels::MSG_RAMP_IN_HEADING,
            RampSide::Out => labels::MSG_RAMP_OUT_HEADING,
        };
        PlacedGroup { heading: Some(heading), settings: vec![self.level.id(), self.over.id()] }
    }

    /// The ramp's entries, in the file's order.
    fn entries<O: HasSettings, C>(&'static self) -> Vec<ObjectSetting<O, C>> {
        vec![ObjectSetting::of(&self.level), self.over_entry()]
    }

    /// The entry of how long the ramp takes, stepping through the lengths around the one it has.
    pub(crate) fn over_entry<O: HasSettings, C>(&'static self) -> ObjectSetting<O, C> {
        ObjectSetting::of(&self.over).offering_around(over_lengths)
    }
}

/// One thing's ramps in and out, and the switch without which neither plays, labeled with what ramps.
pub struct RampPair<K: ValueKind> {
    pub switch: Setting<FlagKind>,
    pub ramp_in: RampSettings<K>,
    pub ramp_out: RampSettings<K>,
}

impl<K: ValueKind> RampPair<K> {
    /// The ramps in and out that an object plays, each None while its switch is off.
    pub fn switched_on<O: HasSettings>(&self, object: &O) -> [Option<&RampSettings<K>>; PAIR] {
        [&self.ramp_in, &self.ramp_out].map(|ramp| object.get(&self.switch).then_some(ramp))
    }

    /// The entries of the switch and of both ramps, in the file's order.
    pub(crate) fn entries<O: HasSettings, C>(&'static self) -> Vec<ObjectSetting<O, C>> {
        let mut entries = vec![ObjectSetting::of(&self.switch)];
        entries.extend(self.ramp_in.entries());
        entries.extend(self.ramp_out.entries());
        entries
    }

    /// Their box of a Fades tab, the switch in its heading: the ramp in over the ramp out, and the graph of both beside
    /// them.
    pub(crate) fn placed(&'static self, levels: RampLevels) -> PlacedColumn {
        let RampLevels { spacing, measured_as } = levels;
        let (ramp_in, ramp_out) = (self.ramp_in.ids(), self.ramp_out.ids());
        let heading = ColumnHeading::Own(self.switch.label().to_string());
        let column = PlacedColumn {
            groups: vec![self.ramp_in.placed(), self.ramp_out.placed()],
            graph: Some(RampGraph { ramp_in, ramp_out, spacing, measured_as }),
            ..PlacedColumn::new(heading, Vec::new())
        };
        column.with_switch(&self.switch)
    }
}

/// How long a ramp takes: a length in bars, drawn as a gauge.
pub(crate) const fn ramp_over(name: &'static str, label: &'static str) -> Setting<LengthKind> {
    Setting::new(name, label, IN_BARS)
        .defaulting_to(DEFAULT_OVER)
        .short(labels::MSG_OVER_RAMP_PART)
        .drawn(ControlKind::Gauge(Gauge { growth: Growth::Logarithmic, strides: Strides::ONES }))
}

/// The level of a volume's or a velocity's ramp, unchanged while it is left out.
pub(crate) const fn loudness(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(name, label, RAMPED_LOUDNESS)
        .with_unset_value(UNCHANGED_PERCENT)
        .formatted_as(PERCENT_SHOWN)
}

/// How a box's graph draws the levels of its ramps: how far apart they are, and the text its settings' measure is filled
/// into in place of their values, where it is.
#[derive(Clone, Copy)]
pub(crate) struct RampLevels {
    pub(crate) spacing: LevelSpacing,
    pub(crate) measured_as: Option<Template>,
}

/// The Fades tab of some boxes, one under the other, and what a fade of the volume does not reach under them.
pub(crate) fn fades_tab(boxes: Vec<PlacedColumn>) -> SettingsTab {
    let column_groups = boxes.into_iter().map(|placed| vec![placed]).collect();
    SettingsTab {
        column_groups,
        remarks: &FADES_REMARKS,
        ..SettingsTab::new(tabs::FADES, Vec::new())
    }
}
