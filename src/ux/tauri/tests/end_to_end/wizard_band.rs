// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Band tab on the tour, in three styles, in the pictures' window and in the least: the first player's
//! panel and the drums', a row's two lists open and the rows under More open, every rule of the layout held at each and the
//! cursor in view wherever the arrows take it.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::song::constants::genres::{
    ARENA_ROCK, BLUES, JUMP_BLUES, PUNK, ROCK,
};
use llamatron_ux::actions::hint;
use llamatron_ux::testing::constants::{
    BAND_TAB, DRUMS_ITEM, GENRE_FIELD, GUITAR_ITEM, HORNS_ITEM, KICK_FIELD, MORE_HEADING,
    PEAK_PART_FIELD, STRONG_PART_FIELD, SUBGENRE_FIELD,
};
use serde_json::Value;

use crate::constants::{DOWN, ENTER, ESCAPE, RIGHT, UP};
use crate::details::UiGlassType;
use crate::lists::UiCursorWords;
use crate::main_paths::UiFieldShown;
use crate::tour::UiTour;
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

/// The end of a picture's name in the window's least size.
const LEAST_SIZE: &str = " least size";
/// A list opens only where it offers more choices than this.
const FEWEST_CHOICES: usize = 1;
/// More presses of an arrow than a panel has rows.
const PAST_THE_LAST: usize = 40;

/// A click on a player in the tab's list, which shows its name in capitals.
fn click_item(tour: &mut UiTour, item: &str) {
    tour.click(&item.to_uppercase());
}

/// From the player chosen in the list, Right into the panel and Down to its heading More, which ENTER opens.
fn open_more(tour: &mut UiTour, item: &str) {
    click_item(tour, item);
    tour.press(&[RIGHT]);
    let is_on_more = |tour: &mut UiTour| {
        let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
        cursor.text.is_some_and(|text| text.contains(MORE_HEADING))
    };
    let mut presses = 0;
    while presses < PAST_THE_LAST && !is_on_more(tour) {
        tour.press(&[DOWN]);
        presses += 1;
    }
    let is_reached = is_on_more(tour);
    tour.expect(is_reached, format!("Down from {item} reaches no heading {MORE_HEADING}"));
    tour.press(&[ENTER]);
}

/// Whether a field shows a value.
fn shows(tour: &mut UiTour, field: &str, value: &str) -> bool {
    let shown: UiFieldShown = tour.ask(&UiDoorStep::Field { label: field.to_string() });
    shown.value.as_deref() == Some(value)
}

/// The song wizard opened and a style chosen in it: its genre in the picker ENTER opens over the subgenre's field, then
/// its subgenre by the mouse, each where the wizard does not start with it.
fn open_wizard_on(tour: &mut UiTour, style: &UiWalkedStyle) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::SongWizard) });
    if !shows(tour, GENRE_FIELD, style.genre) {
        tour.click(SUBGENRE_FIELD);
        tour.press(&[ESCAPE, UP, ENTER]);
        tour.click(style.genre);
    }
    if !shows(tour, SUBGENRE_FIELD, style.name) {
        tour.click(SUBGENRE_FIELD);
        tour.click(style.name);
    }
}

/// The page as it stands held to every layout rule, its cursor in view, and pictured by a name.
fn hold_and_picture(tour: &mut UiTour, name: &str) {
    let glass: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(glass.layout.is_empty(), format!("{name} breaks {:?}", glass.layout));
    cursor_is_in_view(tour, name);
    tour.picture_named(name);
}

fn cursor_is_in_view(tour: &mut UiTour, at: &str) {
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(cursor.is_in_view, format!("{at}: the cursor is out of view: {cursor:?}"));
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
    hold_and_picture(tour, &of_player(""));
    open_more(tour, style.player);
    hold_and_picture(tour, &of_player(" More open"));
    picture_both_lists(tour, style.row, &of_player(" part"));
    walk_the_panel(tour, &of_player(""));
    click_item(tour, DRUMS_ITEM);
    let of_drums = |what: &str| named(&format!("{DRUMS_ITEM}{what}"));
    hold_and_picture(tour, &of_drums(""));
    picture_both_lists(tour, KICK_FIELD, &of_drums(" kick"));
    hold_and_picture(tour, &of_drums(" on a rhythm"));
    open_more(tour, DRUMS_ITEM);
    hold_and_picture(tour, &of_drums(" More open"));
    walk_the_panel(tour, &of_drums(""));
}

/// Each style chosen in a song wizard of its own, its Band tab shown in both windows, and the wizard closed.
pub(crate) fn the_band_tab_of_three_styles_shows_whole_at_both_sizes(tour: &mut UiTour) {
    for style in STYLES {
        open_wizard_on(tour, &style);
        hold_and_picture(tour, &format!("Genre {}", style.name));
        show_the_band(tour, &style, "");
        leave(tour);
        open_wizard_on(tour, &style);
        tour.at_least_size(|tour| {
            hold_and_picture(tour, &format!("Genre {}{LEAST_SIZE}", style.name));
            show_the_band(tour, &style, LEAST_SIZE);
        });
        leave(tour);
    }
}

/// The wizard closed by ESC, its question, where a style was chosen, answered YES.
fn leave(tour: &mut UiTour) {
    tour.press(&[ESCAPE]);
    let asked: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    if asked.is_some() {
        tour.press(&[ENTER]);
    }
}
