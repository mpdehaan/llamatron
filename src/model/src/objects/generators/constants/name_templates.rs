// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The templates of the names the timing generator's settings take, each filled by name.

/// The pieces of the names the render makes often, joined without a template so that making one costs no parsing.
const TIMING_STEPS_END: &str = "_steps";
const TIMING_STEP_END: &str = "_step";
const TIMING_AMOUNT_END: &str = "_amount";
/// A timing generator's steps, one step and amount, by its part, such as swing_steps.
pub(crate) fn timing_part_steps(part: &str) -> String {
    [part, TIMING_STEPS_END].concat()
}
pub(crate) fn timing_part_step(part: &str) -> String {
    [part, TIMING_STEP_END].concat()
}
pub(crate) fn timing_part_amount(part: &str) -> String {
    [part, TIMING_AMOUNT_END].concat()
}
