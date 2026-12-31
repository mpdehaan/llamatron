// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of tabs as cards one behind another, on a clip's page in the pictures' window and in the least: with its first
//! and its last tab chosen each tab continues into the corner cut from the next (layout rule 48, checked at every
//! picture), and a click there chooses the tab whose fill it is.

use llamatron_model::constants::tabs;
use serde::Deserialize;

use crate::constants::LEAST_SIZE;
use crate::details::open_tests_clip;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The tab chosen after a click.
#[derive(Deserialize, Debug)]
struct UiChosenTab {
    chosen: Option<String>,
}

fn show_the_tabs(tour: &mut UiTour, size: &str) {
    for tab in [tabs::PATTERNS, tabs::SETTINGS] {
        let name = tab.label();
        tour.click(&name);
        tour.name_look(&format!("Joined tabs {name}{size}"));
    }
    let after: UiChosenTab =
        tour.ask(&UiDoorStep::ClickTabCorner { text: tabs::SETTINGS.label() });
    tour.expect(
        after.chosen.as_deref() == Some(tabs::PATTERNS.label().as_ref()),
        format!(
            "a click in the corner cut from Settings chooses the tab before it{size}: {after:?}"
        ),
    );
}

pub(crate) fn each_tab_continues_into_the_corner_cut_from_the_next(tour: &mut UiTour) {
    open_tests_clip(tour);
    show_the_tabs(tour, "");
    tour.at_least_size(|tour| show_the_tabs(tour, LEAST_SIZE));
}
