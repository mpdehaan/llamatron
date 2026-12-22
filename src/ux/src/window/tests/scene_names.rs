// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene is called by its name wherever something says it, and by its place, such as scene-3, where it has none: what
//! loops, what an undo changed, and the files of its clips.

use llamatron_model::objects::scene;
use llamatron_strings::text::marks;
use llamatron_strings::{fill, messages, named};

use super::*;
use crate::testing::constants::{REDO_KEY, RENAMED_SCENE, SCENE_NAMES_FOLDER, UNDO_KEY};
use crate::window::tests::exporting::{empty_folder, export_into, files_in};

const LOOP_KEY: Key = Key::Character('l');
const RENAME_KEY: Key = Key::Character('n');
/// The scenes the tests take the names of, by their places from zero, and what each is then called; the first plays
/// twice, so that the second's place is not its number among the plays.
const PLAYED_TWICE: usize = 1;
const PLAYED_TWICE_NAME: &str = "scene-2";
const PLAYED_ONCE: usize = 2;
const PLAYED_ONCE_NAME: &str = "scene-3";
/// How many times each of the song's first scenes plays, by its place from zero.
const PLAYS: [(usize, i64); 3] = [(0, 1), (PLAYED_TWICE, 2), (PLAYED_ONCE, 1)];
/// The files' names of the two plays of the scene played twice, a space written as an underscore.
const EACH_PLAY_IN_FILES: [&str; 2] = ["-scene-2_1", "-scene-2_2"];
/// The file's name of the scene played once: the fourth play of the song.
const FOURTH_PLAY_IN_FILES: &str = "s_004-scene-3";

/// The window on the wizard's song, two of its scenes without a name, the first of them played twice.
fn window_with_unnamed_scenes() -> UiWindow {
    let mut document = fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED);
    let song = document.current_song_name().to_string();
    document.change_set(|set| {
        let song = set.song_mut(&song).expect("the current song");
        for (index, repeat) in PLAYS {
            let changed = song.scene_mut(index).expect("the song has the scene");
            changed.set(&scene::REPEAT, Some(repeat)).expect("a repeat a scene takes");
        }
        for index in [PLAYED_TWICE, PLAYED_ONCE] {
            song.scene_mut(index).expect("the song has the scene").unset(&scene::NAME);
        }
    });
    assert!(document.record_edit(), "the scenes changed");
    UiWindow::new(SetSession::new(document))
}

/// Put Arrange's cursor on a scene's name.
fn put_on_scene(window: &mut UiWindow, index: usize) {
    let scene = window.session.document.song().scenes()[index].id();
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::SceneHeader(scene));
}

#[test]
fn a_loop_of_a_scene_without_a_name_names_it_by_its_place() {
    let mut window = window_with_unnamed_scenes();
    put_on_scene(&mut window, PLAYED_ONCE);
    window.perform(key(LOOP_KEY));
    let looping = named(messages::MSG_LOOPING, &[(fill::WHAT, PLAYED_ONCE_NAME.into())]);
    assert_eq!(window.session.status().text, looping);
    let clock = named(marks::MSG_LOOPING_CLOCK, &[(fill::WHAT, PLAYED_ONCE_NAME.into())]);
    assert_eq!(window.lights().clock_text, clock, "the clock names it too");
    window.perform(choose(Command::Stop));
}

/// A name given to a scene without one: the undo names the scene as it stood, by its new name, and the redo by its
/// place alone.
#[test]
fn an_undo_and_a_redo_name_the_scene_they_change() {
    let mut window = window_with_unnamed_scenes();
    put_on_scene(&mut window, PLAYED_TWICE);
    window.perform(key(RENAME_KEY));
    type_and_answer(&mut window, RENAMED_SCENE);
    let renamed = named(messages::MSG_CHANGED_SCENE, &[(fill::NAME, RENAMED_SCENE.into())]);
    let song = window.session.document.current_song_name().to_string();
    for (step, done, scene) in [
        (UNDO_KEY, messages::MSG_UNDONE, renamed.as_str()),
        (REDO_KEY, messages::MSG_RESTORED, PLAYED_TWICE_NAME),
    ] {
        window.perform(key(step));
        let fills = [(fill::SONG, song.as_str().into()), (fill::WHAT, scene.into())];
        let changed = named(messages::MSG_CHANGED_IN_SONG, &fills);
        let said = named(done, &[(fill::WHAT, changed.as_str().into())]);
        assert_eq!(window.session.status().text, said);
    }
}

/// The files of a scene without a name are named by its place in the song, however often the scenes before it play,
/// each play of one that repeats numbered as a named scene's are.
#[test]
fn the_clip_files_of_a_scene_without_a_name_are_named_by_its_place() {
    let kind = ExportKind::Clips;
    let folder = empty_folder(SCENE_NAMES_FOLDER, kind);
    let mut reader = UiDescriptionReader::of(window_with_unnamed_scenes());
    export_into(&mut reader, kind, &folder);
    let files = files_in(&folder);
    for part in EACH_PLAY_IN_FILES.into_iter().chain([FOURTH_PLAY_IN_FILES]) {
        assert!(files.iter().any(|file| file.contains(part)), "{part}: {files:?}");
    }
}
