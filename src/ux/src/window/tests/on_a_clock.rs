// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window playing on a clock a test moves on by hand, for the tests of what is heard and when.

use core::time::Duration;

use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::addressed::SettingRows;
use llamatron_model::addresses::SceneRef;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_playback::realtime::test_clock::TestClock;

use crate::testing::test_window;
use crate::window::tests::choose;
use crate::window::UiWindow;

/// The scene the song starts with, and the one after it.
pub(super) const FIRST: usize = 0;
pub(super) const SECOND: usize = 1;
pub(super) const FIRST_SCENE: SceneRef = SceneRef { index: FIRST };
/// How far the clock moves between two ticks.
pub(super) const CLOCK_STEP: Duration = Duration::from_millis(100);

/// The tests' set changed as given, its song played on a clock moved on by hand.
pub(super) fn playing_on_clock(change: impl FnOnce(&mut UiWindow)) -> (UiWindow, TestClock) {
    let mut window = test_window();
    change(&mut window);
    start_on_clock(window)
}

/// A window's song played on a clock moved on by hand.
pub(super) fn start_on_clock(mut window: UiWindow) -> (UiWindow, TestClock) {
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    window.perform(choose(Command::Play));
    (window, clock)
}

/// Move the clock on by so many of its steps, the window ticking at each.
pub(super) fn play_on((window, clock): &mut (UiWindow, TestClock), steps: usize) {
    for _ in 0..steps {
        clock.advance(CLOCK_STEP);
        window.tick();
    }
}

/// Edit a setting of something of the set.
pub(super) fn edit(
    window: &mut UiWindow,
    of: &dyn SettingRows,
    setting: SettingId,
    edit: FieldEdit<'_>,
) {
    let document = &mut window.session.document;
    let edited = document.change_whole_set(|scope, _| of.edit(scope, setting, edit));
    edited.expect("the setting takes the edit");
}
