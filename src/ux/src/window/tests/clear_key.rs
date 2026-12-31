// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend names `Bksp` as the key that clears a field only on a field that `Bksp` can clear.

use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::text::window::ActionTitle;

use crate::description::details::UiFieldDescription;
use crate::testing::live_pages::reader_on_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::import_midi::STEP_UP;

/// Whether the legend names the key that clears.
fn offers_clear(reader: &UiDescriptionReader) -> bool {
    reader.legend_entries().iter().any(|(_, title)| *title == ActionTitle::CLEAR)
}

/// Whether a key changes the set.
fn changes_set(reader: &mut UiDescriptionReader, key: Key) -> bool {
    let steps = |reader: &UiDescriptionReader| reader.window().session.document.undo_step_count();
    let before = steps(reader);
    reader.press(key);
    steps(reader) > before
}

/// On every generator of a clip, a field that drops down no list of choices, given another value with `]`, is offered to
/// be cleared where `Bksp` takes that value away again, and on no other. Several generators can share a window.
#[test]
fn the_legend_offers_clear_on_a_field_where_bksp_takes_its_value_away() {
    let mut tried: Vec<FieldId> = Vec::new();
    let mut offered = 0;
    for entry in GENERATOR_REGISTRY {
        let page = reader_on_generator(entry.name);
        let fields = page.details().expect("a page of fields").fields();
        let changed = fields.filter(|field| !field.control.is_list() && !field.has_no_effect);
        for id in changed.filter_map(UiFieldDescription::id) {
            if tried.contains(id) {
                continue;
            }
            tried.push(id.clone());
            let mut reader = reader_on_generator(entry.name);
            reader.click_place(&Focus::Field(id.clone()), UiClickCount::Single);
            if changes_set(&mut reader, STEP_UP) {
                let is_offered = offers_clear(&reader);
                let is_cleared = changes_set(&mut reader, Key::Backspace);
                assert_eq!(is_offered, is_cleared, "{}: {id:?}", entry.name);
                offered += usize::from(is_offered);
            }
        }
    }
    assert!(offered > 0, "some fields can be cleared");
}
