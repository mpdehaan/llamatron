// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail's settings as an object: its Slow and Slower weightings, each lane's speed, and its slot's On switch.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use super::{
    CIRCUIT_COUNT, LANES, SLOW, SLOWER, SLOWER_SPEED, SLOWEST_SPEED, SLOW_SPEED, WEIGHTED_COUNT,
};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::modulators::{slot_layout, ON};

/// A Snail's settings as its sound reads them: its weightings, each a share from -1 to 1, and about how long a trip of
/// each lane takes, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CompiledSnail {
    pub(crate) weightings: [f64; WEIGHTED_COUNT],
    pub(crate) trips: [Option<f64>; CIRCUIT_COUNT],
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SnailModulator {
    settings: Settings,
}

impl SnailModulator {
    /// Its settings as its sound reads them.
    pub(crate) fn compiled(&self) -> CompiledSnail {
        let weighting = |percent: i64| share(percent).clamp(-1.0, 1.0);
        CompiledSnail {
            weightings: [weighting(self.get(&SLOW)), weighting(self.get(&SLOWER))],
            trips: LANES.map(|(speed, unit_seconds)| Some(self.get(speed) as f64 * unit_seconds)),
        }
    }
}

impl HasSettings for SnailModulator {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for SnailModulator {
    fn of(settings: Settings) -> SnailModulator {
        SnailModulator { settings }
    }

    fn layout() -> ObjectLayout<SnailModulator> {
        slot_layout(vec![
            ObjectSetting::of(&SLOW),
            ObjectSetting::of(&SLOWER),
            ObjectSetting::of(&SLOW_SPEED),
            ObjectSetting::of(&SLOWER_SPEED),
            ObjectSetting::of(&SLOWEST_SPEED),
            ObjectSetting::of(&ON),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::SNAIL)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::synth::testing::part_of;

    #[test]
    fn a_snails_lanes_trip_in_their_own_units() {
        let snail = SnailModulator::from_data(&part_of(spec::SNAIL, &[]));
        let trips = snail.compiled().trips;
        let (thirty_seconds, five_minutes, thirty_minutes) = (30.0, 300.0, 1800.0);
        assert_eq!(trips, [Some(thirty_seconds), Some(five_minutes), Some(thirty_minutes)]);
    }
}
