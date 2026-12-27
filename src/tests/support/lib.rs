// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests share: where the sets are and a set read from its file, the small set every setting is written into,
//! the built-in sounds made as data, and a set's sound as its export plays it.

use std::path::{Path, PathBuf};

use llamatron_document::testing::found::track_named;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;

use crate::test_names::SETS_FOLDER;

pub mod accompaniments;
pub mod exported_sound;
pub mod scenarios;
pub mod sets;
pub mod small_set;
pub mod sounds;
pub mod test_names;

/// The built-in generators a track's clip in a scene of a song plays through, in the order they run, each its kind
/// and its settings; none where the song, the clip or the track is missing.
pub fn built_ins_of(set: &Setlist, clip: &ClipPlace<'_>) -> Vec<(&'static str, GeneratorSettings)> {
    let Some(song) = set.song(clip.song) else {
        return Vec::new();
    };
    let Some(track) = track_named(song, clip.track) else {
        return Vec::new();
    };
    let slot = song.scene(clip.scene).and_then(|scene| scene.clip_slot(track));
    match (slot, song.track(track)) {
        (Some(slot), Some(track)) => slot.built_ins_played(track),
        _ => Vec::new(),
    }
}

/// The id of a song's track by the name a person sees it by.
pub fn track_id(song: &Song, name: &str) -> TrackId {
    track_named(song, name).expect("the song has the track")
}

/// The id of an exported song's track by the name it is exported under.
pub fn exported_track_id(grid: &ExportedSong, name: &str) -> TrackId {
    grid.columns.iter().find(|column| column.name == name).expect("the song has the track").id
}

/// Where a clip is: its song, its scene's place among the song's scenes, and its track.
pub struct ClipPlace<'c> {
    pub song: &'c str,
    pub scene: usize,
    pub track: &'c str,
}

/// A path from the repository's top folder.
pub fn from_top(path: &str) -> PathBuf {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = crate_folder.parent().expect("the crate is in src");
    let top = crates.parent().expect("src is in the top folder");
    top.join(path)
}

/// Where a file of the tests' sets is, by its folder and its name, such as playing/keyswitched.yml.
pub fn set_path(set: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(SETS_FOLDER).join(set)
}

/// The text of one of the tests' sets.
pub fn set_text(set: &str) -> String {
    std::fs::read_to_string(set_path(set)).expect("the set is there")
}

/// A set's text with each text it is written with replaced, where it first stands, by the one beside it.
pub fn with_replaced(set: String, replacements: &[(&str, &str)]) -> String {
    replacements.iter().fold(set, |text, (written, new)| {
        assert!(text.contains(written), "the set holds {written:?}");
        text.replacen(written, new, 1)
    })
}

/// One of the tests' sets, read as it is written.
pub fn read_set(set: &str) -> Setlist {
    Setlist::read_text(&set_text(set)).expect("the set is valid")
}
