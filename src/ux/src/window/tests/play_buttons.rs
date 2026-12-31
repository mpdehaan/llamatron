// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's play buttons, clicked as a person does: a button whose light says that its scene or clip waits to start
//! stops it.

use core::time::Duration;

use llamatron_playback::realtime::test_clock::TestClock;

use super::scene_countdown::{light_state, wizard_window};
use crate::lights::UiLightState;
use crate::testing::click_on;
use crate::window::input::UiClickCount;

/// A time into the first scene's first bar, past the moment it starts.
const INTO_THE_FIRST_BAR: Duration = Duration::from_millis(500);

#[test]
fn the_play_button_of_a_clip_waiting_to_start_with_its_scene_stops_it() {
    let (mut window, arrange) = wizard_window();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let (first, second) = (&arrange.scenes[0], &arrange.scenes[1]);
    click_on(&mut window, first.header.play, UiClickCount::Single);
    clock.advance(INTO_THE_FIRST_BAR);
    window.tick();
    assert_eq!(light_state(&window, first.header.light), Some(UiLightState::Playing));
    click_on(&mut window, second.header.play, UiClickCount::Single);
    let clip = second.cells.iter().find_map(|cell| cell.clip.as_ref()).expect("a clip");
    assert_eq!(light_state(&window, clip.light), Some(UiLightState::QueuedToStart));
    click_on(&mut window, clip.play, UiClickCount::Single);
    assert!(!window.is_playing(), "the button of what waits to start stops it");
}
