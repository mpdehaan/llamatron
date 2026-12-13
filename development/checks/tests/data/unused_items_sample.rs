// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check of unused public items: each line it must report is marked flagged.

pub const UNUSED: &str = "unused"; // flagged
pub const USED: &str = "used";
pub const IN_FORMAT: &str = "named only inside a format string";
pub const IN_MACRO: u8 = 1;

pub fn unused_function() {} // flagged

pub struct UnusedItemsSample;

impl UnusedItemsSample {
    pub const UNUSED_INSIDE: u8 = 2; // flagged

    pub fn described() -> String { // flagged
        let held = vec![IN_MACRO];
        let plain = USED;
        format!("{IN_FORMAT}{plain}{held:?}")
    }
}

fn private_helper(_: UnusedItemsSample) {}

pub fn main() {
    private_helper(UnusedItemsSample);
}
