// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The filters after the speaker that make the tone controls plainly heard. A control moves its part of the circuit too,
//! but that part gives it a few decibels, and the output tubes, which limit a loud sound to the same level whatever
//! arrives, take most of them away again. Each filter adds what is missing in its control's own region, where nothing
//! after it bends, and passes the sound unchanged with its control in the middle.

use super::controls::{points_around, Control, GlidingControls};
use crate::dsp::Biquad;

/// How many places of a control, evenly from 0 to 100, its decibels are given at.
const PLACES: usize = 5;
/// How many controls have a filter.
pub(super) const TONE_FILTERS: usize = 4;

/// What part of the sound a filter turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ToneRegion {
    /// What is under a corner.
    Under { hertz: f64 },
    /// What is around a center, and how narrow it is.
    Around { hertz: f64, quality: f64 },
    /// What is over a corner.
    Over { hertz: f64 },
}

/// A control's filter: its region, and the decibels there with the control at each place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ToneFilterParts {
    pub(super) control: Control,
    pub(super) region: ToneRegion,
    pub(super) decibels: [f64; PLACES],
}

impl ToneFilterParts {
    /// The filter with its control at a place from 0 to 1, straight between the decibels that are given.
    fn filter(&self, share: f64, rate: f64) -> Biquad {
        let (place, along) = points_around(share, PLACES);
        let (from, to) = (self.decibels[place], self.decibels[place + 1]);
        let decibels = from + (to - from) * along;
        match self.region {
            ToneRegion::Under { hertz } => Biquad::low_shelf(hertz, decibels, rate),
            ToneRegion::Around { hertz, quality } => {
                Biquad::peaking(hertz, quality, decibels, rate)
            }
            ToneRegion::Over { hertz } => Biquad::high_shelf(hertz, decibels, rate),
        }
    }
}

/// The filters of a model as they play, at the sample rate.
pub(super) struct ToneFilters {
    parts: &'static [ToneFilterParts; TONE_FILTERS],
    filters: [Biquad; TONE_FILTERS],
    rate: f64,
}

impl ToneFilters {
    pub(super) fn new(
        parts: &'static [ToneFilterParts; TONE_FILTERS],
        controls: &GlidingControls,
        rate: f64,
    ) -> ToneFilters {
        let filters = parts.map(|own| own.filter(controls.share(own.control), rate));
        ToneFilters { parts, filters, rate }
    }

    /// Moves the filters to where their controls are. What they store stays.
    pub(super) fn set_controls(&mut self, controls: &GlidingControls) {
        for (filter, parts) in self.filters.iter_mut().zip(self.parts) {
            let mut moved = parts.filter(controls.share(parts.control), self.rate);
            moved.carry(filter);
            *filter = moved;
        }
    }

    #[inline]
    pub(super) fn process(&mut self, sample: f64) -> f64 {
        self.filters.iter_mut().fold(sample, |sample, filter| filter.process(sample))
    }

    /// Flushes states too small to hear, and clears each that is not a number.
    pub(super) fn flush(&mut self) {
        self.filters.iter_mut().for_each(Biquad::flush);
    }

    /// Goes on from the states of the filters that an edit replaces.
    pub(super) fn carry(&mut self, from: &ToneFilters) {
        for (own, old) in self.filters.iter_mut().zip(&from.filters) {
            own.carry(old);
        }
    }

    /// Back to rest.
    pub(super) fn reset(&mut self) {
        self.filters.iter_mut().for_each(Biquad::reset);
    }
}
