// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When an edit made while a song plays is heard.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::LiveResponsivenessWords;

/// When an edit made while a song plays is heard: at the next bar, when its clip starts again, or at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveResponsiveness {
    NextBar,
    ClipRestart,
    Asap,
}

impl ClosedSet for LiveResponsiveness {
    const ALL: &'static [LiveResponsiveness] =
        &[LiveResponsiveness::NextBar, LiveResponsiveness::ClipRestart, LiveResponsiveness::Asap];
    const WORDS: &'static [&'static str] = &[
        LiveResponsivenessWords::NEXT_BAR,
        LiveResponsivenessWords::CLIP_RESTART,
        LiveResponsivenessWords::ASAP,
    ];
}

/// Each responsiveness's word and the name a page shows it by.
pub(crate) static LIVE_RESPONSIVENESS_NAMES: &[(&str, &str)] = &[
    (LiveResponsivenessWords::NEXT_BAR, labels::MSG_NEXT_BAR_RESPONSE),
    (LiveResponsivenessWords::CLIP_RESTART, labels::MSG_CLIP_RESTART_RESPONSE),
    (LiveResponsivenessWords::ASAP, labels::MSG_ASAP_RESPONSE),
];
