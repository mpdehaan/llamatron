// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a test waits for what another thread does, however slowly the computer runs it.

use std::time::{Duration, Instant};

/// The longest a test waits, far longer than the slowest computer takes, so that only a fault reaches it; and how long
/// it sleeps between looks.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
const LOOK_EVERY: Duration = Duration::from_millis(1);

/// Wait until a look finds what is awaited, and hand it over; a test whose wait reaches the longest fails, saying what
/// it waited for.
pub(crate) fn wait_for<Found>(awaited: &str, look: impl Fn() -> Option<Found>) -> Found {
    let began = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(began.elapsed() < LONGEST_WAIT, "waited {LONGEST_WAIT:?} for {awaited}");
        std::thread::sleep(LOOK_EVERY);
    }
}
