// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program of the tests that check the same thing for each item of a list in the code, such as every effect, each
//! item a test of its own.

#![expect(clippy::expect_used, reason = "a failure here is the test's report")]

mod synths;

use libtest_mimic::{run, Arguments};

fn main() {
    run(&Arguments::from_args(), synths::tests()).exit();
}
