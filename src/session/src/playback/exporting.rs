// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Exporting the current song: Ctrl+X asks which kind, and the
//! export is written beside the set's file, named <set>_<song> plus what the file is, replacing an earlier one of its kind.
//! A set with no file is saved first; a scene in which every clip loops blocks every export, since it would never end.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_exporters::constants::export_kinds;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::setlist::uses::scene_label;
use llamatron_strings::errors;

use crate::document::Document;
use crate::prelude::*;

/// How many never-ending scenes the loop errors dialog lists, the rest counted.
const LOOP_ERRORS_SHOWN: usize = 10;

/// Where a kind of export goes, as people are shown it: the file, or the files' pattern for the kinds that write several.
pub fn shown_path(kind: &str, directory: &Path, name: &str) -> PathBuf {
    let file = match kind {
        export_kinds::ABLETON => named(
            llamatron_exporters::constants::name_templates::LIVE_SET_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::STEMS => named(
            llamatron_exporters::constants::name_templates::MIDI_STEM_FILES,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::CLIPTREE => named(
            llamatron_exporters::constants::name_templates::MIDI_CLIP_FILES,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::GM => named(
            llamatron_exporters::constants::name_templates::MIDI_GM_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::WAV => {
            named(crate::constants::files::WAV_FILE, &[(fill::NAME, (name).to_string().into())])
        }
        _ => named(
            llamatron_exporters::constants::name_templates::MIDI_SONG_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
    };
    normalized(&directory.join(file))
}

/// A path without its ./ parts, as Python's normpath writes one.
fn normalized(path: &Path) -> PathBuf {
    path.components().filter(|part| !matches!(part, std::path::Component::CurDir)).collect()
}

/// The lines of the loop errors dialog: each scene in which every clip loops and no step can stop its clip, so that the
/// scene would never end, or nothing when every scene can end.
pub fn loop_error_lines(document: &Document) -> Vec<String> {
    let setlist = document.setlist();
    let song = document.song();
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
