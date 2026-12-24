// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step's statement that divides, on a pattern's Grid: the number it divides by goes past 0 by the keys and becomes 1
//! where 0 is typed, and a statement that divides by a draw at 0 is false, so that a step's Mute When lets it be heard.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NAMES};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::song::draw_settings::{CONDITIONS_REDRAW, SLOTS};
use llamatron_model::objects::song::Song;
use llamatron_session::input::key::Key;

use super::pattern_edits_tests::press;
use super::pattern_keys_tests::{on_grid, open_every_section, walk_to};
use super::tests::roll_and_sound::heard;
use super::tests::type_and_answer;
use super::*;

const LESS_KEY: Key = Key::Character('[');
const MORE_KEY: Key = Key::Character(']');
/// The operator of a remainder.
const REMAINDER: &str = "%";
/// The value of the draw that is divided, and one that divides it with nothing left over.
const DIVIDED: i64 = 6;
const DIVIDES_IT: i64 = 3;

/// The value a step of a pattern has on a row.
fn step_value(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<Data> {
    value(window.session.document.setlist().pattern(name)?, row, step).cloned()
}

/// The window on a melodic pattern's Grid, the Mute When of its first note's step AD % 1 = 0 by the keys, the cursor
/// on the number that divides; the pattern's name, and the step.
fn on_divisor() -> (UiWindow, String, usize) {
    let (mut window, name) = on_grid();
    let first = heard(&mut window).keys().map(|(start, _)| *start).min();
    let step = first.expect("the pattern plays a note");
    open_every_section(&mut window);
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(step);
    walk_to(&mut window, PatternRowWords::MUTE_C1);
    press(&mut window, &[Key::Enter, Key::Down, Key::Enter]);
    walk_to(&mut window, PatternRowWords::MUTE_C2);
    let remainder = Some(Data::text(REMAINDER));
    while step_value(&window, &name, PatternRowWords::MUTE_C2, step) != remainder {
        let before = step_value(&window, &name, PatternRowWords::MUTE_C2, step);
        press(&mut window, &[MORE_KEY]);
        let after = step_value(&window, &name, PatternRowWords::MUTE_C2, step);
        assert_ne!(after, before, "] steps on to the next operator");
    }
    walk_to(&mut window, PatternRowWords::MUTE_C3);
    (window, name, step)
}

/// `[` goes from 1 to -1 and `]` back to 1, a 0 typed becomes 1 and another number typed is taken, with no message.
#[test]
fn the_number_a_statement_divides_by_goes_past_0_and_a_typed_0_becomes_1() {
    let (mut window, name, step) = on_divisor();
    let divisor = |window: &UiWindow| {
        step_value(window, &name, PatternRowWords::MUTE_C3, step).and_then(|number| number.as_i64())
    };
    let (one, below_zero, two) = (1, -1, 2);
    assert_eq!(divisor(&window), Some(one), "a statement that begins to divide divides by 1");
    for (key, number) in [(LESS_KEY, below_zero), (MORE_KEY, one), (MORE_KEY, two)] {
        press(&mut window, &[key]);
        assert_eq!(divisor(&window), Some(number));
    }
    for (typed, number) in [(0, one), (two, two)] {
        press(&mut window, &[Key::Enter]);
        type_and_answer(&mut window, &typed.to_string());
        assert_eq!(divisor(&window), Some(number), "{typed} typed");
    }
    assert!(window.session.status().text.is_empty(), "nothing is said");
}

/// A song's draw with one slot, a number, which it draws each time a condition reads it.
fn put_draw(song: &mut Song, name: &str, number: i64) -> Result<(), ValueError> {
    song.change_draw(name, |draw| {
        draw.set(&SLOTS, Some(vec![Some(number)]))?;
        draw.set(&CONDITIONS_REDRAW, Some(true))
    })
}

/// Mute When AD % BD = 0, AD at 6: with BD at 3 the step is silent, and with BD at 0 it is heard.
#[test]
fn a_step_whose_mute_when_divides_by_a_draw_at_0_is_heard() {
    let is_step_heard = |divisor: i64| {
        let (mut window, name, step) = on_divisor();
        let by_draw = Some(Data::text(DRAW_NAMES[1]));
        let written = window.session.document.change_pattern(&name, |pattern| {
            pattern.set_value(PatternRowWords::MUTE_C3, step, by_draw).map_err(Refused::from)
        });
        assert!(written.is_ok(), "the statement divides by BD");
        let song = window.session.document.current_song_name().to_string();
        window.session.document.change_set(|set| {
            let song = set.song_mut(&song).expect("the song");
            for (draw, number) in DRAW_NAMES.iter().zip([DIVIDED, divisor]) {
                assert!(put_draw(song, draw, number).is_ok(), "{draw} is at {number}");
            }
        });
        heard(&mut window).keys().any(|(start, _)| *start == step)
    };
    assert!(!is_step_heard(DIVIDES_IT), "6 % 3 is 0, so the step is muted");
    assert!(is_step_heard(0), "6 % 0 is false, so the step is heard");
}
