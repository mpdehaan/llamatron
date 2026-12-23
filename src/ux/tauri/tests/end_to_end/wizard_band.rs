// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Band tab on the tour, in three styles, in the pictures' window and in the least: the first player's
//! panel and the drums', the end of each panel, and a row's two lists open, every rule of the layout applied at each and
//! the cursor in view wherever the arrows take it.

use llamatron_model::objects::song::constants::genres::{
    ARENA_ROCK, BLUES, JUMP_BLUES, PUNK, ROCK,
};
use llamatron_ux::testing::constants::{
    BAND_TAB, DRUMS_ITEM, GUITAR_ITEM, HORNS_ITEM, KICK_FIELD, PEAK_PART_FIELD, STRONG_PART_FIELD,
};

use crate::constants::{DOWN, ENTER, ESCAPE, RIGHT, UP};
use crate::tour::UiTour;
use crate::wizard_steps::{
    check_and_picture, click_item, cursor_is_in_view, leave, open_wizard_on, LEAST_SIZE,
};
use crate::{UiDoorStep, UiSubwindowShown};

/// A style whose Band tab is walked, by its genre and its name, with the player its list starts with and a row of that
/// player's whose trait has several rhythms.
struct UiWalkedStyle {
    genre: &'static str,
    name: &'static str,
    player: &'static str,
    row: &'static str,
}

const STYLES: [UiWalkedStyle; 3] = [
    UiWalkedStyle { genre: ROCK, name: ARENA_ROCK, player: GUITAR_ITEM, row: STRONG_PART_FIELD },
    UiWalkedStyle { genre: ROCK, name: PUNK, player: GUITAR_ITEM, row: STRONG_PART_FIELD },
    UiWalkedStyle { genre: BLUES, name: JUMP_BLUES, player: HORNS_ITEM, row: PEAK_PART_FIELD },
];

/// A list opens only where it offers more choices than this.
const FEWEST_CHOICES: usize = 1;
/// More presses of an arrow than a panel has rows.
const PAST_THE_LAST: usize = 40;

/// From the player chosen in the list, Right into the panel and Down to its last row.
fn go_to_last_row(tour: &mut UiTour, item: &str) {
    click_item(tour, item);
    tour.press(&[RIGHT]);
    for _ in 0..PAST_THE_LAST {
        tour.press(&[DOWN]);
    }
}

/// What a key opens, a list touching the cell it belongs to with no choice cut, pictured and closed by ESC.
fn picture_the_list(tour: &mut UiTour, name: &str) {
    tour.press(&[ENTER]);
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_whole = shown.as_ref().is_some_and(|list| {
        list.is_in_place && list.cut.is_empty() && list.rows.len() > FEWEST_CHOICES
    });
    tour.expect(is_whole, format!("{name}: {shown:?}"));
    tour.picture_named(name);
    tour.press(&[ESCAPE]);
}

/// A row's list of traits, and the list of rhythms Right of it, each opened by ENTER; the cursor left on the rhythm.
fn picture_both_lists(tour: &mut UiTour, field: &str, name: &str) {
    tour.click(field);
    tour.press(&[ESCAPE]);
    picture_the_list(tour, &format!("{name} traits"));
    tour.press(&[RIGHT]);
    picture_the_list(tour, &format!("{name} rhythms"));
}

/// Down the panel from the field the cursor is on and Up it again, the cursor in view at each step.
fn walk_the_panel(tour: &mut UiTour, name: &str) {
    for key in [DOWN, UP] {
        for _ in 0..PAST_THE_LAST {
            tour.press(&[key]);
            cursor_is_in_view(tour, name);
        }
    }
}

/// The Band tab of the style chosen, in the window as it stands, every picture's name ending in the size.
fn show_the_band(tour: &mut UiTour, style: &UiWalkedStyle, size: &str) {
    let named = |what: &str| format!("Band {} {what}{size}", style.name);
    let of_player = |what: &str| named(&format!("{}{what}", style.player));
    tour.click(BAND_TAB);
    check_and_picture(tour, &of_player(""));
    go_to_last_row(tour, style.player);
    check_and_picture(tour, &of_player(" last row"));
    picture_both_lists(tour, style.row, &of_player(" part"));
    walk_the_panel(tour, &of_player(""));
    click_item(tour, DRUMS_ITEM);
    let of_drums = |what: &str| named(&format!("{DRUMS_ITEM}{what}"));
    check_and_picture(tour, &of_drums(""));
    picture_both_lists(tour, KICK_FIELD, &of_drums(" kick"));
    check_and_picture(tour, &of_drums(" on a rhythm"));
    go_to_last_row(tour, DRUMS_ITEM);
    check_and_picture(tour, &of_drums(" last row"));
    walk_the_panel(tour, &of_drums(""));
}

/// Each style chosen in a song wizard of its own, its Band tab shown in both windows, and the wizard closed.
pub(crate) fn the_band_tab_of_three_styles_shows_whole_at_both_sizes(tour: &mut UiTour) {
    for style in STYLES {
        open_wizard_on(tour, style.genre, style.name);
        check_and_picture(tour, &format!("Genre {}", style.name));
        show_the_band(tour, &style, "");
        leave(tour);
        open_wizard_on(tour, style.genre, style.name);
        tour.at_least_size(|tour| {
            check_and_picture(tour, &format!("Genre {}{LEAST_SIZE}", style.name));
            show_the_band(tour, &style, LEAST_SIZE);
        });
        leave(tour);
    }
}
