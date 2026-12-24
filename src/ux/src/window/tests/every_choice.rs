// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a track's page shows whatever is chosen on it: on every tab of either side of each of the tests' set's tracks,
//! each choice of every field of choices is chosen in its picker as a person chooses it, so that every engine, every
//! part's type, every effect and every generator of a registry is shown. No label or value still contains a template's
//! field, such as "{number}", and every list has its choices in their order, the song wizard's lists with them.

use std::collections::BTreeSet;

use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs::MUSICIAN;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::labels;
use llamatron_strings::template::FIELD_OPENING;
use llamatron_strings::text::song_wizard::MSG_WIZARD_GUITAR_TRACK;

use crate::description::details::{UiDetailsDescription, UiFieldControl, UiTabLabel};
use crate::description::page::UiPageDescription;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::song_wizard::{apply, open_wizard, show_tab, TABS};

/// The choices of the lists that have an order of their own, each as a list that has them all shows them: from the
/// least to the most, the shortest to the longest or the lowest to the highest.
const NATURAL_ORDERS: &[&str] = &[
    "none, low, medium, high",
    "low, medium, high, audio",
    "low, medium, high, very high",
    "none, some, often, plays in the gaps",
    "sparse, light, as written, busy, very busy",
    "low, as written, high",
    "short, as written, held",
    "whole, softer, thinned, head only, muted, hits",
    "none, quick, deep",
    "none, a little, a lot",
    "choppy, as written, flowing",
    "off, light, deep",
    "mono, half, wide",
    "soft, warm, hard, fold, wrap",
    "-1 oct, +5th, +1 oct, +2 oct",
    "asap, next bar, clip restart",
];
/// Lists of names with no order of their own, by name after the one that turns the thing off, where they have one.
const NAME_ORDERS: &[&str] = &[
    "off, pulse, saw, sine, square, triangle",
    "none, backbeat, downbeat, offbeats",
    "leave, double stop, octave, power chord, scale chord, third above",
    "dadgad, drop d, open d, open g, standard",
];
/// What is between two choices of an order.
const CHOICE_JOIN: &str = ", ";
/// What is between a choice's name and the name of the level its value comes from.
const SOURCE_OPENING: &str = " (from ";

/// What a walk does with the page it reads: the reader, and the words for where the walk is.
type UiVisit<'v> = &'v mut dyn FnMut(&UiDescriptionReader, &str);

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

/// The page's lines that still contain a template's field, each after where it was shown.
fn unfilled_lines(reader: &UiDescriptionReader, place: &str) -> Vec<String> {
    let text = reader.details_text();
    let unfilled = text.lines().filter(|line| line.contains(FIELD_OPENING));
    unfilled.map(|line| format!("{place}: {line}")).collect()
}

/// What a walk finds of the orders of the lists it reads.
#[derive(Default)]
struct UiListOrders {
    /// The orders a list has shown.
    met: BTreeSet<&'static str>,
    /// Each list that has every choice of an order and shows them in another, after where it was shown.
    wrong: BTreeSet<String>,
}

impl UiListOrders {
    /// The lists on the page read.
    fn read(&mut self, reader: &UiDescriptionReader, place: &str) {
        for field in choice_fields(reader) {
            let names: Vec<String> = field.choices.iter().map(|choice| name_of(choice)).collect();
            let orders = NATURAL_ORDERS.iter().chain(NAME_ORDERS);
            let met: Vec<(&str, bool)> =
                orders.filter_map(|order| Some((*order, is_listed_in(order, &names)?))).collect();
            self.met.extend(met.iter().map(|(order, _)| order));
            if met.iter().any(|(_, is_in_order)| !is_in_order) {
                self.wrong.insert(format!("{place}, {:?}: {names:?}", field.id));
            }
        }
    }
}

/// Whether a list shows the choices of an order in it; None where the list does not have them all.
fn is_listed_in(order: &str, names: &[String]) -> Option<bool> {
    let place_of = |word: &str| names.iter().position(|name| name == word);
    let places: Option<Vec<usize>> = order.split(CHOICE_JOIN).map(place_of).collect();
    Some(places?.is_sorted())
}

/// A choice's name in small letters, without the level its value comes from.
fn name_of(choice: &str) -> String {
    choice.split(SOURCE_OPENING).next().unwrap_or_default().to_lowercase()
}

/// Each choice of every field of choices on the tab shown, chosen in turn in its picker, the page visited after each;
/// each field then given back the choice it showed, so that the tabs an engine shows stay.
fn choose_every_choice(reader: &mut UiDescriptionReader, tab: &str, visit: UiVisit<'_>) {
    for field in choice_fields(reader) {
        for choice in &field.choices {
            if choose(reader, &field.id, choice) {
                visit(reader, &format!("{tab}, {:?} {choice}", field.id));
            }
        }
        choose(reader, &field.id, &field.current);
    }
}

/// Every choice of every field of choices of every track's pages chosen, the page visited after each.
fn choose_on_every_track(visit: UiVisit<'_>) {
    let reader = UiDescriptionReader::new();
    let Some(UiPageDescription::Arrange(arrange)) = reader.page() else {
        panic!("the window starts on Arrange")
    };
    let tracks: Vec<String> = arrange.tracks().map(|track| track.name.clone()).collect();
    assert!(!tracks.is_empty(), "the tests' set has tracks");
    for track in tracks {
        for half in TrackHalf::ALL {
            let mut reader = UiDescriptionReader::new();
            let place = reader.header_half(&track, half).expect("the track's header");
            assert!(reader.click_place(&place, UiClickCount::Double), "{track} opens its page");
            choose_on_every_tab(&mut reader, &format!("{track} {half:?}"), visit);
        }
    }
}

#[test]
fn no_label_or_value_of_any_engine_part_effect_or_generator_holds_a_template_field() {
    let mut unfilled = Vec::new();
    choose_on_every_track(&mut |reader, place| unfilled.extend(unfilled_lines(reader, place)));
    unfilled.dedup();
    assert!(unfilled.is_empty(), "{unfilled:#?}");
}

#[test]
fn every_list_shows_its_choices_in_their_own_order_or_by_name() {
    let mut orders = UiListOrders::default();
    choose_on_every_track(&mut |reader, place| orders.read(reader, place));
    let mut reader = open_wizard();
    for tab in TABS {
        show_tab(&mut reader, tab);
        orders.read(&reader, tab);
        for item in reader.tab_items() {
            assert!(reader.click_tab_item(&item));
            orders.read(&reader, &item);
        }
    }
    apply(&mut reader);
    let guitar = reader.header_half(MSG_WIZARD_GUITAR_TRACK, TrackHalf::Track);
    assert!(reader.click_place(&guitar.expect("the guitar's header"), UiClickCount::Double));
    show_tab(&mut reader, &MUSICIAN.label());
    orders.read(&reader, "the guitar's Musician");
    let mut reader = UiDescriptionReader::new();
    reader.send(super::choose(Command::SetSettings));
    assert!(reader.click(labels::MSG_SONG_TAB, UiClickCount::Single), "the song's page");
    orders.read(&reader, labels::MSG_ACTIVE_SONG_LABEL);
    assert!(orders.wrong.is_empty(), "{:#?}", orders.wrong);
    let every = NATURAL_ORDERS.iter().chain(NAME_ORDERS);
    let unmet: Vec<_> = every.filter(|order| !orders.met.contains(**order)).collect();
    assert!(unmet.is_empty(), "no list shows these: {unmet:?}");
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
fn choose_on_every_tab(reader: &mut UiDescriptionReader, side: &str, visit: UiVisit<'_>) {
    for tab in titles(reader, |page| &page.tabs.labels) {
        if reader.click(&tab, UiClickCount::Single) {
            choose_every_choice(reader, &format!("{side} {tab}"), visit);
        }
    }
}
