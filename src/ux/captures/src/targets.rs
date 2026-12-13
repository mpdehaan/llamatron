// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numbers a capture's targets take, one after another, so that no two of one description share one.

use llamatron_ux::window::targets::UiTargetId;

/// The last number given.
#[derive(Default)]
pub struct UiTargets {
    given: u32,
}

impl UiTargets {
    /// The next number.
    pub fn next_target(&mut self) -> UiTargetId {
        self.given += 1;
        UiTargetId(self.given)
    }
}
