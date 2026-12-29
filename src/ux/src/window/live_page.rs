// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key or a click does on a page drawn from the open set, the page's tab stored on its visit: from a field the
//! arrows move by where the fields are, Up from one with nothing above it going to the tab shown, and from the tabs to
//! the fields above them, where the page has any, and Down from one with nothing under it into the row edited under the
//! fields; elsewhere Up and Down move along the page's places, and Left and Right along its row of tabs, showing each, as
//! Next tab's Tab and Shift+Tab show the tab after or before; ENTER and a click on a choice field open its picker where
//! its choices are known; ENTER and a double
//! click on a row of a clip's patterns open that pattern. On a field, `[` and `]` step it, `Bksp` clears it, digits
//! type a number, a click with the secondary button does what `Bksp` does, ENTER, Space or a click on its square (the page's Toggle) flips a switch, ENTER and a double click on
//! a gauge open the box a value is typed in, and a drag moves a gauge (`field_edit`). The type of a part whose tile shows
//! it, as a filter's, is a field too: a click on it shows the part's settings and opens its picker, the cursor on the
//! tile, where the same keys change it. A click on a section's heading opens or closes it. The cursor on the name of a tab's item, such as a kit's voice, chooses that item, and a key that
//! brings the cursor to the names from elsewhere on the tab goes to the item chosen.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::own_editors::{EditedSetting, OwnEditor};
use llamatron_model::pages::page_tab::TabItemId;
use llamatron_session::commands::dispatcher::{place_round, BACK_ONE, ON_ONE};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiTabLabel,
};
use crate::window::field_arrows::{field_toward, upper_left_field};
use crate::window::field_edit::UiFieldInput;
use crate::window::input::UiClickCount;
use crate::window::page_moves::{
    details_stops, opened_from_list, picked, removed_from_list, step_along, tab_shown, UiPageMove,
};
use crate::window::targets::UiTargetTable;
use crate::window::UiPageInput;

/// What an input does on a live page as it is described, its cursor where the description puts it; a tab's item the
/// cursor goes to is chosen, its columns shown beside.
pub fn perform_on_live(
    details: &UiDetailsDescription,
    visit: &mut PageVisit,
    input: &UiPageInput,
) -> UiPageMove {
    let mut done = move_of(details, visit, input);
    if let UiPageMove::Cursor(Focus::Field(FieldId::Item(item))) = &mut done {
        if matches!(input, UiPageInput::Key(_)) && !is_on_item(details) {
            *item = shown_item(details, visit).unwrap_or_else(|| item.clone());
        }
        visit.choose_item(item.clone());
    }
    done
}

/// Whether the cursor is among the tab's items: on the name of one, or on the row that adds one.
fn is_on_item(details: &UiDetailsDescription) -> bool {
    let table = UiTargetTable::of(details.places());
    let place = details.cursor.and_then(|target| table.place(target));
    matches!(place, Some(Focus::Field(FieldId::Item(_) | FieldId::NewItem)))
}

/// The item a person chose on the tab shown, where the tab lists it.
fn shown_item(details: &UiDetailsDescription, visit: &PageVisit) -> Option<TabItemId> {
    let is_listed = |item: &&TabItemId| details.field(&FieldId::Item((*item).clone())).is_some();
    visit.chosen_items().iter().find(is_listed).cloned()
}

/// What an input does on a live page, before what the cursor's going chooses.
fn move_of(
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
        // One click on a heading that opens and closes does so, as ENTER does; the second of a double click is let be.
        UiPageInput::Click(place @ Focus::Section(_), UiClickCount::Single) => {
            UiPageMove::Act(place.clone(), Command::OpenOrCloseSection)
        }
        UiPageInput::Click(Focus::Field(name), UiClickCount::Single)
            if *name != FieldId::NewItem =>
        {
            picked(details, name)
                .unwrap_or_else(|| UiPageMove::Cursor(details.cursor_place_of(name)))
        }
        UiPageInput::Click(Focus::Field(name), UiClickCount::Double) => {
            field_key(details, name, Key::Enter)
        }
        UiPageInput::Click(
            place @ (Focus::Row(_) | Focus::NewItem | Focus::Field(FieldId::NewItem)),
            clicks,
        ) => {
            match opened_from_list(details, place) {
                // One click on the row that adds to the list adds, as a `+` of Arrange does; two open any other row.
                UiPageMove::AddRow => UiPageMove::AddRow,
                opening if *clicks == UiClickCount::Double => opening,
                _ => UiPageMove::Cursor(place.clone()),
            }
        }
        // The name of a group of settings leads to its first field and leaves it as it is.
        UiPageInput::Click(Focus::SettingsGroup(first), _) => {
            UiPageMove::Cursor(Focus::Field(first.clone()))
        }
        UiPageInput::Click(place, _) => UiPageMove::Cursor(place.clone()),
        // A click with the secondary button gives a field's value back, as Bksp does (2550 B); nowhere else.
        UiPageInput::SecondaryClick(Focus::Field(name)) => field_key(details, name, Key::Backspace),
        UiPageInput::SecondaryClick(_) => UiPageMove::Nothing,
        UiPageInput::Drag(Focus::Field(name), step) => edit(name, UiFieldInput::Drag(*step)),
        UiPageInput::Drag(..) => UiPageMove::Nothing,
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
    let input = match (key, changed_as(field)) {
        // An item has nothing typed to give back: it goes from its list.
        (Key::Backspace, UiFieldControl::Fixed) => {
            return removed_from_list(details, &Focus::Field(name.clone()))
        }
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

/// The control the keys change a field by: a list's item shows a gauge of its number and is changed by none, as an item
/// with a fixed name.
fn changed_as(field: &UiFieldDescription) -> &UiFieldControl {
    match (field.id(), &field.control) {
        (Some(FieldId::Item(_)), UiFieldControl::Gauge { .. }) => &UiFieldControl::Fixed,
        (_, control) => control,
    }
}

/// Whether `[` and `]` step a field: a gauge, a stepped value, a choice and a switch, where it is not locked.
pub(crate) fn can_step(field: &UiFieldDescription) -> bool {
    let is_stepped = matches!(
        changed_as(field),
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
    let by = if key == Key::Left { BACK_ONE } else { ON_ONE };
    match (key, current) {
        (Key::Up | Key::Down | Key::Left | Key::Right, Some(Focus::Field(id)))
            if places_above_tabs(details).contains(&Focus::Field(id.clone())) =>
        {
            from_above_tabs(details, id, key)
        }
        (
            Key::Up | Key::Down | Key::Left | Key::Right,
            Some(place @ (Focus::Field(_) | Focus::Row(_) | Focus::NewItem)),
        ) => from_settings(details, place, key),
        (Key::Up, Some(Focus::Tab(_))) => first_above_tabs(details),
        (Key::Up | Key::Down, _) => step_along(&details_stops(details), current, key),
        (Key::Left | Key::Right, Some(Focus::Tab(name))) => beside(details, visit, *name, by)
            .map_or(UiPageMove::Nothing, |name| UiPageMove::Cursor(Focus::Tab(name))),
        (Key::Left | Key::Right, Some(Focus::Button(command))) => {
            button_beside(details, *command, by)
        }
        (Key::Enter, Some(place @ Focus::Button(command))) => {
            UiPageMove::Act(place.clone(), *command)
        }
        (
            Key::Enter,
            Some(place @ (Focus::Row(_) | Focus::NewItem | Focus::Field(FieldId::NewItem))),
        ) => opened_from_list(details, place),
        (Key::Backspace, Some(place @ Focus::Row(_))) => removed_from_list(details, place),
        (_, Some(Focus::Field(name))) => field_key(details, name, key),
        // On a part's tile the keys change the part's type.
        (_, Some(Focus::Tab(name))) => {
            let type_of_part = details.type_of_tab(*name).and_then(UiFieldDescription::id);
            type_of_part.map_or(UiPageMove::Nothing, |id| field_key(details, id, key))
        }
        _ => UiPageMove::Nothing,
    }
}

/// Where an arrow goes from a field or a list's row under the tabs: to the field or row that way, else past the end of
/// the settings.
fn from_settings(details: &UiDetailsDescription, place: &Focus, key: Key) -> UiPageMove {
    match field_toward(details, place, key) {
        Some(reached) => UiPageMove::Cursor(reached),
        None if key == Key::Up => above_the_tab(details),
        None if key == Key::Down => row_under(details),
        None => UiPageMove::Nothing,
    }
}

/// Where Down from the lowest field goes: the first button at the foot of the tab's settings, as a plugin's Open, else
/// the row a setting is edited as under the page's fields, such as a draw's slots; nothing on a page with neither.
fn row_under(details: &UiDetailsDescription) -> UiPageMove {
    let first_button =
        details.tab_buttons.first().map(|placed| Focus::Button(placed.button.action));
    let mut places = details.places().into_iter().map(|(_, place)| place);
    let grid = || places.find(|place| *place == Focus::GridCell);
    first_button.or_else(grid).map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// The button beside one at the foot of the tab's settings, by how many places on; nothing at either end.
fn button_beside(details: &UiDetailsDescription, command: Command, by: isize) -> UiPageMove {
    let buttons: Vec<Command> =
        details.tab_buttons.iter().map(|placed| placed.button.action).collect();
    let at = buttons.iter().position(|each| *each == command);
    let reached = at.and_then(|at| buttons.get(at.checked_add_signed(by)?));
    reached.map_or(UiPageMove::Nothing, |command| UiPageMove::Cursor(Focus::Button(*command)))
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

/// Where Up from a tab's topmost field goes: the tab shown, or the fields above on a page that shows no tabs.
fn above_the_tab(details: &UiDetailsDescription) -> UiPageMove {
    match tab_shown(details) {
        UiPageMove::Nothing => first_above_tabs(details),
        shown => shown,
    }
}

/// Where an arrow goes from a field above the tabs: along them, or down to the tab shown, or to the first field under
/// them on a page that shows no tabs.
fn from_above_tabs(details: &UiDetailsDescription, id: &FieldId, key: Key) -> UiPageMove {
    let reached = match key {
        Key::Left | Key::Right => {
            let by = if key == Key::Left { BACK_ONE } else { ON_ONE };
            let line = places_above_tabs(details);
            let at = line.iter().position(|place| *place == Focus::Field(id.clone()));
            at.and_then(|at| line.get(at.checked_add_signed(by)?).cloned())
        }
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
    use llamatron_model::constants::tabs;
    use llamatron_session::input::key::Key;
    use llamatron_session::navigation::focus::Focus;

    use crate::testing::constants::TEST_SCENE;
    use crate::testing::UiDescriptionReader;
    use crate::window::input::UiClickCount;
    use crate::window::pattern_edits_tests::{
        down_into_drawing, melodic_pattern, on_pattern, press, wizard_song,
    };
    use crate::window::pattern_keys_tests::cursor_row;

    /// The most presses of Up a walk from a pattern's steps to its fields takes.
    const MOST_UPS: usize = 64;

    /// A scene's page drawn from the set keeps the tab it shows itself: Tab and Shift+Tab show the tab after and before, a
    /// click on a tab shows it, and the page stays on it while the cursor moves.
    #[test]
    fn a_live_page_moves_between_its_tabs_by_key_and_by_click() {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.click(TEST_SCENE, UiClickCount::Double));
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
        assert!(reader.click(&last, UiClickCount::Single));
        assert_eq!(reader.chosen_tab(), Some(last.as_str()), "a click shows its tab");
    }

    /// On a pattern's steps PgDn goes to the next section, the Grid tab staying shown; on its fields over the steps it
    /// scrolls the page and shows no other tab, the page's Tab showing its next tab (3660, 3678).
    #[test]
    fn pgdn_on_a_patterns_steps_goes_to_the_next_section_and_never_shows_another_tab() {
        let name = melodic_pattern(&wizard_song());
        let mut window = on_pattern(&name);
        down_into_drawing(&mut window, tabs::GRID);
        let (row, _) = cursor_row(&window);
        press(&mut window, &[Key::PageDown]);
        let visit = window.session.navigation.trail().top();
        assert_eq!(visit.tab, Some(tabs::GRID), "the Grid stays shown");
        assert_ne!(cursor_row(&window).0, row, "PgDn goes to the next section");
        let goes_on = window.dispatcher().command_for(Key::PageDown);
        assert_eq!(goes_on, Some(Command::Section), "PgDn is the Grid's own");
        for _ in 0..MOST_UPS {
            if matches!(window.session.navigation.trail().top().cursor, Some(Focus::Field(_))) {
                break;
            }
            press(&mut window, &[Key::Up]);
        }
        assert!(matches!(window.session.navigation.trail().top().cursor, Some(Focus::Field(_))));
        let scrolls = window.dispatcher().command_for(Key::PageDown);
        assert_eq!(scrolls, Some(Command::Scroll), "on the fields PgDn scrolls");
        press(&mut window, &[Key::PageDown]);
        assert_eq!(window.session.navigation.trail().top().tab, Some(tabs::GRID), "no other tab");
        press(&mut window, &[Key::Tab]);
        assert_ne!(window.session.navigation.trail().top().tab, Some(tabs::GRID), "Tab's next tab");
    }
}
