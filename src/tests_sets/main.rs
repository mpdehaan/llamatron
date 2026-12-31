// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every test of this crate but those of `item_tests/`, one program, each folder of tests a module.

#![expect(clippy::expect_used, clippy::panic, reason = "a failure here is the test's report")]

mod playing;
mod reading;
mod registries;
mod synths;
