// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every Engine of a track's instrument and every type of each kind of part of its sound (its oscillators, a filter, a
//! modulator, an effect), each chosen in its dropdown: the tabs it brings show as they must, the arrows reach every place
//! of them, and `[` and `]` step each of their gauges there and back.

use std::collections::BTreeSet;

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::synths::{MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL};

use super::tab_faults;
use crate::testing::constants::{ENGINE_FIELD, KIT_TRACK, MATRIX_TRACK};
use crate::testing::{choices_of, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The most lines that a column of a part's panel takes.
const LINES_IN_PANEL: u32 = 9;

/// What a test does on each tab: the reader with the tab shown, and the words for where it is.
pub(super) type UiTabVisit<'v> = &'v mut dyn FnMut(&mut UiDescriptionReader, &str);

/// A choice of a field chosen in the field's dropdown; false where the choice cannot be chosen, as FluidSynth's on a
/// computer without it.
fn choose(reader: &mut UiDescriptionReader, field: &Focus, choice: &str) -> bool {
    reader.click_place(field, UiClickCount::Single);
    let is_offered = reader.subwindow_rows().iter().any(|row| row == choice);
    if is_offered {
        reader.click_subwindow_row(choice);
    }
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    is_offered
}

/// The instrument of a track on each Engine, each of its tabs visited.
fn visit_every_engine(track: &str, visit: UiTabVisit<'_>) {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(track);
    let engine = reader.field_place(None, ENGINE_FIELD);
    for name in choices_of(reader.field(ENGINE_FIELD)) {
        if !choose(&mut reader, &engine, &name) {
            continue;
        }
        visit(&mut reader, &name);
        for title in reader.tab_titles() {
            reader.click(&title, UiClickCount::Single);
            visit(&mut reader, &format!("{name}, {title}"));
        }
    }
}

/// The type of each part of a track's instrument chosen in turn, the part's tab visited on each; parts that offer the
/// same types, such as the effects, once.
fn visit_every_type(track: &str, visit: UiTabVisit<'_>) {
    visit_types_on(track, |_| true, visit);
}

fn is_of_oscillators(title: &str) -> bool {
    title == MSG_OSCILLATORS_TAB
}

fn visit_types_on(track: &str, is_visited: fn(&str) -> bool, visit: UiTabVisit<'_>) {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(track);
    let mut met = BTreeSet::new();
    for title in reader.tab_titles().into_iter().filter(|title| is_visited(title)) {
        reader.click(&title, UiClickCount::Single);
        let of_types = reader.tab_fields_first().filter(|field| field.label == MSG_PART_TYPE_LABEL);
        let of_types = of_types.filter_map(|field| Some((field.id()?.clone(), choices_of(field))));
        for (id, types) in of_types.collect::<Vec<_>>() {
            let offered = if met.insert(types.clone()) { types } else { Vec::new() };
            for kind in offered {
                assert!(choose(&mut reader, &Focus::Field(id.clone()), &kind), "{kind}");
                visit(&mut reader, &format!("{title}, {kind}"));
            }
        }
    }
}

/// Every Engine and every type of part of a melodic track's instrument and of a kit's, each shown on its tabs.
pub(super) fn visit_every_part(visit: UiTabVisit<'_>) {
    for track in [MATRIX_TRACK, KIT_TRACK] {
        visit_every_engine(track, visit);
        visit_every_type(track, visit);
    }
}

/// Each column of a part's panel has at most the lines that the panel has room for, a group too long for one going on in
/// the next, which has no heading.
#[test]
fn the_settings_of_every_type_of_part_fit_the_panels_height() {
    let (mut too_long, mut going_on) = (Vec::new(), BTreeSet::new());
    visit_every_type(MATRIX_TRACK, &mut |reader, place| {
        let page = reader.details().filter(|page| page.panel.is_some());
        let columns =
            page.into_iter().flat_map(|page| &page.groups).flat_map(|group| &group.columns);
        for (at, column) in columns.enumerate() {
            if column.lines() > LINES_IN_PANEL {
                too_long.push(format!("{place}, column {at}: {} lines", column.lines()));
            }
            if at > 0 && column.heading.is_none() {
                going_on.insert(place.to_string());
            }
        }
    });
    assert!(too_long.is_empty(), "{too_long:#?}");
    assert!(!going_on.is_empty(), "a long group goes on");
}

fn assert_tabs_shown(visit_tabs: impl FnOnce(UiTabVisit<'_>)) {
    let (mut met, mut faults) = (BTreeSet::new(), Vec::new());
    visit_tabs(&mut |reader, place| {
        let of_tab = tab_faults(reader, &mut met);
        faults.extend(of_tab.into_iter().map(|fault| format!("{place}: {fault}")));
    });
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn every_engine_of_a_melodic_track_shows_its_settings() {
    assert_tabs_shown(|visit| visit_every_engine(MATRIX_TRACK, visit));
}

#[test]
fn every_type_of_oscillators_of_a_melodic_track_shows_its_settings() {
    assert_tabs_shown(|visit| visit_types_on(MATRIX_TRACK, is_of_oscillators, visit));
}

#[test]
fn every_type_of_the_other_parts_of_a_melodic_track_shows_its_settings() {
    let is_other = |title: &str| !is_of_oscillators(title);
    assert_tabs_shown(|visit| visit_types_on(MATRIX_TRACK, is_other, visit));
}

#[test]
fn every_engine_of_a_kits_drum_shows_its_settings() {
    assert_tabs_shown(|visit| visit_every_engine(KIT_TRACK, visit));
}

#[test]
fn every_type_of_part_of_a_kits_drum_shows_its_settings() {
    assert_tabs_shown(|visit| visit_every_type(KIT_TRACK, visit));
}
