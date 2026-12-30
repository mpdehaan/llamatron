// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one tab on the real page: a scale's has no row of tabs, its name where the row would be, and an instrument
//! has the blocks of its engine, the legend's line staying where it is.

use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_ux::testing::constants::ENGINE_FIELD;
use llamatron_ux::testing::live_pages::every_page_address;

use crate::constants::UNDO;
use crate::every_page::open;
use crate::top_box::{expect_cursor_on, NAME};
use crate::tour::UiTour;

/// The engines an instrument is put on in turn, and whether its page then has more than one block.
const ENGINES: [(&str, bool); 2] = [("MIDI", false), ("Synth", true)];

/// The page of the set's first scale opens with no row of tabs, the cursor on its name.
pub(crate) fn a_scale_has_no_row_of_tabs(tour: &mut UiTour) {
    let is_scale =
        |page: &PageAddress| matches!(page, PageAddress::Item { mode: SidebarMode::Scales, .. });
    let Some(scale) = every_page_address().into_iter().find(is_scale) else {
        return tour.fault("the tests' set has no scale");
    };
    let opened = open(tour, &scale);
    tour.expect(opened.tabs.is_empty(), format!("a scale shows {:?}", opened.tabs));
    expect_cursor_on(tour, NAME);
}

/// The first track's Instrument page, its Engine chosen on the page: its blocks are those of the engine, the cursor
/// staying on Engine in view and no rule of the layout broken, the legend's line among them.
pub(crate) fn an_instruments_blocks_change_with_its_engine(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    tour.open_track_page(&track, TrackHalf::Instrument);
    tour.stop_in_any_size();
    for (engine, has_others) in ENGINES {
        tour.click(ENGINE_FIELD);
        tour.click(engine);
        let shown = tour.stop_in_any_size();
        tour.expect(
            (shown.tabs.len() > 1) == has_others,
            format!("on {engine} the page shows the tabs {:?}", shown.tabs),
        );
        expect_cursor_on(tour, ENGINE_FIELD);
    }
    tour.press(&[UNDO; ENGINES.len()]);
}
