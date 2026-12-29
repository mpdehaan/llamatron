// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The force that a pick's edge puts on a string as it rubs it before it lets go, rougher over a winding, so that the
//! string itself sounds it.

use std::f64::consts::PI;

use super::touches::drawn;

/// A scrape's force at full velocity and full noise, in newtons, and the share of it that the softest touch leaves.
const SCRAPE_FORCE: f64 = 0.76;
const SCRAPE_SOFTEST: f64 = 0.3;

/// A pick's scrape on a string: its low-pass in hertz, the string's share of the force, and how hard the note is played,
/// from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PickScrape {
    pub(crate) cutoff: f64,
    pub(crate) share: f64,
    pub(crate) velocity: f64,
}

/// A scrape as it goes on: the scrape, a number of its own that its chance is drawn from, how many samples it lasts and
/// how many it has left, and the states of its two low-passes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScrapeRun {
    scrape: PickScrape,
    seed: f64,
    samples: u32,
    left: u32,
    low_pass: f64,
    low_pass_again: f64,
}

impl ScrapeRun {
    /// A scrape from its start, over a number of samples, its chance drawn from a number.
    pub(crate) fn new(scrape: PickScrape, samples: u32, seed: f64) -> ScrapeRun {
        ScrapeRun { scrape, seed, samples, left: samples, low_pass: 0.0, low_pass_again: 0.0 }
    }

    /// Its force on the string for the next sample, in newtons, as loud as a share of full noise; none once it is over.
    pub(crate) fn next(&mut self, loudness: f64, rate: f64) -> Option<f64> {
        if self.left == 0 {
            return None;
        }
        let place = (self.samples - self.left) as usize;
        let along = place as f64 / f64::from(self.samples);
        self.left -= 1;
        let PickScrape { cutoff, share, velocity } = self.scrape;
        let step = 1.0 - (-2.0 * PI * cutoff / rate).exp();
        self.low_pass += (drawn(self.seed, place) - self.low_pass) * step;
        self.low_pass_again += (self.low_pass - self.low_pass_again) * step;
        let touch = SCRAPE_SOFTEST + (1.0 - SCRAPE_SOFTEST) * velocity;
        Some(SCRAPE_FORCE * share * touch * along * self.low_pass_again * loudness)
    }
}
