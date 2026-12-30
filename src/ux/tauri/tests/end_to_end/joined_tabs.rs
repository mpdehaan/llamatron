// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of tabs as cards one behind another, on a pattern's page in the pictures' window and in the least: with its
//! first, a middle and its last tab chosen each tab continues into the corner cut from the next (layout rule 48, checked
//! at every picture), and a click there chooses the tab whose fill it is.

use std::path::Path;

use llamatron_model::constants::tabs;
use serde::Deserialize;

use crate::arrange::open_dropped;
use crate::constants::{DRUM_VOICE_PATTERN, DRUM_VOICE_SET, LEAST_SIZE};
use crate::lists::{choose_mode, PATTERNS};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The tab chosen after a click.
#[derive(Deserialize, Debug)]
struct UiChosenTab {
    chosen: Option<String>,
}

fn show_the_tabs(tour: &mut UiTour, size: &str) {
    for tab in [tabs::ROLL, tabs::GRID, tabs::DETAILS] {
        let name = tab.label();
        tour.click(&name);
        tour.picture_named(&format!("Joined tabs {name}{size}"));
    }
    let after: UiChosenTab = tour.ask(&UiDoorStep::ClickTabCorner { text: tabs::DETAILS.label() });
    tour.expect(
        after.chosen.as_deref() == Some(tabs::GRID.label().as_ref()),
        format!(
            "a click in the corner cut from Details chooses the tab before it{size}: {after:?}"
        ),
    );
}

pub(crate) fn each_tab_continues_into_the_corner_cut_from_the_next(tour: &mut UiTour) {
    open_dropped(tour, Path::new(DRUM_VOICE_SET));
    choose_mode(tour, PATTERNS);
    tour.click_row(DRUM_VOICE_PATTERN);
    show_the_tabs(tour, "");
    tour.at_least_size(|tour| show_the_tabs(tour, LEAST_SIZE));
}
