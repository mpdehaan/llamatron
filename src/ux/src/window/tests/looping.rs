// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! L on Arrange loops what the cursor is on, a clip on its own though nothing plays, and stops whatever plays, wherever
//! the cursor is.

use llamatron_session::input::key::Key;

use super::scene_countdown::wizard_window;
use super::*;

const LOOP_KEY: Key = Key::Character('l');
/// The scene the tests loop, by its place among the song's scenes.
const SCENE: usize = 1;

/// The window with Arrange's cursor put on a place.
fn on_place(window: &mut UiWindow, place: Focus) {
    window.session.navigation.trail_mut().top_mut().cursor = Some(place);
}

/// A cell of the song that has a clip.
fn clip_cell(window: &UiWindow) -> Focus {
    let song = window.session.document.song();
    let mut cells = song
        .scenes()
        .iter()
        .flat_map(|scene| song.track_ids().into_iter().map(move |track| (scene.id(), track)));
    let clip = cells.find(|&(scene, track)| song.clip_scene(scene, track).is_some());
    let (scene, track) = clip.expect("a clip");
    Focus::Clip { track, scene }
}

#[test]
fn l_on_a_clip_loops_it_alone_though_nothing_plays() {
    let (mut window, _) = wizard_window();
    let clip = clip_cell(&window);
    on_place(&mut window, clip);
    assert!(!window.is_playing());
    window.perform(key(LOOP_KEY));
    assert!(window.is_playing(), "the clip loops");
    assert!(!window.session.status().is_refusal, "{}", window.session.status().text);
}

/// While the song plays, L stops it wherever Arrange's cursor is, on a scene's name, a track's name or a `+` alike, and
/// pressed again on a scene's name loops the scene.
#[test]
fn l_while_something_plays_stops_it_and_l_again_loops_the_scene() {
    let (mut window, arrange) = wizard_window();
    let scene = Focus::SceneHeader(arrange.scenes[SCENE].header.id);
    let track = window.session.document.song().track_ids()[0];
    let name = Focus::TrackHeader(track);
    for place in [name, Focus::AddScene, scene] {
        on_place(&mut window, Focus::Corner);
        window.perform(key(Key::Space));
        assert!(window.is_playing(), "the song plays");
        on_place(&mut window, place.clone());
        window.perform(key(LOOP_KEY));
        assert!(!window.is_playing(), "L stops the song on {place:?}");
    }
    window.perform(key(LOOP_KEY));
    assert!(window.is_playing(), "L again loops the scene");
    window.perform(key(LOOP_KEY));
    assert!(!window.is_playing(), "and L stops the loop");
}
