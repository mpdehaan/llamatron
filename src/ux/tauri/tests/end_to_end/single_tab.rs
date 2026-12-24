// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one tab on the real page: a named generator's of every kind has no row of tabs, its name where the row
//! would be, and an instrument's row goes and comes back with its engine, the legend's line staying where it is.

use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::testing::constants::ENGINE_FIELD;
use llamatron_ux::testing::live_pages::added_generator_name;

use crate::constants::UNDO;
use crate::every_page::open;
use crate::top_box::{expect_cursor_on, NAME};
use crate::tour::UiTour;

/// The engines an instrument is put on in turn, and whether its page then has a row of tabs.
const ENGINES: [(&str, bool); 2] = [("MIDI", false), ("Synth", true)];

/// The page of a named generator of every kind opens with no row of tabs, the cursor on its name.
pub(crate) fn a_generator_of_every_kind_has_no_row_of_tabs(tour: &mut UiTour) {
    for entry in GENERATOR_REGISTRY {
        let name = added_generator_name(entry.name);
        let opened = open(tour, &PageAddress::Item { mode: SidebarMode::Generators, name });
        tour.expect(opened.tabs.is_empty(), format!("{} shows {:?}", entry.name, opened.tabs));
        expect_cursor_on(tour, NAME);
    }
}

/// The first track's Instrument page, its Engine chosen on the page: the row of tabs goes and comes back, the cursor
/// staying on Engine in view and no rule of the layout broken, the legend's line among them.
pub(crate) fn an_instruments_row_of_tabs_goes_and_comes_back_with_its_engine(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    tour.open_track_page(&track, TrackHalf::Instrument);
    tour.stop_in_any_size();
    for (engine, has_row) in ENGINES {
        tour.click(ENGINE_FIELD);
        tour.click(engine);
        let shown = tour.stop_in_any_size();
        tour.expect(
            shown.tabs.is_empty() != has_row,
            format!("on {engine} the page shows the tabs {:?}", shown.tabs),
        );
        expect_cursor_on(tour, ENGINE_FIELD);
    }
    tour.press(&[UNDO; ENGINES.len()]);
}
