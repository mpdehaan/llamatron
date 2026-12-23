// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a pattern's fade plays in a clip: once, or each time the pattern plays.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::FadeWords;

/// When a pattern's fade plays: the fade in over the first time the pattern plays in a clip and the fade out over the
/// last, or both over every time it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FadeApply {
    Once,
    EachTime,
}

impl ClosedSet for FadeApply {
    const ALL: &'static [FadeApply] = &[FadeApply::Once, FadeApply::EachTime];
    const WORDS: &'static [&'static str] = &[FadeWords::ONCE, FadeWords::EACH_TIME];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// Each choice's word and the name a page shows it by.
pub(crate) static FADE_APPLY_NAMES: &[(&str, &str)] = &[
    (FadeWords::ONCE, labels::MSG_ONCE_FADE_APPLY),
    (FadeWords::EACH_TIME, labels::MSG_EACH_TIME_FADE_APPLY),
];
