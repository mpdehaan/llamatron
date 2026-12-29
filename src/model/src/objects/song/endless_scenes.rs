// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scenes of a song that would never end, every clip of each looping, which nothing can play through or export.

use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::objects::setlist::uses::scene_label;
use crate::objects::song::Song;

/// How many never-ending scenes the loop errors dialog lists, the rest counted.
const LOOP_ERRORS_SHOWN: usize = 10;

/// The lines of the loop errors dialog: each scene of a song in which every clip loops, so that the scene would never
/// end, or nothing when every scene can end.
pub fn loop_error_lines(song: &Song) -> Vec<String> {
    let endless = song.scenes().iter().enumerate().filter(|(_, scene)| scene.every_clip_loops());
    let scenes: Vec<String> = endless.map(|(index, _)| scene_label(song, index)).collect();
    if scenes.is_empty() {
        return scenes;
    }
    let mut lines = vec![errors::ERR_LOOP_SCENES_INTRO.to_string()];
    lines.extend(scenes.iter().take(LOOP_ERRORS_SHOWN).cloned());
    if scenes.len() > LOOP_ERRORS_SHOWN {
        lines.push(named(
            errors::ERR_AND_MORE,
            &[(fill::COUNT, (scenes.len() - LOOP_ERRORS_SHOWN).into())],
        ));
    }
    lines
}
