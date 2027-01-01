// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level that one object's ramp in and ramp out come to at each moment of what it plays, also where the two overlap.

use std::ops::Sub;

use llamatron_math::Rational;

/// How many parts of an overlap the moment at which its ramps cross is rounded to, so that times worked out from it stay
/// small fractions.
const CROSSING_PARTS: i128 = 1_000_000;

/// A level in a measure that a ramp is straight in, such as decibels for a volume.
pub trait RampLevel: Copy + PartialOrd + Sub<Output = Self> {
    /// The level a share of the way to another.
    fn toward(self, other: Self, share: Rational) -> Self;
}

impl RampLevel for f64 {
    fn toward(self, other: f64, share: Rational) -> f64 {
        self + (other - self) * share.to_float()
    }
}

impl RampLevel for Rational {
    fn toward(self, other: Rational, share: Rational) -> Rational {
        self + (other - self) * share
    }
}

fn distance<L: RampLevel>(one: L, other: L) -> L {
    if one < other {
        other - one
    } else {
        one - other
    }
}

/// One ramp: when it begins and ends, the levels it goes from and to, and until when the last of them lasts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedRamp<L> {
    pub begins: Rational,
    pub ends: Rational,
    pub from: L,
    pub to: L,
    pub lasts_until: Rational,
}

impl<L: RampLevel> PlacedRamp<L> {
    /// The level it sets at a time; none before it begins and from when its last level lasts no longer.
    pub fn level_at(&self, time: Rational) -> Option<L> {
        let is_inside = time >= self.begins && time < self.lasts_until;
        is_inside.then(|| {
            let share = (time - self.begins) / (self.ends - self.begins);
            self.from.toward(self.to, share.min(Rational::whole(1)))
        })
    }
}

/// An object's ramp in, to the full level, and its ramp out, from it, each where there is one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedRamps<L> {
    ramp_in: Option<PlacedRamp<L>>,
    ramp_out: Option<PlacedRamp<L>>,
    full: L,
}

impl<L: RampLevel> PlacedRamps<L> {
    /// Where the two overlap with the full level between theirs, one ramp from the first level to the last replaces both:
    /// neither could reach the full level, and going from one to the other would be a jump.
    pub fn new(
        ramp_in: Option<PlacedRamp<L>>,
        ramp_out: Option<PlacedRamp<L>>,
        full: L,
    ) -> PlacedRamps<L> {
        let across = ramp_in.zip(ramp_out).filter(|(ramp_in, ramp_out)| {
            let is_full_between = (ramp_in.from < full && ramp_out.to > full)
                || (ramp_in.from > full && ramp_out.to < full);
            is_full_between && ramp_out.begins < ramp_in.ends
        });
        match across {
            Some((PlacedRamp { begins, from, .. }, ramp_out)) => PlacedRamps {
                ramp_in: Some(PlacedRamp { begins, from, ..ramp_out }),
                ramp_out: None,
                full,
            },
            None => PlacedRamps { ramp_in, ramp_out, full },
        }
    }

    pub fn is_empty(&self) -> bool {
        self.ramp_in.is_none() && self.ramp_out.is_none()
    }

    pub fn ramp_in(&self) -> Option<&PlacedRamp<L>> {
        self.ramp_in.as_ref()
    }

    pub fn ramp_out(&self) -> Option<&PlacedRamp<L>> {
        self.ramp_out.as_ref()
    }

    pub fn ramps(&self) -> impl Iterator<Item = &PlacedRamp<L>> {
        self.ramp_in.iter().chain(&self.ramp_out)
    }

    /// The level at a time; none where neither ramp sets one.
    pub fn level_at(&self, time: Rational) -> Option<L> {
        let level = |ramp: &Option<PlacedRamp<L>>| ramp.as_ref()?.level_at(time);
        self.further_level(level(&self.ramp_in), level(&self.ramp_out))
    }

    /// The level that what both ramps set at one moment comes to: the one further from the full level.
    pub fn further_level(&self, of_in: Option<L>, of_out: Option<L>) -> Option<L> {
        let (Some(one), Some(other)) = (of_in, of_out) else { return of_in.or(of_out) };
        let is_first = distance(one, self.full) > distance(other, self.full);
        Some(if is_first { one } else { other })
    }
}

impl PlacedRamps<f64> {
    /// The times at which the level turns: where a ramp begins or ends, and where the two cross.
    pub fn turning_times(&self) -> Vec<Rational> {
        let mut times: Vec<Rational> =
            self.ramps().flat_map(|ramp| [ramp.begins, ramp.ends]).collect();
        times.extend(self.crossing());
        times.sort();
        times.dedup();
        times
    }

    /// The time at which the one further from the full level changes from one ramp to the other.
    fn crossing(&self) -> Option<Rational> {
        let (ramp_in, ramp_out) = (self.ramp_in?, self.ramp_out?);
        let from = ramp_in.begins.max(ramp_out.begins);
        let to = ramp_in.ends.min(ramp_out.ends);
        if from >= to {
            return None;
        }
        let lead = |time: Rational| {
            let share = |ramp: &PlacedRamp<f64>| (time - ramp.begins) / (ramp.ends - ramp.begins);
            let level = |ramp: &PlacedRamp<f64>| ramp.from.toward(ramp.to, share(ramp));
            distance(level(&ramp_in), self.full) - distance(level(&ramp_out), self.full)
        };
        let (at_first, at_last) = (lead(from), lead(to));
        let is_crossed = at_first > 0.0 && at_last < 0.0;
        is_crossed.then(|| {
            let share = at_first / (at_first - at_last) * CROSSING_PARTS as f64;
            from + (to - from) * Rational::new(share.round() as i128, CROSSING_PARTS)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: f64 = 100.0;
    const HIGHEST: f64 = 400.0;
    const NEAREST: f64 = 1.0e-4;
    /// How many steps a play is read in.
    const STEPS: i128 = 512;
    const WHOLE: Rational = Rational::from_lowest_terms(1, 1);
    const TWO_WHOLES: Rational = Rational::from_lowest_terms(2, 1);
    const THREE_QUARTERS: Rational = Rational::from_lowest_terms(3, 4);
    const HALF: Rational = Rational::from_lowest_terms(1, 2);
    const QUARTER: Rational = Rational::from_lowest_terms(1, 4);
    const FIFTH: Rational = Rational::from_lowest_terms(1, 5);
    const EIGHTH: Rational = Rational::from_lowest_terms(1, 8);
    const SIXTEENTH: Rational = Rational::from_lowest_terms(1, 16);
    /// The levels at the ends of a play and the lengths of its ramps that are tried in every combination.
    const LEVELS: [f64; 5] = [0.0, 25.0, 75.0, FULL, HIGHEST];
    const OVERS: [Rational; 6] = [SIXTEENTH, QUARTER, HALF, THREE_QUARTERS, WHOLE, TWO_WHOLES];

    /// Two ramps in a play that lasts a whole note: the levels at its ends, how long each ramp takes, the level that
    /// they come to at some times, and a time at which it turns.
    struct OverlapCase {
        name: &'static str,
        levels: (f64, f64),
        overs: (Rational, Rational),
        line: &'static [(Rational, f64)],
        turn: Rational,
    }

    const OVERLAPS: &[OverlapCase] = &[
        OverlapCase {
            name: "no overlap",
            levels: (0.0, 0.0),
            overs: (QUARTER, QUARTER),
            line: &[(Rational::ZERO, 0.0), (HALF, FULL), (WHOLE, 0.0)],
            turn: QUARTER,
        },
        OverlapCase {
            name: "one in the other",
            levels: (75.0, 0.0),
            overs: (QUARTER, WHOLE),
            line: &[(Rational::ZERO, 75.0), (EIGHTH, 87.5), (HALF, 50.0), (WHOLE, 0.0)],
            turn: EIGHTH,
        },
        OverlapCase {
            name: "one longer than the play",
            levels: (0.0, 0.0),
            overs: (HALF, TWO_WHOLES),
            line: &[(Rational::ZERO, 0.0), (FIFTH, 40.0), (WHOLE, 0.0)],
            turn: FIFTH,
        },
        OverlapCase {
            name: "both longer than the play",
            levels: (0.0, 0.0),
            overs: (TWO_WHOLES, TWO_WHOLES),
            line: &[(Rational::ZERO, 0.0), (HALF, 25.0), (WHOLE, 0.0)],
            turn: HALF,
        },
        OverlapCase {
            name: "over the full level",
            levels: (200.0, 200.0),
            overs: (WHOLE, WHOLE),
            line: &[(Rational::ZERO, 200.0), (HALF, 150.0), (WHOLE, 200.0)],
            turn: HALF,
        },
        OverlapCase {
            name: "from under to over the full level",
            levels: (50.0, 200.0),
            overs: (THREE_QUARTERS, THREE_QUARTERS),
            line: &[(Rational::ZERO, 50.0), (HALF, 125.0), (WHOLE, 200.0)],
            turn: WHOLE,
        },
    ];

    /// A ramp in and a ramp out over some lengths of the play, from the levels at its ends.
    fn placed(levels: (f64, f64), overs: (Rational, Rational)) -> PlacedRamps<f64> {
        let ramp_in = PlacedRamp {
            begins: Rational::ZERO,
            ends: overs.0,
            from: levels.0,
            to: FULL,
            lasts_until: overs.0,
        };
        let ramp_out = PlacedRamp {
            begins: WHOLE - overs.1,
            ends: WHOLE,
            from: FULL,
            to: levels.1,
            lasts_until: TWO_WHOLES,
        };
        PlacedRamps::new(Some(ramp_in), Some(ramp_out), FULL)
    }

    /// Two ramps that do not meet leave the full level between them; of two that overlap the level further from the full
    /// one counts, so that they come to a point where they cross, also where one is longer than the play; and a ramp from
    /// under the full level to one over it is one line.
    #[test]
    fn ramps_that_overlap_come_to_a_point_or_to_one_line() {
        for OverlapCase { name, levels, overs, line, turn } in OVERLAPS {
            let ramps = placed(*levels, *overs);
            for (time, level) in *line {
                let found = ramps.level_at(*time).unwrap_or(FULL);
                assert!((found - level).abs() < NEAREST, "{name} at {time:?}: {found}");
            }
            let times = ramps.turning_times();
            let is_turn =
                |time: &Rational| (time.to_float() - turn.to_float()).abs() < 1.0 / STEPS as f64;
            assert!(times.iter().any(is_turn), "{name} turns at {times:?}");
        }
    }

    /// Whatever two ramps start from, end at and last, the level never jumps and never stays at the foot.
    #[test]
    fn no_ramps_make_the_level_jump_or_stay_at_the_foot() {
        let pairs_of_levels = LEVELS.iter().flat_map(|one| LEVELS.map(|other| (*one, other)));
        let pairs = pairs_of_levels.flat_map(|levels| {
            OVERS.iter().flat_map(move |one| OVERS.map(move |other| (levels, (*one, other))))
        });
        for (levels, overs) in pairs {
            let ramps = placed(levels, overs);
            let level = |step: i128| ramps.level_at(Rational::new(step, STEPS)).unwrap_or(FULL);
            let shortest = overs.0.min(overs.1).min(WHOLE).to_float();
            let most = HIGHEST / shortest / STEPS as f64 + NEAREST;
            for step in 0..STEPS {
                let (one, next) = (level(step), level(step + 1));
                let case = (levels, overs, step);
                assert!((one - next).abs() <= most, "a jump: {case:?}");
                assert!(one > 0.0 || next > 0.0, "flat at the foot: {case:?}");
            }
        }
    }
}
