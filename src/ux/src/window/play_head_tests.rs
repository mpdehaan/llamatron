// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing following the play head while its Listen plays, as a person sees it on each drawing, the Roll
//! and the Kit, in a window narrow enough that the pattern's steps scroll (3565 A): the steps on screen follow
//! the play head, leaving the cursor off screen; there Left puts the cursor on the play head's step, or on the first
//! step once the Listen has stopped, and Right brings the view back to the cursor; with the cursor on screen Left
//! moves it as ever.

use core::time::Duration;

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::text::window::ActionTitle;

use super::kit_keys_tests::kit_on_clock;
use super::pattern_edits_tests::{melodic_pattern, on_pattern_on_clock};
use crate::testing::constants::LISTEN_KEY;
use crate::testing::roll::glass_of;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiGlassRoom;
use crate::window::roll_keys_tests::cursor_cell;

/// A glass narrow enough that a pattern's steps do not all fit across it.
const NARROW: UiGlassRoom = glass_of(40, 30);
/// How long a frame lasts, and the most frames a test waits for the play head, six seconds in all.
const FRAME_MILLISECONDS: u64 = 10;
const MOST_FRAMES: usize = 600;
/// The first step, and the step the cursor is on as Listen starts.
const FIRST_STEP: usize = 1;
const CURSOR_STEP: usize = 2;

/// A drawing of a pattern on a narrow window, the cursor in it on the tests' step, and the clock that what plays there
/// is on, which the test moves on, so that every run shows the same.
struct UiNarrowDrawing {
    name: &'static str,
    reader: UiDescriptionReader,
    clock: TestClock,
    /// The row the cursor is on.
    row: String,
}

fn every_drawing() -> Vec<UiNarrowDrawing> {
    let on_roll =
        |clock: &TestClock| on_pattern_on_clock(&melodic_pattern(&wizard_song()), clock);
    vec![
        UiNarrowDrawing::new("the Roll", on_roll),
        UiNarrowDrawing::new("the Kit", kit_on_clock),
    ]
}

impl UiNarrowDrawing {
    fn new(
        name: &'static str,
        open: impl Fn(&TestClock) -> UiDescriptionReader,
    ) -> UiNarrowDrawing {
        let clock = TestClock::default();
        let mut reader = open(&clock);
        reader.resize_glass(NARROW);
        reader.move_to_step(CURSOR_STEP);
        let (row, _) = cursor_cell(&reader);
        UiNarrowDrawing { name, reader, clock, row }
    }

    /// Whether the cursor is drawn on one of the steps on screen.
    fn is_cursor_on_screen(&self) -> bool {
        self.reader.pattern_grid().cursor().is_some()
    }

    /// Listen started, and frames shown, the clock moved on a frame's time after each, until the play head has scrolled
    /// the drawing off the cursor's step; the step the play head is on then.
    #[track_caller]
    fn listen_until_the_cursor_is_off_screen(&mut self) -> usize {
        let name = self.name;
        assert!(self.is_cursor_on_screen(), "{name}: the cursor on screen before Listen");
        self.reader.press(LISTEN_KEY);
        for _ in 0..MOST_FRAMES {
            let play_head = self.reader.frame().play_head;
            if !self.is_cursor_on_screen() {
                let step = play_head.and_then(|dot| self.reader.pattern_grid().step_at(dot));
                return step.expect("the play head is on the steps on screen");
            }
            self.clock.advance(Duration::from_millis(FRAME_MILLISECONDS));
        }
        panic!("{name}: the view follows the play head")
    }

    fn stop(&mut self) {
        self.reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    }
}

#[test]
fn while_listen_plays_each_drawing_follows_the_play_head_off_the_cursor() {
    for mut drawing in every_drawing() {
        let playing = drawing.listen_until_the_cursor_is_off_screen();
        assert!(playing > CURSOR_STEP, "{}: past the cursor's step", drawing.name);
        drawing.stop();
    }
}

#[test]
fn left_where_the_play_head_left_the_cursor_off_screen_puts_it_on_the_play_heads_step() {
    for mut drawing in every_drawing() {
        let playing = drawing.listen_until_the_cursor_is_off_screen();
        drawing.reader.arrow_to(Key::Left, (drawing.row.as_str(), playing));
        drawing.stop();
    }
}

#[test]
fn right_where_the_play_head_left_the_cursor_off_screen_brings_the_view_to_the_cursor() {
    for mut drawing in every_drawing() {
        drawing.listen_until_the_cursor_is_off_screen();
        drawing.reader.arrow_to(Key::Right, (drawing.row.as_str(), CURSOR_STEP));
        drawing.stop();
    }
}

#[test]
fn left_once_listen_has_stopped_puts_the_cursor_off_screen_on_the_first_step() {
    for mut drawing in every_drawing() {
        drawing.listen_until_the_cursor_is_off_screen();
        drawing.stop();
        drawing.reader.frame();
        let name = drawing.name;
        assert!(!drawing.is_cursor_on_screen(), "{name}: the view stays as the play head left it");
        drawing.reader.arrow_to(Key::Left, (drawing.row.as_str(), FIRST_STEP));
    }
}

#[test]
fn left_with_the_cursor_on_screen_moves_it_a_step_while_listen_plays() {
    for mut drawing in every_drawing() {
        drawing.reader.press(LISTEN_KEY);
        drawing.reader.frame();
        assert!(drawing.is_cursor_on_screen(), "{}: on screen as Listen starts", drawing.name);
        drawing.reader.arrow_to(Key::Left, (drawing.row.as_str(), FIRST_STEP));
        drawing.stop();
    }
}
