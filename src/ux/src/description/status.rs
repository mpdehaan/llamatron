// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The status the top bar's stripe shows, for the events that matter (a refusal, a file chosen or dropped, an
//! export's progress).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The status's text, empty when there is nothing to tell, a refusal lit briefly, until the next input.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct UiStatus {
    pub text: String,
    pub is_refusal: bool,
}

impl UiStatus {
    /// A text told, unlit.
    pub fn new(text: String) -> UiStatus {
        UiStatus { text, ..UiStatus::default() }
    }

    /// A refusal, lit.
    pub fn from_refusal(text: String) -> UiStatus {
        UiStatus { text, is_refusal: true }
    }
}
