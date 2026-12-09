// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a generator starts its run over, named as a page shows it.

use llamatron_strings::labels;

use crate::file::constants::file_format::Restart;
use crate::objects::named_choice::NamedChoice;

impl NamedChoice for Restart {
    fn every() -> &'static [Restart] {
        &[Restart::EveryClip, Restart::OnNewScene, Restart::WholeSong]
    }

    fn word(self) -> &'static str {
        Restart::word(self)
    }

    fn shown_name(self) -> &'static str {
        match self {
            Restart::EveryClip => labels::MSG_EVERY_CLIP_RESTART,
            Restart::OnNewScene => labels::MSG_ON_NEW_SCENE_RESTART,
            Restart::WholeSong => labels::MSG_WHOLE_SONG_RESTART,
        }
    }
}
