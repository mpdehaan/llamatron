// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How strongly a listener feels one chord move to the next, as a share from 0 to 1, so that a hook's long note can
//! be placed where the chords move most: home from V the most, no change the least (HOOKS, "The Hook and Its
//! Chorus"). These are starting values, to be corrected by listening.

use crate::numeral::{Numeral, FLAT_VII, I, IV, V, VI};

const INTO_HOME_FROM_V: f64 = 1.0;
const INTO_HOME_FROM_IV_OR_FLAT_VII: f64 = 0.9;
const HOME_TO_IV: f64 = 0.7;
const INTO_VI_FROM_V: f64 = 0.6;
const ANY_OTHER_CHANGE: f64 = 0.4;
const NO_CHANGE: f64 = 0.2;

/// The pull of the change from one chord to the next.
pub fn pull_of(from: Numeral, to: Numeral) -> f64 {
    if from == to {
        return NO_CHANGE;
    }
    if to == I && from == V {
        return INTO_HOME_FROM_V;
    }
    if to == I && (from == IV || from == FLAT_VII) {
        return INTO_HOME_FROM_IV_OR_FLAT_VII;
    }
    if from == I && to == IV {
        return HOME_TO_IV;
    }
    if from == V && to == VI {
        return INTO_VI_FROM_V;
    }
    ANY_OTHER_CHANGE
}
