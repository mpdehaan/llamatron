// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scenes of a song that would never end, every clip of each looping with no step that can stop its clip, which
//! nothing can play through or export.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::PatternRowWords;
use crate::objects::clip;
use crate::objects::setlist::uses::scene_label;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;

/// How many never-ending scenes the loop errors dialog lists, the rest counted.
const LOOP_ERRORS_SHOWN: usize = 10;

/// The lines of the loop errors dialog: each scene of a song in which every clip loops and no step can stop its clip,
/// so that the scene would never end, or nothing when every scene can end.
pub fn loop_error_lines(setlist: &Setlist, song: &Song) -> Vec<String> {
    let can_stop = |pattern: &str| {
        setlist
            .pattern(pattern)
            .and_then(|pattern| pattern.row(PatternRowWords::STOP_C1))
            .is_some_and(|steps| steps.iter().any(|step| !step.is_null()))
    };
    let mut scenes = Vec::new();
    for (place, scene) in song.scenes().iter().enumerate() {
        if !scene.every_clip_loops() {
            continue;
        }
        let stops = scene.track_ids().into_iter().any(|track| {
            scene.clip_slot(track).is_some_and(|clip| {
                clip.get(&clip::PATTERNS).iter().any(|pattern| can_stop(pattern))
            })
        });
        if !stops {
            scenes.push(scene_label(place + 1, scene));
        }
    }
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
