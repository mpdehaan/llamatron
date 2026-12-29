// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The supply's volts under load, for the power stage and for the preamp behind it.
//!
//! The power stage's current empties the supply's capacitor, which fills again through the rectifier's resistance. The
//! preamp is fed from the same place through two filters of a resistor and a capacitor, one after the other, so that it
//! follows a loud passage slowly.

use crate::dsp::circuit::SupplyShares;
use crate::dsp::flushed;

/// The least that a supply falls to, as a share of its volts at rest, whatever is asked of it.
const LOWEST_SHARE: f64 = 0.5;

/// The values of a supply: how far it falls while the stage draws its most, as a share of its volts, and the times of
/// its capacitor and of each of the preamp's two filters, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SupplyParts {
    pub(crate) most_fall: f64,
    pub(crate) seconds: f64,
    pub(crate) filter_seconds: f64,
}

/// The supply as it plays, at the sample rate: how far each of its places has fallen, as shares of their volts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Supply {
    most_fall: f64,
    /// How much of the way each place goes to where it is drawn in one sample.
    step: f64,
    filter_step: f64,
    fall: f64,
    near_fall: f64,
    far_fall: f64,
}

impl Supply {
    /// The supply of the parts at a rate, at rest.
    pub(crate) fn new(parts: &SupplyParts, rate: f64) -> Supply {
        let step = |seconds: f64| 1.0 - (-1.0 / (seconds * rate)).exp();
        Supply {
            most_fall: parts.most_fall,
            step: step(parts.seconds),
            filter_step: step(parts.filter_seconds),
            fall: 0.0,
            near_fall: 0.0,
            far_fall: 0.0,
        }
    }

    /// One sample, the power stage drawing a share of its most current over what it draws at rest.
    #[inline]
    pub(crate) fn advance(&mut self, drawn: f64) {
        self.fall = flushed(self.fall + (self.most_fall * drawn - self.fall) * self.step);
        self.near_fall = flushed(self.near_fall + (self.fall - self.near_fall) * self.filter_step);
        self.far_fall =
            flushed(self.far_fall + (self.near_fall - self.far_fall) * self.filter_step);
    }

    /// The power stage's volts as a share of what they are at rest.
    #[inline]
    pub(crate) fn power_share(&self) -> f64 {
        left(self.fall)
    }

    /// The preamp's volts as shares of what they are at rest.
    #[inline]
    pub(crate) fn preamp_shares(&self) -> SupplyShares {
        SupplyShares { near: left(self.near_fall), far: left(self.far_fall) }
    }

    /// Goes on from where the supply that an edit replaces has fallen to.
    pub(crate) fn carry(&mut self, from: &Supply) {
        (self.fall, self.near_fall, self.far_fall) = (from.fall, from.near_fall, from.far_fall);
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        (self.fall, self.near_fall, self.far_fall) = (0.0, 0.0, 0.0);
    }
}

/// What a fall leaves, as a share.
#[inline]
fn left(fall: f64) -> f64 {
    (1.0 - fall).max(LOWEST_SHARE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, SECOND, TENTH_SECOND};

    /// The supply falls with a loud passage and comes back: at its most current it falls by its parts' share within a
    /// tenth of a second, the preamp's far behind it, and half a second after the passage it is back within a
    /// hundredth of its fall, the preamp still on its way.
    #[test]
    fn the_supply_falls_under_load_and_comes_back() {
        let (most_fall, seconds, filter_seconds) = (0.06, 0.004, 0.5);
        let parts = SupplyParts { most_fall, seconds, filter_seconds };
        let mut supply = Supply::new(&parts, RATE);
        (0..TENTH_SECOND).for_each(|_| supply.advance(1.0));
        let (near, fallen, least_near) = (0.0006, 0.94, 0.985);
        assert!((supply.power_share() - fallen).abs() < near, "{}", supply.power_share());
        let preamp = supply.preamp_shares();
        assert!(preamp.near < 1.0 && preamp.near > least_near, "{preamp:?}");
        assert!(preamp.far > preamp.near, "{preamp:?}");
        (0..SECOND / 2).for_each(|_| supply.advance(0.0));
        assert!((supply.power_share() - 1.0).abs() < near, "{}", supply.power_share());
        assert!(supply.preamp_shares().far < 1.0);
    }
}
