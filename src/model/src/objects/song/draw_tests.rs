// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's own behavior, as its song changes it: its values held in order, its slots held between them, and a draw
//! that sets nothing left out of the song.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;

use super::*;
use crate::file::constants::file_format::DrawName;
use crate::objects::song::draw_settings::{CONDITIONS_REDRAW, STARTING_SLOTS};

/// The tempo of the made-up song.
const TEMPO: i64 = 120;
/// The made-up draw's highest value, and a value above it.
const HIGH: i64 = 5;
const ABOVE_HIGH: i64 = HIGH + 1;
/// A count of slots one past the two the made-up draw holds.
const GROWN_COUNT: i64 = 3;

#[test]
fn a_lowest_value_set_above_the_highest_is_refused_and_the_draw_keeps_its_own() {
    let mut song = Song::at_tempo(TEMPO).expect("a song takes the tempo");
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&HIGHEST, Some(HIGH))).is_ok());
    let refused = song.change_draw(DrawName::AD, |draw| draw.set(&LOWEST, Some(ABOVE_HIGH)));
    assert!(refused.is_err());
    assert_eq!(song.draw(DrawName::AD).own(&LOWEST), None);
}

#[test]
fn a_slot_past_a_value_changed_takes_the_nearer_and_a_blank_stays_blank() {
    let mut song = Song::at_tempo(TEMPO).expect("a song takes the tempo");
    let slots = vec![Some(0), Some(ABOVE_HIGH), None];
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&SLOTS, Some(slots))).is_ok());
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&HIGHEST, Some(HIGH))).is_ok());
    assert_eq!(song.draw(DrawName::AD).own(&SLOTS), Some(vec![Some(0), Some(HIGH), None]));
}

#[test]
fn a_draw_put_back_to_what_it_plays_when_left_out_leaves_the_song() {
    let mut song = Song::at_tempo(TEMPO).expect("a song takes the tempo");
    let redraws = |on| move |draw: &mut Draw| draw.set(&CONDITIONS_REDRAW, on);
    assert!(song.change_draw(DrawName::AD, redraws(Some(true))).is_ok());
    assert_eq!(song.draws().len(), 1);
    assert!(song.change_draw(DrawName::AD, redraws(None)).is_ok());
    assert!(song.draws().is_empty());
}

#[test]
fn a_draw_starts_with_blank_slots_and_its_count_adds_blanks_or_takes_the_last_away() {
    let mut song = Song::at_tempo(TEMPO).expect("a song takes the tempo");
    assert_eq!(song.draw(DrawName::AD).slots(), vec![None; STARTING_SLOTS]);
    let count_row = |draw: &Draw| {
        let row = draw_layout().into_setting(SLOTS.id()).expect("the slots' row");
        let facts = ResolvedRow::of(&row, draw, &(), draw);
        (facts.own, facts.effective, facts.range)
    };
    let starting = STARTING_SLOTS as i64;
    let range = Some((MIN_DRAW_SLOTS, MAX_DRAW_SLOTS));
    let left_out = (PlainValue::Nothing, PlainValue::Whole(starting), range);
    assert_eq!(count_row(&song.draw(DrawName::AD)), left_out);
    let counted = |count: i64| move |draw: &mut Draw| draw.set_slot_count(Some(count));
    let held = vec![Some(0), Some(HIGH)];
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&SLOTS, Some(held))).is_ok());
    assert!(song.change_draw(DrawName::AD, counted(GROWN_COUNT)).is_ok());
    assert_eq!(song.draw(DrawName::AD).slots(), vec![Some(0), Some(HIGH), None]);
    let grown = (PlainValue::Whole(GROWN_COUNT), PlainValue::Whole(GROWN_COUNT), range);
    assert_eq!(count_row(&song.draw(DrawName::AD)), grown);
    assert!(song.change_draw(DrawName::AD, counted(MIN_DRAW_SLOTS)).is_ok());
    assert_eq!(song.draw(DrawName::AD).slots(), vec![Some(0)]);
    for past in [MIN_DRAW_SLOTS - 1, MAX_DRAW_SLOTS + 1, -MAX_DRAW_SLOTS] {
        assert!(song.change_draw(DrawName::AD, counted(past)).is_err(), "{past} slots");
    }
    assert_eq!(song.draw(DrawName::AD).slots(), vec![Some(0)]);
}
