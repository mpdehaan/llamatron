// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every word a track's page shows is filled in: on every tab of either side of each of the tests' set's tracks, each
//! choice of every field of choices is chosen in its picker as a person chooses it, so that every engine, every part's
//! type, every effect and every generator a registry holds is shown, and no label or value still holds a template's
//! field, such as "{number}".

use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::template::FIELD_OPENING;

use crate::description::details::{UiDetailsDescription, UiFieldControl, UiTabLabel};
use crate::description::page::UiPageDescription;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// A field of choices the page shows: its identity, the names of its choices and the one it shows.
struct UiChoiceField {
    id: FieldId,
    choices: Vec<String>,
    current: String,
}

/// The fields of choices the page shows.
fn choice_fields(reader: &UiDescriptionReader) -> Vec<UiChoiceField> {
    let Some(page) = reader.details() else { return Vec::new() };
    page.fields()
        .filter_map(|field| {
            let UiFieldControl::Choice { choices: Some(shown) } = &field.control else {
                return None;
            };
            let choices: Vec<String> =
                shown.choices.iter().map(|choice| choice.name.clone()).collect();
            let current = choices.get(shown.current)?.clone();
            Some(UiChoiceField { id: field.id()?.clone(), choices, current })
        })
        .collect()
}

/// A choice of a field chosen in its picker, as a person chooses it; false where the field or the choice is not shown.
fn choose(reader: &mut UiDescriptionReader, field: &FieldId, choice: &str) -> bool {
    if !reader.click_place(&Focus::Field(field.clone()), UiClickCount::Single) {
        return false;
    }
    let is_chosen = reader.click_subwindow_row(choice);
    if !is_chosen {
        reader.press(Key::Escape);
    }
    is_chosen
}

/// The page's lines that still hold a template's field, each after where it was shown.
fn unfilled_lines(reader: &UiDescriptionReader, place: &str) -> Vec<String> {
    let text = reader.details_text();
    let unfilled = text.lines().filter(|line| line.contains(FIELD_OPENING));
    unfilled.map(|line| format!("{place}: {line}")).collect()
}

/// Each choice of every field of choices on the tab shown, chosen in turn in its picker, the page read after each; each
/// field then given back the choice it showed, so that the tabs an engine shows stay.
fn choose_every_choice(reader: &mut UiDescriptionReader, tab: &str, unfilled: &mut Vec<String>) {
    for field in choice_fields(reader) {
        for choice in &field.choices {
            if choose(reader, &field.id, choice) {
                let place = format!("{tab}, {:?} {choice}", field.id);
                unfilled.extend(unfilled_lines(reader, &place));
            }
        }
        choose(reader, &field.id, &field.current);
    }
}

#[test]
fn no_label_or_value_of_any_engine_part_effect_or_generator_holds_a_template_field() {
    let reader = UiDescriptionReader::new();
    let Some(UiPageDescription::Arrange(arrange)) = reader.page() else {
        panic!("the window starts on Arrange")
    };
    let tracks: Vec<String> = arrange.tracks().map(|track| track.name.clone()).collect();
    assert!(!tracks.is_empty(), "the tests' set has tracks");
    let mut unfilled = Vec::new();
    for track in tracks {
        for half in TrackHalf::ALL {
            let mut reader = UiDescriptionReader::new();
            let place = reader.header_half(&track, half).expect("the track's header");
            assert!(reader.click_place(&place, UiClickCount::Double), "{track} opens its page");
            choose_on_every_tab(&mut reader, &format!("{track} {half:?}"), &mut unfilled);
        }
    }
    unfilled.dedup();
    assert!(unfilled.is_empty(), "{unfilled:#?}");
}

/// The titles of the page's sides or tabs.
fn titles(
    reader: &UiDescriptionReader,
    shown: fn(&UiDetailsDescription) -> &Vec<UiTabLabel>,
) -> Vec<String> {
    let page = reader.details();
    page.map(|page| shown(page).iter().map(|tab| tab.title.clone()).collect()).unwrap_or_default()
}

/// Every choice chosen on each tab of the side shown, each tab clicked in turn.
fn choose_on_every_tab(reader: &mut UiDescriptionReader, side: &str, unfilled: &mut Vec<String>) {
    for tab in titles(reader, |page| &page.tabs.labels) {
        if reader.click(&tab, UiClickCount::Single) {
            choose_every_choice(reader, &format!("{side} {tab}"), unfilled);
        }
    }
}
