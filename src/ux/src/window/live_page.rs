// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key or a click does on a page drawn from the open set, the page's tab stored on its visit: from a field the
//! arrows move by where the fields are, Up from one with nothing above it going to the drawing over the fields that has a
//! cursor or else to the tab shown, and from the tabs to the fields above them, where the page has any, and Down from one
//! with nothing under it into the row edited under the fields; elsewhere Up and Down move along the page's places, and
//! Left and Right along its tabs, showing each, as Next tab's Tab and Shift+Tab show the tab after or before, and on along
//! the buttons that open windows, at the right of the tabs or, a row for each group, of the fields above them; ENTER and
//! a click on a choice field open its picker where its choices are known. In the row of a clip's patterns Left and Right
//! go along the names and their counts, ENTER or a click on a name chooses its pattern, a double click asks its new name,
//! and Bksp takes it out of the clip.
//! On a field, `[` and `]` step it, `Bksp` clears it, digits type a number, a click with the
//! secondary button does what `Bksp` does, ENTER, Space or a click on it (the page's Toggle) flips a switch, ENTER and a
//! double click on a gauge open the box a value is typed in, and a drag moves a gauge (`field_edit`). The type of a part
//! whose tile shows it, as a filter's, is a field too: a click on it shows the part's settings and opens its picker, the
//! cursor on the tile, where the same keys change it. A click on the button of a box under a pattern's notes opens or
//! closes the box.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::own_editors::{EditedSetting, OwnEditor};
use llamatron_session::commands::dispatcher::{place_round, BACK_ONE, ON_ONE};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiTabLabel,
};
use crate::description::pattern_row::UiPatternRow;
use crate::window::field_arrows::{field_toward, upper_left_field};
use crate::window::field_edit::UiFieldInput;
use crate::window::input::UiClickCount;
use crate::window::page_moves::{details_stops, picked, step_along, tab_shown, UiPageMove};
use crate::window::targets::UiTargetTable;
use crate::window::UiPageInput;

/// What an input does on a live page as it is described, its cursor where the description puts it.
pub fn perform_on_live(
    details: &UiDetailsDescription,
    visit: &mut PageVisit,
    input: &UiPageInput,
) -> UiPageMove {
    let table = UiTargetTable::of(details.places());
    let current = details.cursor.and_then(|target| table.place(target).cloned());
    // Any input but a digit ends the number being typed.
    if !matches!(input, UiPageInput::Key(key) if digit_of(*key).is_some()) {
        visit.typed = None;
    }
    show_clicked_type(details, visit, input);
    match input {
        UiPageInput::Key(key) => press(details, visit, current.as_ref(), *key),
        UiPageInput::Click(place @ Focus::Tab(name), _) => {
            if show(details, visit, *name) {
                UiPageMove::Cursor(place.clone())
            } else {
                UiPageMove::Nothing
            }
        }
        // One click on a box's button opens or closes the box, as ENTER does; the second of a double click is let be.
        UiPageInput::Click(place @ Focus::BoxButton(_), UiClickCount::Single) => {
            UiPageMove::Act(place.clone(), Command::OpenOrCloseSection)
        }
        UiPageInput::Click(Focus::Field(name), UiClickCount::Single) => picked(details, name)
            .unwrap_or_else(|| UiPageMove::Cursor(details.cursor_place_of(name))),
        UiPageInput::Click(Focus::Field(name), UiClickCount::Double) => {
            field_key(details, name, Key::Enter)
        }
        UiPageInput::Click(place @ Focus::Row(_), UiClickCount::Double) => {
            UiPageMove::Act(place.clone(), Command::Rename)
        }
        UiPageInput::Click(place @ (Focus::Row(_) | Focus::NewItem), _) => pressed_in_row(place),
        // The name of a group of settings leads to its first field and leaves it as it is.
        UiPageInput::Click(Focus::SettingsGroup(first), _) => {
            UiPageMove::Cursor(Focus::Field(first.clone()))
        }
        // The cursor stays in the notes while a button over them is clicked, so that the keys go on writing there.
        UiPageInput::Click(place, _) if is_button_over_page(details, place) => UiPageMove::Nothing,
        UiPageInput::Click(place, _) => UiPageMove::Cursor(place.clone()),
        // A click with the secondary button gives a field's value back, as Bksp does (2550 B); nowhere else.
        UiPageInput::SecondaryClick(Focus::Field(name)) => field_key(details, name, Key::Backspace),
        UiPageInput::SecondaryClick(_) => UiPageMove::Nothing,
        UiPageInput::Drag(Focus::Field(name), step) => edit(name, UiFieldInput::Drag(*step)),
        UiPageInput::Drag(..) | UiPageInput::ClickOnCursor(_) => UiPageMove::Nothing,
    }
}

/// Shows the settings of the part whose type an input clicks on its tile; nothing for any other input.
fn show_clicked_type(details: &UiDetailsDescription, visit: &mut PageVisit, input: &UiPageInput) {
    let (UiPageInput::Click(Focus::Field(name), _)
    | UiPageInput::SecondaryClick(Focus::Field(name))) = input
    else {
        return;
    };
    if let Some(tab) = details.tab_of_type(name) {
        show(details, visit, tab);
    }
}

/// A field changed by an input, the cursor going to it.
fn edit(name: &FieldId, input: UiFieldInput) -> UiPageMove {
    UiPageMove::Edit(name.clone(), input)
}

/// What a key does to the field under the cursor: `[` and `]` step it, `Bksp` clears it, a digit types into a number,
/// and ENTER opens its picker, flips its switch, opens the box its value is typed in, or opens the page of its own a
/// field is edited on, saying where the model declares no such page that it is not built yet; nothing for any other
/// key.
fn field_key(details: &UiDetailsDescription, name: &FieldId, key: Key) -> UiPageMove {
    let Some(field) = details.field(name) else {
        return UiPageMove::Nothing;
    };
    if let UiFieldControl::Button { button } = &field.control {
        let is_pressed = key == Key::Enter;
        let place = Focus::Field(name.clone());
        return if is_pressed {
            UiPageMove::Act(place, button.action)
        } else {
            UiPageMove::Nothing
        };
    }
    let input = match (key, &field.control) {
        // A fixed text has nothing typed to give back.
        (Key::Backspace, UiFieldControl::Fixed) => return UiPageMove::Nothing,
        (Key::Character('['), _) => UiFieldInput::Step(-1),
        (Key::Character(']'), _) => UiFieldInput::Step(1),
        (Key::Backspace, _) => UiFieldInput::Clear,
        (Key::Enter, UiFieldControl::Choice { .. }) => {
            return picked(details, name).unwrap_or(UiPageMove::Nothing)
        }
        (Key::Enter, UiFieldControl::Toggle { .. }) => UiFieldInput::Flip,
        (Key::Enter, UiFieldControl::OwnEditor) => {
            return match own_editor_of(field) {
                Some(edited) => UiPageMove::Open(PageAddress::OwnEditor(edited)),
                None => UiPageMove::NotBuilt(Focus::Field(name.clone()), field.label.clone()),
            }
        }
        (
            Key::Enter,
            UiFieldControl::Gauge { .. }
            | UiFieldControl::Stepped
            | UiFieldControl::Typed
            | UiFieldControl::TextArea(_)
            | UiFieldControl::Prompted,
        ) => UiFieldInput::Prompt,
        (_, UiFieldControl::Gauge { .. } | UiFieldControl::Stepped) => match digit_of(key) {
            Some(digit) => UiFieldInput::Digit(digit),
            None => return UiPageMove::Nothing,
        },
        _ => return UiPageMove::Nothing,
    };
    edit(name, input)
}

/// Whether `[` and `]` step a field: a gauge, a stepped value, a choice and a switch, where it is not locked.
pub(crate) fn can_step(field: &UiFieldDescription) -> bool {
    let is_stepped = matches!(
        &field.control,
        UiFieldControl::Gauge { .. }
            | UiFieldControl::Stepped
            | UiFieldControl::Choice { .. }
            | UiFieldControl::Toggle { .. }
    );
    is_stepped && !field.is_locked
}

/// The setting a field edits on a page of its own, where the model declares that page; none for any other field.
fn own_editor_of(field: &UiFieldDescription) -> Option<EditedSetting> {
    let (rows, setting) = field.subject.as_ref()?.row()?;
    OwnEditor::of(setting)?;
    Some(EditedSetting { rows: rows.clone(), setting })
}

/// The digit a key types; none for any other key.
fn digit_of(key: Key) -> Option<char> {
    key.character().filter(char::is_ascii_digit)
}

/// What a key does where the cursor is.
fn press(
    details: &UiDetailsDescription,
    visit: &mut PageVisit,
    current: Option<&Focus>,
    key: Key,
) -> UiPageMove {
    match (key, current) {
        (Key::Up | Key::Down | Key::Left | Key::Right, Some(Focus::Field(id)))
            if places_above_tabs(details).contains(&Focus::Field(id.clone())) =>
        {
            from_above_tabs(details, id, key)
        }
        (Key::Up | Key::Down | Key::Left | Key::Right, Some(place))
            if row_of_patterns(details).contains(place) =>
        {
            from_row_of_patterns(details, place, key)
        }
        (Key::Up | Key::Down | Key::Left | Key::Right, Some(place))
            if opens_window(details, place) =>
        {
            from_window_button(details, place, key)
        }
        (Key::Up | Key::Down | Key::Left | Key::Right, Some(Focus::Field(id))) => {
            from_settings(details, id, key)
        }
        (Key::Up | Key::Down | Key::Left | Key::Right, Some(Focus::Tab(name))) => {
            from_tab(details, visit, *name, key)
        }
        (Key::Up | Key::Down, _) => step_along(&details_stops(details), current, key),
        (Key::Left | Key::Right, Some(place @ Focus::Button(_))) => {
            let beside = place_beside(&foot_buttons(details), place, key);
            beside.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
        }
        (Key::Left | Key::Right, Some(place @ Focus::BoxButton(_))) => {
            let beside = place_beside(&box_buttons(details), place, key);
            beside.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
        }
        (Key::Enter, Some(place @ Focus::Button(command))) => {
            UiPageMove::Act(place.clone(), *command)
        }
        (Key::Enter, Some(place @ (Focus::Row(_) | Focus::NewItem))) => pressed_in_row(place),
        (Key::Backspace, Some(place @ Focus::Row(_))) => UiPageMove::RemovePattern(place.clone()),
        (_, Some(Focus::Field(name))) => field_key(details, name, key),
        // On a part's tile the keys change the part's type.
        (_, Some(Focus::Tab(name))) => {
            let type_of_part = details.type_of_tab(*name).and_then(UiFieldDescription::id);
            type_of_part.map_or(UiPageMove::Nothing, |id| field_key(details, id, key))
        }
        _ => UiPageMove::Nothing,
    }
}

/// What ENTER and a click do in the row of a clip's patterns: the button at its end adds a pattern, and a name chooses its
/// pattern.
fn pressed_in_row(place: &Focus) -> UiPageMove {
    match place {
        Focus::NewItem => UiPageMove::AddPattern,
        _ => UiPageMove::ChoosePattern(place.clone()),
    }
}

/// Every place of the row of a clip's patterns, from the left.
fn row_of_patterns(details: &UiDetailsDescription) -> Vec<Focus> {
    let row = details.pattern_row.as_ref().map(UiPatternRow::places).unwrap_or_default();
    row.into_iter().map(|(_, place)| place).collect()
}

/// Whether a place is one of the buttons that open windows.
fn opens_window(details: &UiDetailsDescription, place: &Focus) -> bool {
    details.button_rows().concat().contains(place)
}

/// Whether a place is a button that opens a window, or one in the row of a clip's patterns.
fn is_button_over_page(details: &UiDetailsDescription, place: &Focus) -> bool {
    matches!(place, Focus::Button(_))
        && (opens_window(details, place) || row_of_patterns(details).contains(place))
}

/// The place beside another in a row of places; none at either end.
fn place_beside(row: &[Focus], place: &Focus, key: Key) -> Option<Focus> {
    let by = if key == Key::Left { BACK_ONE } else { ON_ONE };
    let at = row.iter().position(|each| each == place)?;
    row.get(at.checked_add_signed(by)?).cloned()
}

/// Where an arrow goes from the row of a clip's patterns: along it, up to the tab shown, or down to the first field over
/// the notes.
fn from_row_of_patterns(details: &UiDetailsDescription, place: &Focus, key: Key) -> UiPageMove {
    let reached = match key {
        Key::Up => return tab_shown(details),
        Key::Down => upper_left_field(details).map(Focus::Field),
        _ => place_beside(&row_of_patterns(details), place, key),
    };
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Where an arrow goes from a button that opens a window: along its row, from the first back to what is at its left; to
/// the button above or below; and down from the lowest row to what is under it.
fn from_window_button(details: &UiDetailsDescription, place: &Focus, key: Key) -> UiPageMove {
    let rows = details.button_rows();
    let Some(row) = rows.iter().position(|row| row.contains(place)) else {
        return UiPageMove::Nothing;
    };
    let column = rows[row].iter().position(|each| each == place).unwrap_or(0);
    let in_row = |row: &Vec<Focus>| row.get(column).or(row.last()).cloned();
    let reached = match key {
        Key::Up => row.checked_sub(1).and_then(|above| in_row(&rows[above])),
        Key::Down => rows.get(row + 1).and_then(in_row),
        _ => place_beside(&rows[row], place, key),
    };
    match (reached, key) {
        (Some(reached), _) => UiPageMove::Cursor(reached),
        (None, Key::Left) => left_of_buttons(details),
        (None, Key::Down) => under_buttons(details),
        (None, _) => UiPageMove::Nothing,
    }
}

/// Where Left from the first button of a row goes: to the last field of the line above the tabs, else to the tab shown.
fn left_of_buttons(details: &UiDetailsDescription) -> UiPageMove {
    let last = places_above_tabs(details).pop();
    last.map_or_else(|| tab_shown(details), UiPageMove::Cursor)
}

/// Where Down from the buttons goes: to the tab shown, where they are above the tabs, else to what is under the tabs.
fn under_buttons(details: &UiDetailsDescription) -> UiPageMove {
    match tab_shown(details) {
        tab @ UiPageMove::Cursor(_) if details.has_buttons_above() => tab,
        _ => first_under_tabs(details),
    }
}

/// The first place under the tabs that Up and Down move over.
fn first_under_tabs(details: &UiDetailsDescription) -> UiPageMove {
    let above = places_above_tabs(details);
    let is_under = |place: &Focus| !matches!(place, Focus::Tab(_)) && !above.contains(place);
    let first = details_stops(details).into_iter().find(is_under);
    first.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Where an arrow goes from a tab: along the tabs, showing the one beside it, and from the last on to the buttons where
/// they are at its right; down into what is under the tabs, or up to the fields above them.
fn from_tab(
    details: &UiDetailsDescription,
    visit: &mut PageVisit,
    name: TabName,
    key: Key,
) -> UiPageMove {
    let shown = match key {
        Key::Left => beside(details, visit, name, BACK_ONE),
        Key::Right => beside(details, visit, name, ON_ONE),
        Key::Down => return first_under_tabs(details),
        _ => return first_above_tabs(details),
    };
    let is_toward_buttons = key == Key::Right && !details.has_buttons_above();
    let button = || first_button(details).filter(|_| is_toward_buttons);
    let reached = shown.map(Focus::Tab).or_else(button);
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Where an arrow goes from a field under the tabs: to the field that way, else past the end of the settings.
fn from_settings(details: &UiDetailsDescription, id: &FieldId, key: Key) -> UiPageMove {
    match field_toward(details, id, key) {
        Some(reached) => UiPageMove::Cursor(Focus::Field(reached)),
        None if key == Key::Up => above_the_fields(details),
        None if key == Key::Down => row_under(details),
        None => UiPageMove::Nothing,
    }
}

/// Where Down from the lowest field goes: the first button at the foot of the tab's settings, as a plugin's Open, else
/// the row a setting is edited as under the page's fields, such as a draw's slots; nothing on a page with neither.
fn row_under(details: &UiDetailsDescription) -> UiPageMove {
    let first_button =
        details.tab_buttons.first().map(|placed| Focus::Button(placed.button.action));
    let has_row = details.grid.as_ref().is_some_and(|grid| grid.target.is_some());
    let row = has_row.then_some(Focus::GridCell);
    first_button.or(row).map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// The buttons at the foot of the tab's settings, from the left.
fn foot_buttons(details: &UiDetailsDescription) -> Vec<Focus> {
    details.tab_buttons.iter().map(|placed| placed.place().1).collect()
}

/// The buttons of the boxes under the notes, from the left.
fn box_buttons(details: &UiDetailsDescription) -> Vec<Focus> {
    let sections = details.box_buttons.iter().filter_map(|button| button.section);
    sections.map(Focus::BoxButton).collect()
}

/// The fields above the tabs, from the left.
fn places_above_tabs(details: &UiDetailsDescription) -> Vec<Focus> {
    let ids = details.fields_above_tabs().filter_map(UiFieldDescription::id);
    ids.cloned().map(Focus::Field).collect()
}

/// The first of the fields above the page's tabs.
fn first_above_tabs(details: &UiDetailsDescription) -> UiPageMove {
    let first = places_above_tabs(details).into_iter().next();
    first.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Where Up from a tab's topmost field goes: the drawing over the fields that has the cursor, such as a chord's lists;
/// the name of the pattern chosen in the row of a clip's patterns; the tab shown; or, on a page that shows no tabs, the
/// fields above or the first button of the row that tabs are in.
fn above_the_fields(details: &UiDetailsDescription) -> UiPageMove {
    if details.has_cursor_above_fields() {
        return UiPageMove::Cursor(Focus::GridCell);
    }
    let chosen = details.pattern_row.as_ref().and_then(UiPatternRow::chosen_place);
    if let Some(chosen) = chosen {
        return UiPageMove::Cursor(chosen);
    }
    let above = [tab_shown(details), first_above_tabs(details)];
    let button = || first_button(details).map(UiPageMove::Cursor);
    let place = above.into_iter().find(|place| *place != UiPageMove::Nothing);
    place.or_else(button).unwrap_or(UiPageMove::Nothing)
}

/// The first of the buttons that open windows; none on a page with none.
fn first_button(details: &UiDetailsDescription) -> Option<Focus> {
    details.button_rows().concat().into_iter().next()
}

/// Where an arrow goes from a field above the tabs: along them and on to the buttons at their right, or down to the tab
/// shown, or to the first field under them on a page that shows no tabs.
fn from_above_tabs(details: &UiDetailsDescription, id: &FieldId, key: Key) -> UiPageMove {
    let beside = || place_beside(&places_above_tabs(details), &Focus::Field(id.clone()), key);
    let reached = match key {
        Key::Left => beside(),
        Key::Right => beside().or_else(|| first_button(details)),
        Key::Down => match tab_shown(details) {
            UiPageMove::Cursor(tab) => Some(tab),
            _ => upper_left_field(details).map(Focus::Field),
        },
        _ => None,
    };
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Show a tab by its name, the visit remembering it; false where the page has none by that name.
pub(crate) fn show(details: &UiDetailsDescription, visit: &mut PageVisit, name: TabName) -> bool {
    let is_shown = details.tabs.labels.iter().any(|tab| tab.name == Some(name));
    if is_shown {
        visit.show_tab(Some(name));
    }
    is_shown
}

/// Show the tab a step back or on from the tab shown, past either end round to the other (the page's Next tab, Tab and
/// Shift+Tab); false on a page without tabs.
pub(crate) fn show_tab_round(
    details: &UiDetailsDescription,
    visit: &mut PageVisit,
    by: isize,
) -> bool {
    let row = &details.tabs.labels;
    let shown = row.iter().position(|tab| tab.is_chosen);
    let next = shown.and_then(|at| row.get(place_round(at, by, row.len()))?.name);
    next.is_some_and(|name| show(details, visit, name))
}

/// Show the tab a number of places before or after a tab, and say its name; none past either end.
fn beside(
    details: &UiDetailsDescription,
    visit: &mut PageVisit,
    name: TabName,
    by: isize,
) -> Option<TabName> {
    let is_it = |tab: &UiTabLabel| tab.name == Some(name);
    let row = &details.tabs.labels;
    let at = row.iter().position(is_it)?;
    let next = row.get(at.checked_add_signed(by)?)?.name?;
    show(details, visit, next).then_some(next)
}

#[cfg(test)]
mod tests {
    use llamatron_model::commands::command::Command;
    use llamatron_model::objects::pattern::kit_lanes::LANES;
    use llamatron_session::input::key::Key;
    use llamatron_strings::labels::{MSG_NAME_LABEL, MSG_STEPS_SHORT_LABEL};

    use crate::description::subwindow::UiSubwindowDescription;
    use crate::testing::constants::TEST_SCENE;
    use crate::testing::UiDescriptionReader;
    use crate::window::input::UiClickCount;
    use crate::window::kit_keys_tests::kit;
    use crate::window::roll_keys_tests::cursor_cell;

    /// A scene's page drawn from the set keeps the tab it shows itself: Tab and Shift+Tab show the tab after and before, a
    /// click on a tab shows it, and the page stays on it while the cursor moves.
    #[test]
    fn a_live_page_moves_between_its_tabs_by_key_and_by_click() {
        let mut reader = UiDescriptionReader::new();
        reader.click(TEST_SCENE, UiClickCount::Double);
        let first = reader.chosen_tab().map(str::to_string);
        reader.press(Key::Tab);
        let second = reader.chosen_tab().map(str::to_string);
        assert_ne!(second, first, "Tab shows the next tab");
        reader.press(Key::ShiftTab);
        assert_eq!(
            reader.chosen_tab().map(str::to_string),
            first,
            "Shift+Tab shows the tab before"
        );
        let last =
            reader.details().and_then(|page| page.tabs.labels.last()).map(|tab| tab.title.clone());
        let last = last.expect("the scene's page has tabs");
        reader.click(&last, UiClickCount::Single);
        assert_eq!(reader.chosen_tab(), Some(last.as_str()), "a click shows its tab");
    }

    #[test]
    fn pgdn_on_a_kits_grid_goes_to_the_lanes_and_on_its_fields_scrolls() {
        let mut reader = kit();
        let step = cursor_cell(&reader).1;
        let command =
            |reader: &UiDescriptionReader| reader.window().dispatcher().command_for(Key::PageDown);
        reader.arrow_to(Key::PageDown, (LANES[0].label(), step));
        assert_eq!(command(&reader), Some(Command::Section), "PgDn is the kit's own");
        reader.click(MSG_STEPS_SHORT_LABEL, UiClickCount::Single);
        assert_eq!(command(&reader), Some(Command::Scroll), "on the fields PgDn scrolls");
    }

    #[test]
    fn a_double_click_on_a_typed_field_opens_its_box_as_enter_does() {
        let mut reader = UiDescriptionReader::new();
        reader.click(TEST_SCENE, UiClickCount::Double);
        reader.click(MSG_NAME_LABEL, UiClickCount::Double);
        let is_box = |reader: &UiDescriptionReader| {
            let open = reader.subwindow();
            matches!(open, Some(UiSubwindowDescription::Open { text_box: Some(_), .. }))
        };
        assert!(is_box(&reader), "the double click opens the box");
        reader.press(Key::Escape);
        reader.press(Key::Enter);
        assert!(is_box(&reader), "as ENTER does");
    }
}
