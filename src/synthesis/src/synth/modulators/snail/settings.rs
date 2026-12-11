// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail's settings as an object: its Slow and Slower weightings, each lane's speed, and its slot's On switch.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{CIRCUIT_COUNT, LANES, SLOW, SLOWER, WEIGHTED_COUNT};
use crate::constants::spec;
use crate::settings::{part_data, Flag, Whole, Written};
use crate::synth::modulators::{slot_tab, ON};

/// A Snail's settings as its sound reads them: its weightings, each a share from -1 to 1, and about how long a trip of
/// each lane takes, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledSnail {
    pub weightings: [f64; WEIGHTED_COUNT],
    pub trips: [Option<f64>; CIRCUIT_COUNT],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnailModulator {
    slow: Whole,
    slower: Whole,
    speeds: [Whole; CIRCUIT_COUNT],
    on: Flag,
}

/// Each lane's place among the Snail's: Slow, Slower and Slowest.
const SLOW_LANE: usize = 0;
const SLOWER_LANE: usize = 1;
const SLOWEST_LANE: usize = 2;

impl SnailModulator {
    /// How far Slow is weighted against Slower, in percent either way.
    pub fn slow(&self) -> i64 {
        self.slow.played()
    }

    pub fn set_slow(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.slow.set(percent)
    }

    /// How far Slower is weighted against Slowest, in percent either way.
    pub fn slower(&self) -> i64 {
        self.slower.played()
    }

    pub fn set_slower(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.slower.set(percent)
    }

    /// A lane's speed, in its own unit: Slow's in seconds, Slower's in tenths of a minute, Slowest's in minutes; 0 for
    /// a lane past the Snail's.
    pub fn speed(&self, lane: usize) -> i64 {
        self.speeds.get(lane).map_or(0, Whole::played)
    }

    pub fn set_speed(&mut self, lane: usize, speed: Option<i64>) -> Result<(), Refusal> {
        match self.speeds.get_mut(lane) {
            Some(held) => held.set(speed),
            None => Ok(()),
        }
    }

    /// Whether its slot is on.
    pub fn on(&self) -> bool {
        self.on.played()
    }

    pub fn set_on(&mut self, on: Option<bool>) {
        self.on.set(on);
    }

    /// Its settings as its sound reads them.
    pub fn settings(&self) -> CompiledSnail {
        let weighting = |held: &Whole| held.as_read().clamp(-1.0, 1.0);
        CompiledSnail {
            weightings: [weighting(&self.slow), weighting(&self.slower)],
            trips: std::array::from_fn(|lane| Some(self.speeds[lane].as_read() * LANES[lane].1)),
        }
    }
}

impl SavedObject for SnailModulator {
    fn from_data(data: &Data) -> SnailModulator {
        SnailModulator {
            slow: Whole::read(&SLOW, data),
            slower: Whole::read(&SLOWER, data),
            speeds: LANES.map(|(setting, _)| Whole::read(setting, data)),
            on: Flag::read(&ON, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.slow.write(&mut written);
        self.slower.write(&mut written);
        for speed in self.speeds {
            speed.write(&mut written);
        }
        self.on.write(&mut written);
        part_data(spec::SNAIL, written)
    }

    fn tabs(&self) -> Vec<Tab<SnailModulator, ()>> {
        let [slow_speed, slower_speed, slowest_speed] = self.speeds;
        slot_tab(vec![
            self.slow.row(|o: &SnailModulator| &o.slow, |o, v| o.set_slow(v)),
            self.slower.row(|o: &SnailModulator| &o.slower, |o, v| o.set_slower(v)),
            slow_speed
                .row(|o: &SnailModulator| &o.speeds[SLOW_LANE], |o, v| o.set_speed(SLOW_LANE, v)),
            slower_speed.row(
                |o: &SnailModulator| &o.speeds[SLOWER_LANE],
                |o, v| o.set_speed(SLOWER_LANE, v),
            ),
            slowest_speed.row(
                |o: &SnailModulator| &o.speeds[SLOWEST_LANE],
                |o, v| o.set_speed(SLOWEST_LANE, v),
            ),
            self.on.row(|o: &SnailModulator| &o.on, |o, v| o.set_on(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_snails_settings_come_back_from_their_data_with_defaults_left_out() {
        let (leaning, quick) = (-40, 10);
        let set = part_of(
            spec::SNAIL,
            &[(spec::SLOW, Data::whole(leaning)), (spec::SLOW_SPEED, Data::whole(quick))],
        );
        a_round_trip_keeps_what_is_set::<SnailModulator>(&set);
        let starting = SnailModulator::from_data(&part_of(spec::SNAIL, &[]));
        assert_eq!(starting.to_data(), part_of(spec::SNAIL, &[]));
    }

    #[test]
    fn a_snails_lanes_trip_in_their_own_units() {
        let snail = SnailModulator::from_data(&part_of(spec::SNAIL, &[]));
        let trips = snail.settings().trips;
        let (thirty_seconds, five_minutes, thirty_minutes) = (30.0, 300.0, 1800.0);
        assert_eq!(trips, [Some(thirty_seconds), Some(five_minutes), Some(thirty_minutes)]);
    }
}
