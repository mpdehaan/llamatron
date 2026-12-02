// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `draws_page`.

use llamatron_model::objects::setlist::Setlist;

use super::*;
use crate::document::Document;
use crate::fields::field_page::FieldPage;
use crate::keybindings::FieldPage as FieldKeys;
use crate::keys::shown::first_key;
use crate::screen::drawing::SELECTED_MARK;
use crate::testing::screen_reader::Screen;
use crate::ui::app::Tracker;

/// On a slot of the strip, Space opens the typing prompt as ENTER does.
#[test]
fn space_types_into_a_slot_as_enter_does() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/one_draw_stepping.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker.app.show_page(Box::new(FieldPage::new(DrawsPage)));
    tracker.settle();
    let on_strip = |tracker: &Tracker| Screen::of(tracker).offers(&Keys::TYPE_SLOT);
    let most_presses = 60;
    for _ in 0..most_presses {
        if on_strip(&tracker) {
            break;
        }
        // A closed section's heading is opened, as a person opens it to reach its fields.
        let closed_heading = format!("{}+", SELECTED_MARK);
        let screen = Screen::of(&tracker);
        let heading = screen
            .cursor_row()
            .is_some_and(|row| row.starts_with(&closed_heading));
        tracker.press(if heading {
            first_key(&FieldKeys::ENTER)
        } else {
            llamatron_names::keys::DOWN
        });
    }
    assert!(on_strip(&tracker), "the cursor reaches the strip");
    let pages = tracker.depth();
    tracker.press(llamatron_names::keys::SPACE);
    assert_eq!(tracker.depth(), pages + 1, "Space opens the prompt");
}
