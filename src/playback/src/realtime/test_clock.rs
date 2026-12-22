// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clock for a test to run the sender's timeline on in place of the real one: it stands still until the test moves
//! it on, so that where a play head stands, and so what a page shows while something plays, repeats exactly from run
//! to run (3917 A).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Seconds since the timeline's zero, moved on only by hand; its copies share one time, so that a test moves on every
/// sender it was given at once.
#[derive(Clone, Debug, Default)]
pub struct TestClock {
    seconds_bits: Arc<AtomicU64>,
}

impl TestClock {
    /// The seconds the clock stands at.
    pub fn seconds(&self) -> f64 {
        f64::from_bits(self.seconds_bits.load(Ordering::Relaxed))
    }

    /// Move the clock on by a time.
    pub fn advance(&self, by: Duration) {
        let seconds = self.seconds() + by.as_secs_f64();
        self.seconds_bits.store(seconds.to_bits(), Ordering::Relaxed);
    }
}
