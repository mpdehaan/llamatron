// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The templates of the names of the engine's random seeds, each filled by name.

const STEP_ORDER_SEED_START: &str = "steps/";
/// The seed a pattern's step order draws from, by the pattern.
pub(crate) fn step_order_seed(pattern: &str) -> String {
    [STEP_ORDER_SEED_START, pattern].concat()
}
