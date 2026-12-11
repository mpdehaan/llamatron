// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subwindow: a frame over the page, one at a time.

use serde::Serialize;
use ts_rs::TS;

use crate::description::page::PageDescription;

/// Whether a subwindow is open, and if so its title and what its frame holds, in one of the looks.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "state")]
pub enum SubwindowDescription {
    Closed,
    Open { title: String, look: Box<PageDescription> },
}
