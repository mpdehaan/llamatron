// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a generator starts its run over, a closed set, and the name a page shows each by.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::{ClosedSet, DescribedSet};
use llamatron_strings::labels;

use crate::file::constants::file_format::GeneratorRestart;

impl ClosedSet for GeneratorRestart {
    const ALL: &'static [GeneratorRestart] = &GeneratorRestart::ALL;
    const WORDS: &'static [&'static str] = &[
        GeneratorRestart::EveryClip.word(),
        GeneratorRestart::OnNewScene.word(),
        GeneratorRestart::WholeSong.word(),
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl DescribedSet for GeneratorRestart {
    fn description(self) -> &'static str {
        match self {
            GeneratorRestart::EveryClip => labels::MSG_EVERY_CLIP_RESTART_SAID,
            GeneratorRestart::OnNewScene => labels::MSG_ON_NEW_SCENE_RESTART_SAID,
            GeneratorRestart::WholeSong => labels::MSG_WHOLE_SONG_RESTART_SAID,
        }
    }
}

/// Each Restart's word and the name a page shows it by.
pub(crate) static GENERATOR_RESTART_NAMES: &[(&str, &str)] = &[
    (GeneratorRestart::EveryClip.word(), labels::MSG_EVERY_CLIP_RESTART),
    (GeneratorRestart::OnNewScene.word(), labels::MSG_ON_NEW_SCENE_RESTART),
    (GeneratorRestart::WholeSong.word(), labels::MSG_WHOLE_SONG_RESTART),
];
