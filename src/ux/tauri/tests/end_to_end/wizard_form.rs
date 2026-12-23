// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Genre, Form and Apply tabs on the tour, in the pictures' window and in the least: the Genre tab's box
//! and a list of its many keys; the song with its sections listed, a short list of its own, a section's panel and the
//! question before a section is deleted; the Band tab's row of the whole band; and the song summed up over Apply.

use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_ux::testing::constants::{
    APPLY_TAB, BAND_ITEM, BAND_TAB, FORM_TAB, GENRE_TAB, KEY_FIELD, NOTE_DENSITY_FIELD,
    SECTION_ITEM, SONG_ITEM,
};

use crate::constants::{ESCAPE, LEFT, RIGHT};
use crate::details::UiFieldBoxes;
use crate::main_paths::DELETE;
use crate::tour::UiTour;
use crate::wizard_steps::{check_and_picture, click_item, leave, open_wizard_on, LEAST_SIZE};
use crate::{UiDoorStep, UiSubwindowShown};

/// The Form tab and the band's own row in the window as it is, every picture's name ending in the size.
fn show_the_form(tour: &mut UiTour, size: &str) {
    let named = |what: &str| format!("{what}{size}");
    tour.click(FORM_TAB);
    show_an_item(tour, SONG_ITEM, &named("Form song"));
    picture_list(tour, NOTE_DENSITY_FIELD, &named("Form Note density's list"));
    tour.press(&[LEFT]);
    show_an_item(tour, SECTION_ITEM, &named("Form section"));
    tour.press(&[LEFT, DELETE]);
    let asked: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(asked.is_some(), "Bksp on a section asks nothing");
    tour.picture_named(&named("Form question before a deletion"));
    tour.press(&[ESCAPE]);
    tour.click(BAND_TAB);
    click_item(tour, BAND_ITEM);
    check_and_picture(tour, &named("Form band row"));
}

/// An item of the tab's list chosen, and its panel once the cursor is in it, which the least window shows apart, any
/// buttons under them at one place for both.
fn show_an_item(tour: &mut UiTour, item: &str, name: &str) {
    tour.click(item);
    check_and_picture(tour, name);
    let beside_list = buttons_top(tour);
    tour.press(&[RIGHT]);
    check_and_picture(tour, &format!("{name} panel"));
    let beside_panel = buttons_top(tour);
    tour.expect(
        beside_list == beside_panel,
        format!("{name}: the buttons move from {beside_list:?} to {beside_panel:?}"),
    );
}

/// How far down the glass the page's buttons are, in whole pixels, where it has any.
fn buttons_top(tour: &mut UiTour) -> Option<i64> {
    let shown: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
    shown.buttons.map(|buttons| buttons.top.round() as i64)
}

/// The dropdown ENTER opens over a field, pictured and closed again.
fn picture_list(tour: &mut UiTour, field: &str, name: &str) {
    tour.click(field);
    tour.picture_named(name);
    tour.press(&[ESCAPE]);
}

/// The Genre tab, the Form tab and the Apply tab in the window as it is.
fn show_the_tabs(tour: &mut UiTour, size: &str) {
    tour.click(GENRE_TAB);
    picture_list(tour, KEY_FIELD, &format!("Genre Key's list{size}"));
    show_the_form(tour, size);
    tour.click(APPLY_TAB);
    check_and_picture(tour, &format!("Apply tab{size}"));
}

pub(crate) fn the_genre_form_and_apply_tabs_show_whole_at_both_sizes(tour: &mut UiTour) {
    open_wizard_on(tour, ROCK, ARENA_ROCK);
    show_the_tabs(tour, "");
    tour.at_least_size(|tour| show_the_tabs(tour, LEAST_SIZE));
    leave(tour);
}
