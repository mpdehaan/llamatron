// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steps every tour of the song wizard takes: the wizard opened on a style, one of the items a tab lists clicked, the
//! page as it is checked against the layout's rules and pictured, and the wizard closed.

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::hint;
use llamatron_ux::testing::constants::{GENRE_FIELD, SUBGENRE_FIELD};
use serde_json::Value;

use crate::constants::{ENTER, ESCAPE, UP};
use crate::details::UiGlassType;
use crate::lists::UiCursorWords;
use crate::main_paths::UiFieldShown;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

/// The end of a picture's name in the window's least size.
pub(crate) const LEAST_SIZE: &str = " least size";

/// Whether a field shows a value.
fn shows(tour: &mut UiTour, field: &str, value: &str) -> bool {
    let shown: UiFieldShown = tour.ask(&UiDoorStep::Field { label: field.to_string() });
    shown.value.as_deref() == Some(value)
}

/// The song wizard opened and a style chosen in it: its genre in the picker ENTER opens over the subgenre's field, then
/// its subgenre by the mouse, each where the wizard does not start with it.
pub(crate) fn open_wizard_on(tour: &mut UiTour, genre: &str, style: &str) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::SongWizard) });
    if !shows(tour, GENRE_FIELD, genre) {
        tour.click(SUBGENRE_FIELD);
        tour.press(&[ESCAPE, UP, ENTER]);
        tour.click(genre);
    }
    if !shows(tour, SUBGENRE_FIELD, style) {
        tour.click(SUBGENRE_FIELD);
        tour.click(style);
    }
}

/// A click on an item in a tab's list, which shows its name in capitals.
pub(crate) fn click_item(tour: &mut UiTour, item: &str) {
    tour.click(&item.to_uppercase());
}

/// The page as it is checked against every layout rule, its cursor in view, and pictured by a name.
pub(crate) fn check_and_picture(tour: &mut UiTour, name: &str) {
    let glass: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(glass.layout.is_empty(), format!("{name} breaks {:?}", glass.layout));
    cursor_is_in_view(tour, name);
    tour.picture_named(name);
}

pub(crate) fn cursor_is_in_view(tour: &mut UiTour, at: &str) {
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(cursor.is_in_view, format!("{at}: the cursor is out of view: {cursor:?}"));
}

/// The wizard closed by ESC, its question, where a style was chosen, answered YES.
pub(crate) fn leave(tour: &mut UiTour) {
    tour.press(&[ESCAPE]);
    let asked: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    if asked.is_some() {
        tour.press(&[ENTER]);
    }
}
