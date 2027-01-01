// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of tabs as cards one behind another, in the window Song in the pictures' window and in the least: with the first
//! and the last tab chosen each tab continues into the corner cut from the next (layout rule 48, checked at every
//! picture), and a click there chooses the tab whose fill it is.

use llamatron_model::constants::tabs;
use llamatron_session::navigation::page_address::PageAddress;
use serde::Deserialize;

use crate::constants::LEAST_SIZE;
use crate::every_page::open;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The tab chosen after a click.
#[derive(Deserialize, Debug)]
struct UiChosenTab {
    chosen: Option<String>,
}

fn show_the_tabs(tour: &mut UiTour, size: &str) {
    for tab in [tabs::SET, tabs::SONG] {
        let name = tab.label();
        tour.click(&name);
        tour.name_look(&format!("Joined tabs {name}{size}"));
    }
    let last = tabs::SONG.label();
    let after: UiChosenTab = tour.ask(&UiDoorStep::ClickTabCorner { text: last.clone() });
    tour.expect(
        after.chosen.as_deref() == Some(tabs::SET.label().as_ref()),
        format!("a click in the corner cut from {last} chooses the tab before it{size}: {after:?}"),
    );
}

pub(crate) fn each_tab_continues_into_the_corner_cut_from_the_next(tour: &mut UiTour) {
    open(tour, &PageAddress::SetFile);
    show_the_tabs(tour, "");
    tour.at_least_size(|tour| show_the_tabs(tour, LEAST_SIZE));
}
