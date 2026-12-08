// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When an edit made while a song plays is heard.

use llamatron_names::file_format;
use llamatron_strings::labels;

use crate::objects::named_choice::NamedChoice;

/// When an edit made while a song plays is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveResponsiveness {
    NextBar,
    ClipRestart,
    Asap,
}

impl NamedChoice for LiveResponsiveness {
    fn every() -> &'static [LiveResponsiveness] {
        &[
            LiveResponsiveness::NextBar,
            LiveResponsiveness::ClipRestart,
            LiveResponsiveness::Asap,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            LiveResponsiveness::NextBar => file_format::LiveResponsiveness::NEXT_BAR,
            LiveResponsiveness::ClipRestart => file_format::LiveResponsiveness::CLIP_RESTART,
            LiveResponsiveness::Asap => file_format::LiveResponsiveness::ASAP,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            LiveResponsiveness::NextBar => labels::MSG_NEXT_BAR_RESPONSE,
            LiveResponsiveness::ClipRestart => labels::MSG_CLIP_RESTART_RESPONSE,
            LiveResponsiveness::Asap => labels::MSG_ASAP_RESPONSE,
        }
    }
}
