// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl's mixer: the summing op-amp, which passes the levels' sum as it is until it nears a rail, then bends it softly
//! into it, its lower rail about 30% nearer than its upper, as a 1970s op-amp's output swings unevenly, so that loud
//! levels gain grit before the filter, even harmonics among it (3726 A; a review of an original: "the mixer distorts at
//! high signal levels").
// Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic (DAFx 2016) of what the rails take away alone, so
// that a sum inside the knees passes sample for sample; our own model and implementation.

use crate::dsp::saturation::{log_cosh, AntialiasedCurve, SaturationCurve};
use crate::dsp::HALF;

/// The rails, in the waves' units, a wave's swing of one about 5 V: about 13 V on the upper side and 30% nearer on the
/// lower; and where the bend into each begins, as a share of it, so that two saws at their starting levels pass
/// untouched and two at full bend on the lower side.
const UPPER_RAIL: f64 = 2.6;
const LOWER_RAIL: f64 = 1.82;
const KNEE_SHARE: f64 = 0.8;

/// The side of the rails a sum stands on: where its bend begins, and the room from there to its rail.
#[inline]
fn side(sum: f64) -> (f64, f64) {
    let rail = if sum >= 0.0 { UPPER_RAIL } else { LOWER_RAIL };
    (KNEE_SHARE * rail, (1.0 - KNEE_SHARE) * rail)
}

/// What the rails take away from a sum: none inside its knee, past it the sum less its bend, a tanh into the rail.
fn taken(sum: f64) -> f64 {
    let (knee, room) = side(sum);
    let past = sum.abs() - knee;
    if past <= 0.0 {
        return 0.0;
    }
    let bent = knee + room * (past / room).tanh();
    (bent - sum.abs()) * sum.signum()
}

/// The antiderivative of what the rails take away, from none: knee · past + room² · ln cosh(past / room) less the
/// square's half from the knee, on either side, since what is taken is odd on each.
fn taken_area(sum: f64) -> f64 {
    let (knee, room) = side(sum);
    let past = sum.abs() - knee;
    if past <= 0.0 {
        return 0.0;
    }
    knee * past + room * room * log_cosh(past / room) - HALF * (sum * sum - knee * knee)
}

static RAILS: SaturationCurve = SaturationCurve { value: taken, antiderivative: taken_area };

/// The summing op-amp of a voice: the last sum, from which each sample's take is averaged.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrowlMixer {
    rails: AntialiasedCurve,
}

impl GrowlMixer {
    /// The sum as the op-amp passes it.
    #[inline]
    pub(crate) fn process(&mut self, sum: f64) -> f64 {
        sum + self.rails.process(&RAILS, sum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rails take nothing inside the knees, and what they take is the difference of its antiderivative: across a
    /// span on either side, the average of what is taken, summed at many points, is the area's difference over it.
    #[test]
    fn what_the_rails_take_is_the_rate_of_its_area() {
        let (inside, points, within) = (1.4, 4000, 1e-6);
        let (upper_span, lower_span) = ((1.0, 4.0), (-1.0, -3.0));
        assert_eq!(taken(inside), 0.0);
        assert_eq!(taken(-inside), 0.0);
        for (from, to) in [upper_span, lower_span] {
            let width = (to - from) / points as f64;
            let summed: f64 =
                (0..points).map(|point| taken(from + (point as f64 + HALF) * width) * width).sum();
            let area = taken_area(to) - taken_area(from);
            assert!((summed - area).abs() < within, "{from} to {to}: {summed} against {area}");
        }
    }

    /// The lower rail is nearer: a sum of 2 passes on the upper side further than on the lower.
    #[test]
    fn the_lower_rail_is_nearer() {
        let sum = 2.0;
        let (upper, lower) = (sum + taken(sum), -(-sum + taken(-sum)));
        assert!(upper > lower, "{upper} against {lower}");
    }
}
