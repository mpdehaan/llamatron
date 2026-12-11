// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the foot of the window, for the events that matter (a refusal, a file chosen or dropped, an
//! export's progress), with the page's own buttons beside them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::BarButton;

/// The info bar's text, empty when there is nothing to tell, a refusal lit briefly, until the next input; the name of
/// the view the page is in, where it has more than one, written before its buttons; and the buttons of the page shown.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct InfoBarDescription {
    pub text: String,
    pub is_refusal: bool,
    pub view: Option<String>,
    pub buttons: Vec<BarButton>,
}
