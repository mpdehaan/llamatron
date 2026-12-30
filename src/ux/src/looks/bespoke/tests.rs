// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use llamatron_core::editing::column::PlacedColumn;
use llamatron_core::editing::described::{HasLayout as _, SettingsTab};
use llamatron_model::objects::song::Draw;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;

use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// Every draw's page, opened from the Draws mode's row, is one screen of no tabs: the draw's settings as fields, and its
/// slots' strip.
#[test]
fn every_draws_page_shows_its_settings_and_its_values_on_one_screen() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::DRAWS));
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    assert!(!rows.is_empty(), "the Draws mode lists the draws");
    for row in rows {
        reader.click(row.name(), UiClickCount::Double);
        let details = reader.details().expect("a draw's page").clone();
        assert!(details.tabs.labels.is_empty(), "{} shows tabs", row.name());
        let placed = Draw::layout().tab_placements();
        let columns = placed.iter().flat_map(SettingsTab::columns);
        let settings = columns.flat_map(PlacedColumn::settings).count();
        assert_eq!(details.fields().count(), settings, "{}", row.name());
        assert!(details.grid.is_some(), "{} draws its slots", row.name());
        reader.press(Key::Escape);
    }
}
