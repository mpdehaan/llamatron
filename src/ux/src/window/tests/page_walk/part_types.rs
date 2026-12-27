// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every Engine of a track's instrument and every type of each kind of part of its sound (its oscillators, a filter, a
//! modulator, an effect), each chosen in its dropdown: the tabs it brings show as they must, the arrows reach every place
//! of them, and `[` and `]` step each of their gauges there and back.

use std::collections::BTreeSet;

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::synths::MSG_PART_TYPE_LABEL;

use super::tab_faults;
use crate::testing::constants::{ENGINE_FIELD, KIT_TRACK, MATRIX_TRACK};
use crate::testing::{choices_of, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// What a test does on each tab: the reader with the tab shown, and the words for where it is.
pub(super) type UiTabVisit<'v> = &'v mut dyn FnMut(&mut UiDescriptionReader, &str);

/// A choice of a field chosen in the field's dropdown; false where the choice cannot be chosen, as FluidSynth's on a
/// computer without it.
fn choose(reader: &mut UiDescriptionReader, field: &Focus, choice: &str) -> bool {
    assert!(reader.click_place(field, UiClickCount::Single), "{field:?} is shown");
    let is_chosen = reader.click_subwindow_row(choice);
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    is_chosen
}

/// The instrument of a track on each Engine, each of its tabs visited.
fn visit_every_engine(track: &str, visit: UiTabVisit<'_>) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    let engine = reader.field_place(None, ENGINE_FIELD);
    for name in reader.field(ENGINE_FIELD).map(choices_of).unwrap_or_default() {
        if !choose(&mut reader, &engine, &name) {
            continue;
        }
        visit(&mut reader, &name);
        for title in reader.tab_titles() {
            assert!(reader.click(&title, UiClickCount::Single), "{name} shows {title}");
            visit(&mut reader, &format!("{name}, {title}"));
        }
    }
}

/// The type of each part of a track's instrument chosen in turn, the part's tab visited on each; parts that offer the
/// same types, such as the effects, once.
fn visit_every_type(track: &str, visit: UiTabVisit<'_>) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    let mut met = BTreeSet::new();
    for title in reader.tab_titles() {
        assert!(reader.click(&title, UiClickCount::Single), "{title} is shown");
        let fields = reader.details().into_iter().flat_map(|page| page.fields());
        let of_types = fields.filter(|field| field.label == MSG_PART_TYPE_LABEL);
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

#[test]
fn every_engine_and_every_type_of_part_shows_its_settings() {
    let (mut met, mut faults) = (BTreeSet::new(), Vec::new());
    visit_every_part(&mut |reader, place| {
        let of_tab = tab_faults(reader, &mut met);
        faults.extend(of_tab.into_iter().map(|fault| format!("{place}: {fault}")));
    });
    assert!(faults.is_empty(), "{faults:#?}");
}
