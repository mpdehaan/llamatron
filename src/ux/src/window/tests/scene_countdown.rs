// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The time in each scene's header on Arrange: what is left of the scene while it plays, in step with the line that
//! crosses the header, and the scene's length while it does not play.

use core::time::Duration;

use llamatron_math::Rational;

use super::*;
use crate::description::arrange::{UiArrangeDescription, UiSceneHeader};
use crate::lights::UiLightId;

const LOOP_KEY: Key = Key::Character('l');
/// The scene the tests play, by its place among the song's scenes, and the one played after it.
const PLAYED: usize = 1;
const NEXT: usize = PLAYED + 1;
const SECOND: Duration = Duration::from_secs(1);
const A_WHILE: Duration = Duration::from_secs(3);
const SECONDS_IN_MINUTE: i64 = 60;
/// The seconds after the last one watched that a scene may still take to end.
const SECONDS_TO_SPARE: i64 = 4;

/// The seconds a time such as 1:05 says.
fn seconds(text: &str) -> i64 {
    let (minutes, seconds) = text.split_once(':').expect("a time in minutes and seconds");
    let [minutes, seconds] =
        [minutes, seconds].map(|part| Rational::parse_whole::<i64>(part).expect("a number"));
    minutes * SECONDS_IN_MINUTE + seconds
}

/// The window on the wizard's song, which every test of playing plays silently, and Arrange as it shows it.
pub(super) fn wizard_window() -> (UiWindow, UiArrangeDescription) {
    let document = fixtures::wizard_song();
    let mut window = UiWindow::new(SetSession::new(document));
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window opens on Arrange");
    };
    (window, *arrange)
}

/// A light's state in the window's report now.
pub(super) fn light_state(window: &UiWindow, light: UiLightId) -> Option<UiLightState> {
    let report = window.lights();
    report.lights.iter().find(|reading| reading.light == light).map(|reading| reading.state)
}

/// Tick the window, as its thread does between inputs, the clock it plays on moved on before each, until a light comes
/// to a state; whether it came within a second.
fn wait_for_light(
    (window, clock): (&mut UiWindow, &TestClock),
    light: UiLightId,
    state: UiLightState,
) -> bool {
    for _ in 0..WAIT_STEPS {
        if light_state(window, light) == Some(state) {
            return true;
        }
        clock.advance(WAIT_STEP);
        window.tick();
    }
    false
}

/// Where a light's box's play head is across the box in the window's report now; none where it has none.
fn light_play_head(window: &UiWindow, light: UiLightId) -> Option<f64> {
    let report = window.lights();
    report.lights.iter().find(|reading| reading.light == light)?.play_head
}

/// The time a scene's header shows now.
fn time_shown(window: &UiWindow, header: &UiSceneHeader) -> String {
    let times = window.lights().scene_times;
    let shown = times.into_iter().find(|time| time.light == header.light);
    shown.expect("every scene's header has a time").time_text
}

/// The window with a scene started by a key on its header, on a clock moved on by hand, at the first moment it plays.
fn playing_scene(start: Key) -> (UiWindow, TestClock, UiArrangeDescription) {
    let (mut window, arrange) = wizard_window();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let header = &arrange.scenes[PLAYED].header;
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::SceneHeader(header.id));
    window.perform(key(start));
    let state = if start == LOOP_KEY { UiLightState::Looping } else { UiLightState::Playing };
    assert!(wait_for_light((&mut window, &clock), header.light, state));
    (window, clock, arrange)
}

/// The time a header shows now and each second after, for so many seconds.
fn times_shown(
    (window, clock): (&mut UiWindow, &TestClock),
    header: &UiSceneHeader,
    count: i64,
) -> Vec<i64> {
    let each = (0..count).map(|_| {
        let shown = seconds(&time_shown(window, header));
        clock.advance(SECOND);
        window.tick();
        shown
    });
    each.collect()
}

#[test]
fn a_scenes_time_counts_down_each_second_in_step_with_its_line_then_the_next_scenes() {
    let (mut window, clock, arrange) = playing_scene(Key::Space);
    let [played, next] = [PLAYED, NEXT].map(|scene| &arrange.scenes[scene].header);
    let length = seconds(&played.length_text);
    for left in (1..=length).rev() {
        let shown = seconds(&time_shown(&window, played));
        assert!((shown - left).abs() <= 1, "{shown} is shown {left} seconds before the end");
        let across = light_play_head(&window, played.light).expect("the scene's line");
        let by_the_line = (1.0 - across) * length as f64;
        assert!((by_the_line - shown as f64).abs() <= 1.0, "{shown} and the line at {across}");
        assert_eq!(time_shown(&window, next), next.length_text, "the next scene waits");
        clock.advance(SECOND);
        window.tick();
    }
    assert!(wait_for_light((&mut window, &clock), next.light, UiLightState::Playing));
    assert_eq!(time_shown(&window, played), played.length_text, "a scene that has played");
    let shown = seconds(&time_shown(&window, next));
    assert!(seconds(&next.length_text) - shown <= 1, "the next scene starts from its length");
}

#[test]
fn stop_gives_a_playing_scenes_header_its_length_again() {
    let (mut window, clock, arrange) = playing_scene(Key::Space);
    let header = &arrange.scenes[PLAYED].header;
    clock.advance(A_WHILE);
    window.tick();
    assert_ne!(time_shown(&window, header), header.length_text, "the scene counts down");
    window.perform(choose(Command::Stop));
    assert_eq!(time_shown(&window, header), header.length_text);
}

#[test]
fn a_looping_scene_counts_each_pass_down_and_starts_again_from_its_length() {
    let (mut window, clock, arrange) = playing_scene(LOOP_KEY);
    let header = &arrange.scenes[PLAYED].header;
    let length = seconds(&header.length_text);
    let shown = times_shown((&mut window, &clock), header, length + SECONDS_TO_SPARE);
    let starts = shown.iter().zip(&shown[1..]).filter(|(left, after)| after > left).count();
    assert_eq!(starts, 1, "one pass follows another: {shown:?}");
    assert!(shown.iter().any(|left| *left <= 1), "a pass is counted to its end: {shown:?}");
    assert!(shown.iter().all(|left| *left <= length), "never more than its length: {shown:?}");
    assert_eq!(light_state(&window, header.light), Some(UiLightState::Looping));
}
