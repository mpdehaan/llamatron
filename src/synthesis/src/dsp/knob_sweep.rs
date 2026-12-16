// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sweep: the value a knob from 0 to 1 sweeps from its lowest to its highest, rising by equal ratios.

/// A value a knob sweeps by equal ratios: its lowest at 0, and the ratio its highest is of its lowest at 1.
#[derive(Clone, Copy, Debug)]
pub(crate) struct KnobSweep {
    lowest: f64,
    span: f64,
}

impl KnobSweep {
    /// The sweep from its lowest to its highest.
    pub(crate) const fn from_ends(lowest: f64, highest: f64) -> KnobSweep {
        KnobSweep { lowest, span: highest / lowest }
    }

    /// The sweep from its lowest over a span, the ratio its highest is of its lowest.
    pub(crate) const fn from_span(lowest: f64, span: f64) -> KnobSweep {
        KnobSweep { lowest, span }
    }

    /// The value at a knob's place, 0 giving the lowest and 1 the highest.
    pub(crate) fn value(&self, knob: f64) -> f64 {
        self.lowest * self.span.powf(knob)
    }
}

#[cfg(test)]
mod tests {
    use super::KnobSweep;

    const LOWEST: f64 = 60.0;
    const HIGHEST: f64 = 400.0;

    #[test]
    fn a_sweep_runs_from_its_lowest_to_its_highest() {
        let sweep = KnobSweep::from_ends(LOWEST, HIGHEST);
        let tolerance = 1e-9;
        assert_eq!(sweep.value(0.0), LOWEST);
        assert!((sweep.value(1.0) - HIGHEST).abs() < tolerance);
    }

    #[test]
    fn a_sweep_rises_by_equal_ratios() {
        let sweep = KnobSweep::from_span(LOWEST, HIGHEST / LOWEST);
        let (quarter, half, three_quarters) = (0.25, 0.5, 0.75);
        let tolerance = 1e-9;
        let first = sweep.value(half) / sweep.value(quarter);
        let second = sweep.value(three_quarters) / sweep.value(half);
        assert!((first - second).abs() < tolerance);
    }
}
