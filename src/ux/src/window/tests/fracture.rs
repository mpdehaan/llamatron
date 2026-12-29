// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Fracture on Arrange, F on the wizard's song: the clips where the cursor is get patterns of their own (a clip's at
//! once, a scene's after a question), every clip outside playing its patterns as before; the status says how many
//! patterns were copied, and Ctrl+Z undoes it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::messages::{MSG_FRACTURED, MSG_FRACTURE_TITLE};
use llamatron_strings::{fill, named};

use crate::testing::constants::UNDO_KEY;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

/// The key that fractures on Arrange.
const FRACTURE_KEY: Key = Key::Character('f');

/// A clip of Arrange by its cell, with the patterns it plays, each once.
struct UiPlayedClip {
    scene: SceneId,
    track: TrackId,
    patterns: Vec<String>,
}

impl UiPlayedClip {
    /// The cell the clip is in.
    fn cell(&self) -> Focus {
        Focus::Clip { track: self.track, scene: self.scene }
    }
}

/// A reader on Arrange of the wizard's song.
fn wizard_reader() -> UiDescriptionReader {
    UiDescriptionReader::of(UiWindow::new(SetSession::new(fixtures::wizard_song())))
}

fn song(reader: &UiDescriptionReader) -> &Song {
    reader.window().session.document.song()
}

fn set(reader: &UiDescriptionReader) -> Setlist {
    reader.window().session.document.setlist().clone()
}

/// How many patterns the set contains.
fn pattern_count(reader: &UiDescriptionReader) -> usize {
    reader.window().session.document.setlist().names_of(SetSectionWords::PATTERNS).len()
}

/// Every clip of a song, reading the scenes from the top and each scene's tracks in the file's order, as Fracture
/// reads them.
fn clips(song: &Song) -> Vec<UiPlayedClip> {
    let tracks = song.track_ids();
    let in_scene = |scene: &Scene| {
        let id = scene.id();
        let played = tracks.iter().filter_map(move |track| {
            let mut patterns = scene.clip_slot(*track)?.get(&clip::PATTERNS);
            patterns.sort();
            patterns.dedup();
            Some(UiPlayedClip { scene: id, track: *track, patterns })
        });
        played.collect::<Vec<_>>()
    };
    song.scenes().iter().flat_map(in_scene).collect()
}

/// How many clips of a list play a pattern.
fn players(clips: &[UiPlayedClip], pattern: &str) -> usize {
    clips.iter().filter(|clip| clip.patterns.iter().any(|name| name == pattern)).count()
}

/// Whether another clip plays one of a clip's patterns.
fn shares_a_pattern(clips: &[UiPlayedClip], clip: &UiPlayedClip) -> bool {
    clip.patterns.iter().any(|pattern| players(clips, pattern) > 1)
}

/// Clicks a place of Arrange and presses F, answering YES where it asks; whether it asked.
fn fracture_at(reader: &mut UiDescriptionReader, place: &Focus) -> bool {
    assert!(reader.click_place(place, UiClickCount::Single), "the click lands on {place:?}");
    assert_eq!(reader.cursor().as_ref(), Some(place), "the click puts the cursor there");
    fracture(reader)
}

/// How many clips of a song play other patterns after than before.
fn changed_clip_count(before: &Song, after: &Song) -> usize {
    clips(before)
        .iter()
        .zip(&clips(after))
        .filter(|(was, now)| was.patterns != now.patterns)
        .count()
}

/// Presses F where the cursor is, answering YES where it asks; whether it asked. The question is titled with how many
/// clips the answer changes, naming no scene or track.
fn fracture(reader: &mut UiDescriptionReader) -> bool {
    let before = song(reader).clone();
    reader.press(FRACTURE_KEY);
    let title = reader.subwindow_title().map(str::to_string);
    let Some(title) = title else { return false };
    reader.press(Key::Enter);
    let changed = changed_clip_count(&before, song(reader));
    let asked = named(MSG_FRACTURE_TITLE, &[(fill::COUNT, changed.into())]);
    assert_eq!(title, asked, "the question counts the clips it changes");
    true
}

/// What is true of a song before and after Fracture: every clip not chosen plays the patterns it played; a chosen clip
/// plays patterns no other clip plays; and it still plays a pattern where it was the first chosen to play it and no
/// clip outside played it.
fn assert_fractured(before: &Song, after: &Song, is_chosen: impl Fn(&UiPlayedClip) -> bool) {
    let (old, new) = (clips(before), clips(after));
    assert_eq!(old.len(), new.len(), "no clip is added or taken away");
    let mut played: Vec<String> =
        old.iter().filter(|clip| !is_chosen(clip)).flat_map(|clip| clip.patterns.clone()).collect();
    for (was, now) in old.iter().zip(&new) {
        assert_eq!((was.scene, was.track), (now.scene, now.track), "the clips are where they were");
        if !is_chosen(was) {
            assert_eq!(was.patterns, now.patterns, "a clip outside plays the same patterns");
            continue;
        }
        for pattern in &now.patterns {
            assert_eq!(players(&new, pattern), 1, "{pattern}: no other clip plays it");
        }
        for pattern in &was.patterns {
            let is_first = !played.contains(pattern);
            assert_eq!(now.patterns.contains(pattern), is_first, "{pattern}: stays in the first");
            played.push(pattern.clone());
        }
    }
}

/// The status says how many patterns were copied, and Ctrl+Z puts the set back.
fn assert_told_and_undone(reader: &mut UiDescriptionReader, before: &Setlist, patterns: usize) {
    let copied = pattern_count(reader) - patterns;
    let told = named(MSG_FRACTURED, &[(fill::COUNT, copied.into())]);
    assert_eq!(reader.status().map(|status| status.text.as_str()), Some(told.as_str()));
    reader.press(UNDO_KEY);
    assert_eq!(&set(reader), before, "Ctrl+Z puts the set back");
}

/// F on a clip that shares a pattern with another clip gives it a copy at once, asking nothing, and every other clip
/// plays its pattern as before.
#[test]
fn f_on_a_clip_gives_that_clip_alone_a_copy_at_once() {
    let mut reader = wizard_reader();
    let (before, patterns) = (set(&reader), pattern_count(&reader));
    let old = song(&reader).clone();
    let all = clips(&old);
    let shared = all.iter().find(|clip| shares_a_pattern(&all, clip)).expect("a shared pattern");
    assert!(!fracture_at(&mut reader, &shared.cell()), "one clip is fractured without a question");
    assert!(pattern_count(&reader) > patterns, "a copy is made");
    assert_fractured(&old, song(&reader), |clip| clip.cell() == shared.cell());
    assert_told_and_undone(&mut reader, &before, patterns);
}

/// F on a scene's name asks first, then gives the scene's clips patterns no clip outside it plays.
#[test]
fn f_on_a_scene_asks_then_fractures_the_scenes_clips() {
    let mut reader = wizard_reader();
    let (before, patterns) = (set(&reader), pattern_count(&reader));
    let old = song(&reader).clone();
    let all = clips(&old);
    let scene =
        all.iter().find(|clip| shares_a_pattern(&all, clip)).expect("a shared pattern").scene;
    assert!(fracture_at(&mut reader, &Focus::SceneHeader(scene)), "a scene is asked first");
    assert!(pattern_count(&reader) > patterns, "a copy is made");
    assert_fractured(&old, song(&reader), |clip| clip.scene == scene);
    assert_told_and_undone(&mut reader, &before, patterns);
}
