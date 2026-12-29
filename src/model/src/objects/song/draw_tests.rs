// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's own behavior, as its song changes it: the count of its slots, and a draw that sets nothing left out of the
//! song.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;

use super::*;
use crate::file::constants::file_format::DRAW_NAMES;
use crate::objects::song::draw_settings::{DrawDirection, DIRECTION, STARTING_SLOTS};

/// The tempo of the made-up song.
const TEMPO: i64 = 120;
/// The value of the made-up draw's second slot.
const SECOND_SLOT: i64 = 5;
/// A count of slots one past the two of the made-up draw.
const GROWN_COUNT: i64 = 3;

#[test]
fn a_draw_put_back_to_what_it_plays_when_left_out_leaves_the_song() {
    let mut song = Song::at_tempo(TEMPO).expect("a song takes the tempo");
    let directed = |own| move |draw: &mut Draw| draw.set(&DIRECTION, own);
    assert!(song.change_draw(DRAW_NAMES[0], directed(Some(DrawDirection::Serial))).is_ok());
    assert_eq!(song.draws().len(), 1);
    assert!(song.change_draw(DRAW_NAMES[0], directed(None)).is_ok());
    assert!(song.draws().is_empty());
}

#[test]
fn a_draw_starts_with_blank_slots_and_its_count_adds_blanks_or_takes_the_last_away() {
    let mut song = Song::at_tempo(TEMPO).expect("a song takes the tempo");
    assert_eq!(song.draw(DRAW_NAMES[0]).slots(), vec![None; STARTING_SLOTS]);
    let count_row = |draw: &Draw| {
        let row = draw_layout().into_setting(SLOTS.id()).expect("the slots' row");
        let facts = ResolvedRow::of(&row, draw, &(), draw);
        (facts.own, facts.effective, facts.range)
    };
    let starting = STARTING_SLOTS as i64;
    let range = Some((MIN_DRAW_SLOTS, MAX_DRAW_SLOTS));
    let left_out = (PlainValue::Nothing, PlainValue::Whole(starting), range);
    assert_eq!(count_row(&song.draw(DRAW_NAMES[0])), left_out);
    let counted = |count: i64| move |draw: &mut Draw| draw.set_slot_count(Some(count));
    let two_slots = vec![Some(0), Some(SECOND_SLOT)];
    assert!(song.change_draw(DRAW_NAMES[0], |draw| draw.set(&SLOTS, Some(two_slots))).is_ok());
    assert!(song.change_draw(DRAW_NAMES[0], counted(GROWN_COUNT)).is_ok());
    assert_eq!(song.draw(DRAW_NAMES[0]).slots(), vec![Some(0), Some(SECOND_SLOT), None]);
    let grown = (PlainValue::Whole(GROWN_COUNT), PlainValue::Whole(GROWN_COUNT), range);
    assert_eq!(count_row(&song.draw(DRAW_NAMES[0])), grown);
    assert!(song.change_draw(DRAW_NAMES[0], counted(MIN_DRAW_SLOTS)).is_ok());
    assert_eq!(song.draw(DRAW_NAMES[0]).slots(), vec![Some(0)]);
    for past in [MIN_DRAW_SLOTS - 1, MAX_DRAW_SLOTS + 1, -MAX_DRAW_SLOTS] {
        assert!(song.change_draw(DRAW_NAMES[0], counted(past)).is_err(), "{past} slots");
    }
    assert_eq!(song.draw(DRAW_NAMES[0]).slots(), vec![Some(0)]);
}
