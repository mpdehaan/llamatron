// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names more than a quarter of the tracker's files use, which a file takes whole with `use crate::prelude::*`
//! (RU12): the app, the drawn text, and the strings' templates and their fills.

pub(crate) use llamatron_session::drawing::text::Text;
pub(crate) use llamatron_strings::text::fill;
pub(crate) use llamatron_strings::{labels, marks, named};

pub(crate) use crate::page_core::app::App;
