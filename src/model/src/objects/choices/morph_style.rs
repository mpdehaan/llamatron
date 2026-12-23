// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a clip's morph sweeps in from.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::file::constants::file_format::MorphStyleWords;

/// Where a clip's morph sweeps in from, in the order its picker lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphStyle {
    Left,
    /// From the middle out.
    Middle,
    Right,
}

impl ClosedSet for MorphStyle {
    const ALL: &'static [MorphStyle] = &[MorphStyle::Left, MorphStyle::Middle, MorphStyle::Right];
    const WORDS: &'static [&'static str] =
        &[MorphStyleWords::LEFT, MorphStyleWords::MIDDLE, MorphStyleWords::RIGHT];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}
