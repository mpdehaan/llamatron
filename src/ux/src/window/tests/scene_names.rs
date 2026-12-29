// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene that loops is called by its name, and by its place, such as scene-3, where it has none.

use llamatron_model::objects::scene;
use llamatron_strings::text::marks;
use llamatron_strings::{fill, messages, named};

use super::*;

const LOOP_KEY: Key = Key::Character('l');
/// The scenes the tests take the names of, by their places from zero, and what the second is then called; the first
/// plays twice, so that the second's place is not its number among the plays.
const PLAYED_TWICE: usize = 1;
const PLAYED_ONCE: usize = 2;
pub(super) const PLAYED_ONCE_NAME: &str = "scene-3";
/// How many times each of the song's first scenes plays, by its place from zero.
const PLAYS: [(usize, i64); 3] = [(0, 1), (PLAYED_TWICE, 2), (PLAYED_ONCE, 1)];

/// The window on the wizard's song, two of its scenes without a name, the first of them played twice.
pub(super) fn window_with_unnamed_scenes() -> UiWindow {
    let mut document = fixtures::wizard_song();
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
    let hint = window.lights().clock.map(|clock| clock.hint);
    assert_eq!(hint, Some(clock), "the clock's hint names it too");
    window.perform(choose(Command::Stop));
}
