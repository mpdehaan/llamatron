// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numbers a sample's targets take, one after another, so that no two of one description share one.

use llamatron_ux::window::targets::TargetId;

/// The last number given.
#[derive(Default)]
pub struct Targets {
    given: u32,
}

impl Targets {
    /// The next number.
    pub fn next_target(&mut self) -> TargetId {
        self.given += 1;
        TargetId(self.given)
    }
}
