// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! L on Arrange loops what the cursor is on (LOOP-1.1): a scene's name every clip of the scene together, a clip on its
//! own whether or not it plays, the corner the whole song; nothing on an empty cell; and stops whatever plays, wherever
//! the cursor is (4006).

use llamatron_session::input::key::Key;
use llamatron_strings::text::marks;
use llamatron_strings::{fill, messages, named};

use super::*;

const LOOP_KEY: Key = Key::Character('l');
/// The scene the tests loop, by its place among the song's scenes.
const SCENE: usize = 1;

/// The status a loop of something says as it starts.
fn looping(what: &str) -> String {
    named(messages::MSG_LOOPING, &[(fill::WHAT, what.into())])
}

/// The window with Arrange's cursor put on a place.
fn on_place(window: &mut UiWindow, place: Focus) {
    window.session.navigation.trail_mut().top_mut().cursor = Some(place);
}

/// A scene and track of the song where the track has a clip, and where it has none, if the song has one.
fn cells(window: &UiWindow) -> (Focus, Option<Focus>) {
    let song = window.session.document.song();
    let places = song
        .scenes()
        .iter()
        .flat_map(|scene| song.track_ids().into_iter().map(move |track| (scene.id(), track)));
    let is_clip = |&(scene, track): &(SceneId, TrackId)| song.clip_scene(scene, track).is_some();
    let places: Vec<(SceneId, TrackId)> = places.collect();
    let clip = places.iter().copied().find(is_clip).expect("a clip");
    let empty = places.iter().copied().find(|place| !is_clip(place));
    let focus = |(scene, track): (SceneId, TrackId)| Focus::Clip { track, scene };
    (focus(clip), empty.map(focus))
}

#[test]
fn l_on_a_scenes_name_loops_its_clips_together() {
    let (mut window, arrange) = wizard_window();
    let row = &arrange.scenes[SCENE];
    on_place(&mut window, Focus::SceneHeader(row.header.id));
    window.perform(key(LOOP_KEY));
    assert!(window.is_playing(), "the scene's clips play");
    let status = window.session.status();
    assert!(!status.is_refusal, "{}", status.text);
    let scene = row.header.name.as_str();
    let said =
        [looping(scene), named(messages::MSG_STARTS_AT_NEXT_BAR, &[(fill::WHAT, scene.into())])];
    assert!(said.contains(&status.text), "the status names the loop: {}", status.text);
    window.perform(choose(Command::Stop));
    assert!(!window.is_playing(), "Stop ends the loop");
}

#[test]
fn l_on_a_clip_loops_it_alone_though_nothing_plays() {
    let (mut window, _) = wizard_window();
    let (clip, _) = cells(&window);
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
    let name = Focus::TrackHeader { track, half: TrackHalf::Track };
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

#[test]
fn l_on_an_empty_cell_does_nothing() {
    let (mut window, _) = wizard_window();
    let (_, empty) = cells(&window);
    let Some(empty) = empty else { return };
    on_place(&mut window, empty);
    window.perform(key(LOOP_KEY));
    assert!(!window.is_playing(), "nothing plays");
}

#[test]
fn l_on_the_corner_loops_the_song() {
    let (mut window, _) = wizard_window();
    on_place(&mut window, Focus::Corner);
    window.perform(key(LOOP_KEY));
    assert!(window.is_playing(), "the song loops");
    assert!(!window.session.status().is_refusal, "{}", window.session.status().text);
    let song = window.session.document.current_song_name().to_string();
    let clock = named(marks::MSG_LOOPING_CLOCK, &[(fill::WHAT, song.as_str().into())]);
    let hint = window.lights().clock.map(|clock| clock.hint);
    assert_eq!(hint, Some(clock), "the clock's hint names the song looping");
}

/// A scene looping by hand lights its name and its clips as looping, and the clock's hint names it (LOOP-1.3); Stop puts
/// them out.
#[test]
fn a_scene_looping_lights_as_looping_and_the_clock_names_it() {
    let (mut window, arrange) = wizard_window();
    let row = &arrange.scenes[SCENE];
    on_place(&mut window, Focus::SceneHeader(row.header.id));
    window.perform(key(LOOP_KEY));
    // The scene's name lights once its clips start; its clips light at once, queued or looping.
    let lit = [Some(UiLightState::Looping), Some(UiLightState::QueuedToStart)];
    for light in row_lights(row).into_iter().skip(1) {
        assert!(lit.contains(&light_state(&window, light)), "{:?}", light_state(&window, light));
    }
    let clock = named(marks::MSG_LOOPING_CLOCK, &[(fill::WHAT, row.header.name.as_str().into())]);
    let several = row.cells.iter().filter(|cell| cell.clip.is_some()).count() > 1;
    if several {
        let hint = window.lights().clock.map(|clock| clock.hint);
        assert_eq!(hint, Some(clock), "the clock's hint names the scene looping");
    }
    window.perform(choose(Command::Stop));
    for light in row_lights(row) {
        assert_eq!(light_state(&window, light), Some(UiLightState::Stopped));
    }
}
