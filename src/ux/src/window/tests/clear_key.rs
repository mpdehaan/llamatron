// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend names `Bksp` as the key that clears a field only on a field that `Bksp` can clear.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::PRESET_FIELD;
use crate::testing::live_pages::reader_on_generator;
use crate::testing::UiDescriptionReader;
use crate::window::tests::song_wizard::STEP_UP;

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

/// The page of a generator of a kind, the cursor on a field of it.
fn reader_on_field(kind: &str, label: &str) -> UiDescriptionReader {
    let mut reader = reader_on_generator(kind);
    assert!(reader.move_to(label), "{kind}: the cursor reaches {label}");
    reader
}

/// On every generator's page, a field given another value with `]` is offered to be cleared where `Bksp` takes that value
/// away again, and on no other.
#[test]
fn the_legend_offers_clear_on_a_field_where_bksp_takes_its_value_away() {
    let mut offered = 0;
    for entry in GENERATOR_REGISTRY {
        let page = reader_on_generator(entry.name);
        for field in page.details().expect("a page of fields").fields() {
            let mut reader = reader_on_field(entry.name, &field.label);
            if changes_set(&mut reader, STEP_UP) {
                let is_offered = offers_clear(&reader);
                let is_cleared = changes_set(&mut reader, Key::Backspace);
                assert_eq!(is_offered, is_cleared, "{}: {}", entry.name, field.label);
                offered += usize::from(is_offered);
            }
        }
    }
    assert!(offered > 0, "some fields can be cleared");
}

/// The Preset of a guitar, whose every value is a choice of its own, is not offered to be cleared.
#[test]
fn the_legend_does_not_offer_clear_on_a_guitars_preset() {
    let reader = reader_on_field(generators::ACCOMPANIMENT, PRESET_FIELD);
    assert!(!offers_clear(&reader));
    let titles: Vec<&str> = reader.legend_entries().into_iter().map(|(_, title)| title).collect();
    assert!(titles.contains(&ActionTitle::ADJUST), "{titles:?}");
}
