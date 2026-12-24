// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much the page does for a key on an instrument's page, counted and not timed, so that a busy computer changes
//! nothing: the page that closes slides away as it is, and what a key does not change is not drawn again.

use std::collections::BTreeMap;

use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::testing::constants::{KIT_TRACK, MATRIX_TRACK};
use serde::Deserialize;

use crate::constants::{DOWN, ESCAPE, TAB};
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The class of Arrange's grid, which is under every page open over it.
const ARRANGE_GRID: &str = "arrange-grid";
/// The class of a tile of the page.
const TILE: &str = "part-tile";
/// The keys a page is used by, each with the most tiles it draws again: an arrow among the settings none, and Tab the
/// tile it leaves and the one it goes to.
const TILES_DRAWN: [(&str, usize); 2] = [(DOWN, 0), (TAB, 2)];
/// The arrows from the page's first place to a setting of its panel.
const ARROWS_TO_THE_PANEL: usize = 3;

/// What the page did for a key: the elements it made, and those it described anew by the first of their classes.
#[derive(Deserialize, Debug)]
struct UiKeyWork {
    elements_made: usize,
    described: BTreeMap<String, usize>,
}

impl UiKeyWork {
    /// How many elements of a class were described anew.
    fn described(&self, class: &str) -> usize {
        self.described.get(class).copied().unwrap_or_default()
    }
}

/// What the page does for a key.
fn work_of(tour: &mut UiTour, key: &str) -> UiKeyWork {
    tour.ask(&UiDoorStep::KeyWork { key: key.to_string() })
}

/// A synth's page and a kit's, each used by an arrow and by Tab and closed: Arrange under it is not drawn again until
/// the page closes, no more tiles are drawn again than the one Tab leaves and the one it goes to, and the glass that
/// slides away is the one that was there, with nothing on it made again.
pub(crate) fn a_page_draws_only_what_a_key_changes(tour: &mut UiTour) {
    for track in [MATRIX_TRACK, KIT_TRACK] {
        tour.open_track_page(track, TrackHalf::Instrument);
        tour.press(&[DOWN; ARROWS_TO_THE_PANEL]);
        for (key, most_tiles) in TILES_DRAWN {
            let work = work_of(tour, key);
            let is_under_left_alone = work.described(ARRANGE_GRID) == 0;
            tour.expect(is_under_left_alone, format!("{track}, {key}: Arrange drawn: {work:?}"));
            let are_tiles_left_alone = work.described(TILE) <= most_tiles;
            tour.expect(are_tiles_left_alone, format!("{track}, {key}: tiles drawn: {work:?}"));
        }
        let closing = work_of(tour, ESCAPE);
        tour.expect(closing.elements_made == 0, format!("{track} closed: {closing:?}"));
    }
}
