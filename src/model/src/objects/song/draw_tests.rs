// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's own behavior, as its song changes it: its values held in order, its slots held between them, and a draw
//! that sets nothing left out of the song.

use super::*;
use crate::file::constants::file_format::DrawName;
use crate::objects::song::draw_settings::CONDITIONS_REDRAW;

/// The tempo of the made-up song.
const TEMPO: i64 = 120;
/// The made-up draw's highest value, and a value above it.
const HIGH: i64 = 5;
const ABOVE_HIGH: i64 = HIGH + 1;

#[test]
fn a_lowest_value_set_above_the_highest_is_refused_and_the_draw_keeps_its_own() {
    let mut song = Song::at_tempo(TEMPO);
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&HIGHEST, Some(HIGH))).is_ok());
    let refused = song.change_draw(DrawName::AD, |draw| draw.set(&LOWEST, Some(ABOVE_HIGH)));
    assert!(refused.is_err());
    assert_eq!(song.draw(DrawName::AD).own(&LOWEST), None);
}

#[test]
fn a_slot_past_a_value_changed_takes_the_nearer_and_a_blank_stays_blank() {
    let mut song = Song::at_tempo(TEMPO);
    let slots = vec![Some(0), Some(ABOVE_HIGH), None];
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&SLOTS, Some(slots))).is_ok());
    assert!(song.change_draw(DrawName::AD, |draw| draw.set(&HIGHEST, Some(HIGH))).is_ok());
    assert_eq!(song.draw(DrawName::AD).own(&SLOTS), Some(vec![Some(0), Some(HIGH), None]));
}

#[test]
fn a_draw_put_back_to_what_it_plays_when_left_out_leaves_the_song() {
    let mut song = Song::at_tempo(TEMPO);
    let redraws = |on| move |draw: &mut Draw| draw.set(&CONDITIONS_REDRAW, on);
    assert!(song.change_draw(DrawName::AD, redraws(Some(true))).is_ok());
    assert_eq!(song.draws().len(), 1);
    assert!(song.change_draw(DrawName::AD, redraws(None)).is_ok());
    assert!(song.draws().is_empty());
}
