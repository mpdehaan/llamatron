// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, asked of it by an input.

/// A request to the display engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiEngineRequest {
    Quit,
}
