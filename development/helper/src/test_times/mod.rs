// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The time each test takes, by the clock and of the processor: recorded as the commit check runs it, and shown over
//! the days recorded.

mod recorded;
mod recording;
mod showing;

pub(crate) use self::recording::time_test;
pub(crate) use self::showing::show_times;
