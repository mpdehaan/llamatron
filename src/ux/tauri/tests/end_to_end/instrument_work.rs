// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much the page does for a key on an instrument's page, counted and not timed, so that a busy computer changes
//! nothing: the page that closes slides away as it is, and what a key does not change is not drawn again.

use std::collections::BTreeMap;

use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::testing::constants::{KIT_TRACK, MATRIX_TRACK};
use serde::Deserialize;

use crate::constants::{ARRANGE_KEY, DOWN, ENTER, RIGHT, TAB, UP};
use crate::instrument_tiles::wait_for_pictures;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The class of what contains Arrange's grid, which is under every page open over it, of a tile of the page, and of a
/// canvas a part's picture is drawn on.
const ARRANGE: &str = "arrange-frame";
const TILE: &str = "part-tile";
const PICTURE: &str = "part-canvas";
/// The keys a page is used by, each with the most tiles it draws again: an arrow among the settings none, and Tab the
/// tile it leaves and the one it goes to.
const TILES_DRAWN: [(&str, usize); 2] = [(DOWN, 0), (TAB, 2)];
/// The arrows from the page's first place to a setting of its panel.
const ARROWS_TO_THE_PANEL: usize = 3;
/// The arrows from the first place of a track's page to its instrument on the line over the page.
const KEYS_TO_THE_INSTRUMENT: [&str; 2] = [UP, RIGHT];
/// How many times as many elements the window has, at least, as one part of a page.
const LEAST_PARTS: usize = 8;

/// What the page did for a key: the elements it made, those it described anew by the first of their classes, and the
/// times it measured a canvas after it gave one another size, each of which lays the page out again; how many elements
/// the window has, and how many of them are laid out again where the one the cursor is on changes.
#[derive(Deserialize, Debug)]
struct UiKeyWork {
    elements_made: usize,
    described: BTreeMap<String, usize>,
    measured_apart: usize,
    elements_shown: usize,
    laid_out_with_cursor: usize,
}

impl UiKeyWork {
    /// How many elements of a class were described anew.
    fn described(&self, class: &str) -> usize {
        self.described.get(class).copied().unwrap_or_default()
    }

    /// Whether what the cursor is on lays out no more than its part of the page where it changes, a small part of the
    /// window.
    fn is_laid_out_in_part(&self) -> bool {
        self.laid_out_with_cursor * LEAST_PARTS < self.elements_shown
    }
}

/// What the page does for a key.
fn work_of(tour: &mut UiTour, key: &str) -> UiKeyWork {
    tour.ask(&UiDoorStep::KeyWork { key: key.to_string() })
}

/// A synth's page and a kit's, each used by an arrow and by Tab, closed, and opened again: Arrange under it is not drawn
/// again until the page closes, what the cursor is on lays out its part of the page alone, no more tiles are drawn again
/// than the one Tab leaves and the one it goes to, the glass that slides away is the one that was there, with nothing on
/// it made again, and the pictures of a page that opens are all measured before any of them is drawn.
pub(crate) fn a_page_draws_only_what_a_key_changes(tour: &mut UiTour) {
    for track in [MATRIX_TRACK, KIT_TRACK] {
        tour.open_track_page(track, TrackHalf::Instrument);
        // A picture that arrives has the page described again, which would be counted with the key pressed then.
        wait_for_pictures(tour);
        tour.press(&[DOWN; ARROWS_TO_THE_PANEL]);
        for (key, most_tiles) in TILES_DRAWN {
            let work = work_of(tour, key);
            let is_under_left_alone = work.described(ARRANGE) == 0;
            tour.expect(is_under_left_alone, format!("{track}, {key}: Arrange drawn: {work:?}"));
            tour.expect(work.is_laid_out_in_part(), format!("{track}, {key}: laid out: {work:?}"));
            let are_tiles_left_alone = work.described(TILE) <= most_tiles;
            tour.expect(are_tiles_left_alone, format!("{track}, {key}: tiles drawn: {work:?}"));
        }
        let closing = work_of(tour, ARRANGE_KEY);
        tour.expect(closing.elements_made == 0, format!("{track} closed: {closing:?}"));
        tour.open_track_page(track, TrackHalf::Track);
        tour.press(&KEYS_TO_THE_INSTRUMENT);
        let opening = work_of(tour, ENTER);
        let are_measured_together = opening.described(PICTURE) > 0 && opening.measured_apart == 0;
        tour.expect(are_measured_together, format!("{track} opened: {opening:?}"));
    }
}
