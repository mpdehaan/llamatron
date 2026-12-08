// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The templates of the names of the engine's random seeds, each filled by name.

const DRIFT_SEED_MIDDLE: &str = "/drift/";
const STEP_ORDER_SEED_START: &str = "steps/";
/// The seed a drift draws from, by the song's seed and the drifting thing.
pub(crate) fn drift_seed(seed: &str, name: &str) -> String {
    [seed, DRIFT_SEED_MIDDLE, name].concat()
}
/// The seed a pattern's step order draws from, by the pattern.
pub(crate) fn step_order_seed(pattern: &str) -> String {
    [STEP_ORDER_SEED_START, pattern].concat()
}
