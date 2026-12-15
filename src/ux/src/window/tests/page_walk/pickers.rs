// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every choice field's picker on a tab: it opens on a click and on ENTER, under the field, listing the field's
//! choices, its cursor and its mark on the field's current choice; Down moves its cursor; ESC closes it; ENTER closes
//! it, never saying choosing is not built.

use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_NOT_BUILT;

use super::UiPageWalk;
use crate::description::details::{UiFieldChoices, UiFieldControl};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::testing::{subwindow_marks, subwindow_rows};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;
use crate::window::targets::UiTargetId;

/// What an open picker shows: the target it stands under, its rows, and its cursor's and its mark's rows.
type UiShownPicker = (Option<UiTargetId>, Vec<String>, (Option<String>, Option<String>));

fn shown_picker(walk: &UiPageWalk) -> UiShownPicker {
    let subwindow = &walk.window.subwindow;
    let anchor = match subwindow {
        UiSubwindowDescription::Dropdown { anchor: UiDropdownAnchor::Target(anchor), .. } => {
            Some(*anchor)
        }
        _ => None,
    };
    (anchor, subwindow_rows(subwindow), subwindow_marks(subwindow))
}

pub(super) fn walk(walk: &mut UiPageWalk, _: &UiPageAddress) {
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else { return };
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let choices: Vec<(UiCursorPlace, String, Option<UiFieldChoices>)> = columns
        .flat_map(|column| {
            column.fields.iter().filter_map(|field| match &field.control {
                UiFieldControl::Choice { choices } => Some((
                    UiCursorPlace::Field(column.name_of(field)),
                    field.label.clone(),
                    choices.clone(),
                )),
                _ => None,
            })
        })
        .collect();
    for (place, label, choices) in choices {
        let Some(choices) = choices else {
            walk.problem(&format!("{label}'s choices were not read"));
            continue;
        };
        picker_problem(walk, &place, &label, &choices);
    }
}

/// What goes wrong with one choice field's picker.
fn picker_problem(
    walk: &mut UiPageWalk,
    place: &UiCursorPlace,
    label: &str,
    choices: &UiFieldChoices,
) {
    let names: Vec<String> = choices.choices.iter().map(|choice| choice.name.clone()).collect();
    let at = usize::try_from(choices.current).unwrap_or_default();
    let current = names.get(at).cloned();
    let below = names.get((at + 1).min(names.len().saturating_sub(1))).cloned();
    let expected = (walk.target(place), names, (current.clone(), current));
    let change = walk.begin(format!("picking in {label}'s picker"));
    walk.click_place(place, UiClickCount::Single);
    let on_click = shown_picker(walk);
    walk.press(Key::Escape);
    walk.press(Key::Enter);
    let on_enter = shown_picker(walk);
    walk.press(Key::Down);
    let moved = subwindow_marks(&walk.window.subwindow).0;
    walk.press(Key::Enter);
    let not_built = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, label.into())]);
    let said = walk.window.notice.text.clone();
    // ENTER on a row that adds, such as a new song, asks its name next.
    let is_closed = walk.window.picker.is_none();
    walk.close_subwindow();
    walk.take_back(change);
    let is_right = on_click == expected && on_enter == expected;
    if !is_right || moved != below || !is_closed || said == not_built {
        walk.problem(&format!(
            "{label}: on a click {on_click:?}, on ENTER {on_enter:?}, not {expected:?}; Down to {moved:?}, then {said:?}"
        ));
    }
}
