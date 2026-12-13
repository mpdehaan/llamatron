// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key or a click does on a page drawn from the open set, the page's tab kept on its visit: from a field the
//! arrows move by where the fields stand, Up from one with nothing above it going to the tab shown; elsewhere Up and Down
//! move along the page's places, and Left and Right along its row of tabs, showing each; PgUp and PgDn show the tab
//! before or after; ENTER and a click on a choice field open its picker where its choices are known; ENTER and a double
//! click on a row of a clip's patterns open that pattern. Changing a value is the fields' own step (10).

use crate::description::details::UiDetailsDescription;
use crate::keys::constants::{DOWN, ENTER, LEFT, PAGEDOWN, PAGEUP, RIGHT, UP};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::field_arrows::field_toward;
use crate::window::input::UiClickCount;
use crate::window::page_moves::{
    details_stops, opened_from_list, picked, step_along, tab_shown, UiPageMove,
};
use crate::window::page_trail::UiPageVisit;
use crate::window::targets::UiTargetTable;
use crate::window::UiPageInput;

/// What an input does on a live page as it is described, its cursor where the description puts it.
pub fn perform_on_live(
    details: &UiDetailsDescription,
    visit: &mut UiPageVisit,
    input: &UiPageInput,
) -> UiPageMove {
    let table = UiTargetTable::of(details.places());
    let current = details.cursor.and_then(|target| table.place(target).cloned());
    match input {
        UiPageInput::Key(key) => press(details, visit, current.as_ref(), key),
        UiPageInput::Click(place @ UiCursorPlace::Tab(title), _) => {
            if show(details, visit, title) {
                UiPageMove::Cursor(place.clone())
            } else {
                UiPageMove::Nothing
            }
        }
        UiPageInput::Click(place @ UiCursorPlace::Field(name), UiClickCount::Single) => {
            picked(details, name).unwrap_or_else(|| UiPageMove::Cursor(place.clone()))
        }
        UiPageInput::Click(place @ UiCursorPlace::Row(_), UiClickCount::Double) => {
            opened_from_list(details, place)
        }
        UiPageInput::Click(place, _) => UiPageMove::Cursor(place.clone()),
        UiPageInput::Drag(..) => UiPageMove::Nothing,
    }
}

/// What a key does where the cursor is.
fn press(
    details: &UiDetailsDescription,
    visit: &mut UiPageVisit,
    current: Option<&UiCursorPlace>,
    key: &str,
) -> UiPageMove {
    let by = if matches!(key, LEFT | PAGEUP) { -1 } else { 1 };
    match (key, current) {
        (UP | DOWN | LEFT | RIGHT, Some(UiCursorPlace::Field(name))) => {
            match field_toward(details, name, key) {
                Some(reached) => UiPageMove::Cursor(UiCursorPlace::Field(reached)),
                None if key == UP => tab_shown(details),
                None => UiPageMove::Nothing,
            }
        }
        (UP | DOWN, _) => step_along(&details_stops(details), current, key),
        (LEFT | RIGHT, Some(UiCursorPlace::Tab(title))) => beside(details, visit, title, by)
            .map_or(UiPageMove::Nothing, |title| UiPageMove::Cursor(UiCursorPlace::Tab(title))),
        (PAGEUP | PAGEDOWN, _) => {
            let shown = details.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
            beside(details, visit, &shown, by).map_or(UiPageMove::Nothing, |_| UiPageMove::TabShown)
        }
        (ENTER, Some(UiCursorPlace::Field(name))) => {
            picked(details, name).unwrap_or(UiPageMove::Nothing)
        }
        (ENTER, Some(place @ UiCursorPlace::Row(_))) => opened_from_list(details, place),
        _ => UiPageMove::Nothing,
    }
}

/// Show a tab or a side by its title, a side on its first tab, the visit remembering it; false where the page has none
/// by that title.
fn show(details: &UiDetailsDescription, visit: &mut UiPageVisit, title: &str) -> bool {
    let is_shown = details.sides.iter().chain(&details.tabs).any(|tab| tab.title == title);
    if is_shown {
        visit.tab = Some(title.to_string());
    }
    is_shown
}

/// Show the tab or side a number of places before or after a tab or side in its row, and say its title; none past
/// either end.
fn beside(
    details: &UiDetailsDescription,
    visit: &mut UiPageVisit,
    title: &str,
    by: isize,
) -> Option<String> {
    let row = [&details.sides, &details.tabs]
        .into_iter()
        .find(|row| row.iter().any(|tab| tab.title == title))?;
    let at = row.iter().position(|tab| tab.title == title)?;
    let next = row.get(at.checked_add_signed(by)?)?.title.clone();
    show(details, visit, &next).then_some(next)
}

#[cfg(test)]
mod tests {
    use crate::keys::constants::{PAGEDOWN, PAGEUP};
    use crate::testing::constants::CAPTURE_SCENE;
    use crate::testing::UiDescriptionReader;
    use crate::window::input::UiClickCount;

    /// A scene's page drawn from the set keeps the tab it shows itself: PgDn and PgUp show the tab after and before, a
    /// click on a tab shows it, and the page stays on it while the cursor moves.
    #[test]
    fn a_live_page_moves_between_its_tabs_by_key_and_by_click() {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.click(CAPTURE_SCENE, UiClickCount::Double));
        let first = reader.chosen_tab().map(str::to_string);
        reader.press(PAGEDOWN);
        let second = reader.chosen_tab().map(str::to_string);
        assert_ne!(second, first, "PgDn shows the next tab");
        reader.press(PAGEUP);
        assert_eq!(reader.chosen_tab().map(str::to_string), first, "PgUp shows the tab before");
        let last = reader.details().and_then(|page| page.tabs.last()).map(|tab| tab.title.clone());
        let last = last.expect("the scene's page has tabs");
        assert!(reader.click(&last, UiClickCount::Single));
        assert_eq!(reader.chosen_tab(), Some(last.as_str()), "a click shows its tab");
    }
}
