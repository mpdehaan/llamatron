// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The control a front end draws a row with: a hint, which nothing but the drawing depends on.

/// The control that suits a row: text typed in, a value chosen from a list in its order, a name picked from the set's
/// items listed by name, a number stepped or typed, a number only
/// stepped, a gauge stepped along a bar, or a switch turned on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Typed,
    Chosen,
    Picked,
    Stepped,
    StepOnly,
    Gauge,
    Toggle,
}
