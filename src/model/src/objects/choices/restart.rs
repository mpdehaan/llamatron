// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a generator starts its run over, named as a page shows it.

use llamatron_strings::labels;

use crate::file::constants::file_format::GeneratorRestart;
use crate::objects::named_choice::NamedChoice;

impl NamedChoice for GeneratorRestart {
    fn every() -> &'static [GeneratorRestart] {
        &[GeneratorRestart::EveryClip, GeneratorRestart::OnNewScene, GeneratorRestart::WholeSong]
    }

    fn word(self) -> &'static str {
        GeneratorRestart::word(self)
    }

    fn shown_name(self) -> &'static str {
        match self {
            GeneratorRestart::EveryClip => labels::MSG_EVERY_CLIP_RESTART,
            GeneratorRestart::OnNewScene => labels::MSG_ON_NEW_SCENE_RESTART,
            GeneratorRestart::WholeSong => labels::MSG_WHOLE_SONG_RESTART,
        }
    }
}
