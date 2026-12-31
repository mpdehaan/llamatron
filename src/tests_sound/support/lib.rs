// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every test of a sound shares: the built-in sounds made as data and played, the settings tried of each, and a
//! test made for each item of a list.

#![expect(clippy::expect_used, reason = "a failure here is the test's report")]

pub mod constants;
pub mod item_test;
pub mod played_instrument;
pub mod sounds;
pub mod synth_playing;
pub mod tried_settings;
