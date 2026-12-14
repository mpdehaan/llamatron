// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the foot of the window, for the events that matter (a refusal, a file chosen or dropped, an
//! export's progress), and at its right the buttons that act on what the keys are on, such as Delete.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;

/// The info bar's text, empty when there is nothing to tell, a refusal lit briefly, until the next input; and its
/// buttons.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct UiInfoBarDescription {
    pub text: String,
    pub is_refusal: bool,
    pub buttons: Vec<UiBarButton>,
}

impl UiInfoBarDescription {
    /// A text told, unlit.
    pub fn new(text: String) -> UiInfoBarDescription {
        UiInfoBarDescription { text, ..UiInfoBarDescription::default() }
    }

    /// A refusal, lit.
    pub fn from_refusal(text: String) -> UiInfoBarDescription {
        UiInfoBarDescription { text, is_refusal: true, buttons: Vec::new() }
    }
}
