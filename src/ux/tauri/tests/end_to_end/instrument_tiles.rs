// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tiles of an instrument's page, a synth's and a kit's, each chosen in turn with its pictures arrived, in the
//! pictures' window and in the least, there also in the largest type; and an effect's tile dragged by the pointer onto another and onto an empty one.

use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::testing::constants::{KIT_TRACK, MATRIX_TRACK, TYPE_FIELD};
use serde_json::Value;

use crate::arrange::UiDragShown;
use crate::constants::{
    DOWN, ENTER, ESCAPE, LARGER_TYPE, MOST_ANSWERS, SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE, UNDO,
};
use crate::tour::UiTour;
use crate::wizard_steps::{check_and_picture, LEAST_SIZE};
use crate::UiDoorStep;

/// The type of synth whose tiles are pictured, by the name its picker shows.
const SYNTH: &str = "Oh3";
/// Two effect slots with the effects the tour puts there, and an empty one.
const CHORUS: (&str, &str) = ("FX 1", "Chorus");
const ECHOES: (&str, &str) = ("FX 2", "MultiTap");
const EMPTY: &str = "FX 4";
const DRAGGED: &str = "effect dragged";
/// The end of the name of a picture at the least size in the largest type.
const LARGEST_TYPE: &str = " largest type";

/// Waits until every picture of the page's parts has arrived and is painted.
fn wait_for_pictures(tour: &mut UiTour) {
    let is_waiting = |tour: &UiTour| tour.door_window(|window| window.is_waiting_for_pictures());
    let arrived = (0..MOST_ANSWERS).any(|_| {
        let _: Value = tour.ask(&UiDoorStep::Cursor);
        !is_waiting(tour)
    });
    tour.expect(arrived, "the pictures of the instrument's parts never arrive");
    let _: Value = tour.ask(&UiDoorStep::Cursor);
}

/// Each tile of the page shown chosen by a click, checked by the rules of the layout and pictured under the names of the
/// instrument and the tile, at both sizes, and at the least in the largest type.
fn show_the_tiles(tour: &mut UiTour, instrument: &str) {
    let tabs = tour.stop().tabs;
    show_each_tile(tour, instrument, &tabs, "");
    tour.at_least_size(|tour| {
        show_each_tile(tour, instrument, &tabs, LEAST_SIZE);
        tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
        show_each_tile(tour, instrument, &tabs, LARGEST_TYPE);
        tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    });
}

/// Each of some tiles chosen and pictured in the window as it is.
fn show_each_tile(tour: &mut UiTour, instrument: &str, tabs: &[String], size: &str) {
    for tab in tabs {
        tour.click(tab);
        wait_for_pictures(tour);
        check_and_picture(tour, &format!("{instrument} {tab}{size}"));
    }
}

/// An effect chosen in the first field of its slot's box.
fn choose_effect(tour: &mut UiTour, (slot, effect): (&str, &str)) {
    tour.click(slot);
    tour.press(&[DOWN, ENTER]);
    tour.click(effect);
}

/// A slot's tile dragged by the pointer over another's and not let go: the block on the pointer names the effect that
/// the slot has, and the other tile is outlined.
fn drag_over(tour: &mut UiTour, (from, effect): (&str, &str), onto: &str) {
    let step = UiDoorStep::DragOver { from: from.to_string(), onto: onto.to_string() };
    let shown: UiDragShown = tour.ask(&step);
    let problem = format!("{from} dragged over {onto} shows {effect}: {shown:?}");
    tour.expect(shown.is_outline_drawn(effect), problem);
}

/// Checks that a slot has an effect, by a drag of its tile put back by ESC.
fn expect_effect(tour: &mut UiTour, slot: (&str, &str)) {
    let onto = if slot.0 == EMPTY { CHORUS.0 } else { EMPTY };
    drag_over(tour, slot, onto);
    tour.press(&[ESCAPE]);
}

/// The tile of one effect dragged onto another's, which swap, then onto an empty one, which takes it; one undo puts back
/// each.
fn drag_an_effect(tour: &mut UiTour) {
    choose_effect(tour, CHORUS);
    choose_effect(tour, ECHOES);
    drag_over(tour, CHORUS, ECHOES.0);
    check_and_picture(tour, DRAGGED);
    let _: Value = tour.ask(&UiDoorStep::LetGo);
    expect_effect(tour, (CHORUS.0, ECHOES.1));
    expect_effect(tour, (ECHOES.0, CHORUS.1));
    tour.press(&[UNDO]);
    expect_effect(tour, CHORUS);
    expect_effect(tour, ECHOES);
    drag_over(tour, CHORUS, EMPTY);
    let _: Value = tour.ask(&UiDoorStep::LetGo);
    expect_effect(tour, (EMPTY, CHORUS.1));
    tour.press(&[UNDO]);
    expect_effect(tour, CHORUS);
    tour.press(&[UNDO, UNDO]);
}

/// The tiles of a synth and of a kit, at both sizes.
pub(crate) fn every_tile_of_a_synth_and_of_a_kit_shows_its_part_at_both_sizes(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK, TrackHalf::Instrument);
    tour.click(TYPE_FIELD);
    tour.click(SYNTH);
    show_the_tiles(tour, SYNTH);
    drag_an_effect(tour);
    tour.press(&[UNDO]);
    tour.open_track_page(KIT_TRACK, TrackHalf::Instrument);
    show_the_tiles(tour, KIT_TRACK);
    let _: Value = tour.ask(&UiDoorStep::Back);
}
