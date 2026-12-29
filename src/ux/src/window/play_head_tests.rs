// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing following the play head while its Listen plays, as a person sees it on each drawing, the Roll,
//! the Grid and the Kit, in a window narrow enough that the pattern's steps scroll (3565 A): the steps on screen follow
//! the play head, leaving the cursor off screen; there Left puts the cursor on the play head's step, or on the first
//! step once the Listen has stopped, and Right brings the view back to the cursor; with the cursor on screen Left
//! moves it as ever.

use core::time::Duration;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;

use super::kit_keys_tests::on_kit;
use super::pattern_edits_tests::{down_into_drawing, melodic_pattern, on_pattern};
use super::tests::choose;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiGlassRoom, UiUserInput};
use crate::window::UiWindow;

/// A glass narrow enough that a pattern's steps do not all fit across it.
const NARROW: UiGlassRoom = UiGlassRoom { lines: 40, columns: 30 };
/// How long a frame lasts, and the most frames a test waits for the play head, six seconds in all.
const FRAME_MILLISECONDS: u64 = 10;
const MOST_FRAMES: usize = 600;
/// The step the cursor stands on as Listen starts, and the first step.
const CURSOR_STEP: usize = 1;
const FIRST_STEP: usize = 0;

/// Each drawing of a pattern, by its tab, on a window narrowed, the cursor in the drawing on the tests' step, what
/// plays there run on a test's clock that stands still until the test moves it on, so that every run shows the same.
fn every_drawing() -> Vec<(TabName, UiDescriptionReader, TestClock)> {
    let melodic = melodic_pattern(&wizard_song());
    let on_tab = |tab: TabName| {
        let mut window = on_pattern(&melodic);
        down_into_drawing(&mut window, tab);
        window
    };
    let windows =
        [(tabs::ROLL, on_tab(tabs::ROLL)), (tabs::GRID, on_tab(tabs::GRID)), (tabs::KIT, on_kit())];
    windows
        .into_iter()
        .map(|(tab, mut window)| {
            window.perform(UiUserInput::Room(NARROW));
            let clock = TestClock::default();
            window.session.playback.use_test_clock(&clock);
            let mut reader = UiDescriptionReader::of(window);
            reader.press(Key::Home);
            reader.press(Key::Right);
            assert_eq!(
                cursor_step(reader.window()),
                Some(CURSOR_STEP),
                "{tab:?}: on the tests' step"
            );
            (tab, reader, clock)
        })
        .collect()
}

/// The step the cursor of the pattern's drawing is on.
fn cursor_step(window: &UiWindow) -> Option<usize> {
    Some(window.shown_pattern()?.view.cursor().step)
}

/// Whether the drawing shows the cursor's step among its steps on screen.
fn is_cursor_on_screen(reader: &UiDescriptionReader) -> bool {
    let step = cursor_step(reader.window());
    reader.steps_on_screen().zip(step).is_some_and(|(steps, step)| steps.contains(&step))
}

/// Listen started, and frames shown, the clock moved on a frame's time after each, until the play head has scrolled
/// the drawing off the cursor's step; whether it did.
fn listen_until_the_cursor_is_off_screen(
    reader: &mut UiDescriptionReader,
    clock: &TestClock,
) -> bool {
    reader.send(choose(Command::Listen));
    for _ in 0..MOST_FRAMES {
        reader.frame();
        if !is_cursor_on_screen(reader) {
            return true;
        }
        clock.advance(Duration::from_millis(FRAME_MILLISECONDS));
    }
    false
}

#[test]
fn while_listen_plays_each_drawing_follows_the_play_head_off_the_cursor() {
    for (tab, mut reader, clock) in every_drawing() {
        assert!(is_cursor_on_screen(&reader), "{tab:?}: the cursor on screen before Listen");
        assert!(
            listen_until_the_cursor_is_off_screen(&mut reader, &clock),
            "{tab:?}: the view follows the play head"
        );
        let first = reader.steps_on_screen().map(|steps| steps.start);
        assert!(first > Some(CURSOR_STEP), "{tab:?}: scrolled past the cursor's step");
        assert_eq!(
            cursor_step(reader.window()),
            Some(CURSOR_STEP),
            "{tab:?}: the cursor stays on its step"
        );
        reader.send(choose(Command::Stop));
    }
}

#[test]
fn left_where_the_play_head_left_the_cursor_off_screen_puts_it_on_the_play_heads_step() {
    for (tab, mut reader, clock) in every_drawing() {
        assert!(listen_until_the_cursor_is_off_screen(&mut reader, &clock), "{tab:?}: off screen");
        reader.press(Key::Left);
        assert!(is_cursor_on_screen(&reader), "{tab:?}: Left brings the cursor on screen");
        assert_ne!(
            cursor_step(reader.window()),
            Some(CURSOR_STEP),
            "{tab:?}: on the play head's step"
        );
        reader.send(choose(Command::Stop));
    }
}

#[test]
fn right_where_the_play_head_left_the_cursor_off_screen_brings_the_view_to_the_cursor() {
    for (tab, mut reader, clock) in every_drawing() {
        assert!(listen_until_the_cursor_is_off_screen(&mut reader, &clock), "{tab:?}: off screen");
        reader.press(Key::Right);
        assert!(is_cursor_on_screen(&reader), "{tab:?}: Right shows the cursor");
        assert_eq!(
            cursor_step(reader.window()),
            Some(CURSOR_STEP),
            "{tab:?}: the cursor stays on its step"
        );
        reader.send(choose(Command::Stop));
    }
}

#[test]
fn left_once_listen_has_stopped_puts_the_cursor_off_screen_on_the_first_step() {
    for (tab, mut reader, clock) in every_drawing() {
        assert!(listen_until_the_cursor_is_off_screen(&mut reader, &clock), "{tab:?}: off screen");
        reader.send(choose(Command::Stop));
        reader.frame();
        assert!(
            !is_cursor_on_screen(&reader),
            "{tab:?}: the view stays where the play head left it"
        );
        reader.press(Key::Left);
        assert_eq!(cursor_step(reader.window()), Some(FIRST_STEP), "{tab:?}: on the first step");
        assert!(is_cursor_on_screen(&reader), "{tab:?}: on screen");
    }
}

#[test]
fn left_with_the_cursor_on_screen_moves_it_a_step_while_listen_plays() {
    for (tab, mut reader, _) in every_drawing() {
        reader.send(choose(Command::Listen));
        reader.frame();
        assert!(is_cursor_on_screen(&reader), "{tab:?}: the cursor on screen as Listen starts");
        reader.press(Key::Left);
        assert_eq!(cursor_step(reader.window()), Some(FIRST_STEP), "{tab:?}: a step to the left");
        reader.send(choose(Command::Stop));
    }
}
