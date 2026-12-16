// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog's row of tabs in the window's least size and a narrow one, through the real page: Munge, opened by M on a
//! pattern's page,
//! stepped by Right to its last tab and by Left back to its first, keeps layout rule 24 at every tab (its More marks
//! seen at each end with tabs past it, no tab cut at either end), each tab's picture recorded.

use llamatron_model::objects::pattern::munge_table::MungeTab;

use crate::constants::MUNGE_KEY;
use crate::tour::UiTour;
use crate::UiDoorStep;

/// The keys that show the tab after and before, and ESC, by the web engine's names.
const RIGHT_KEY: &str = "ArrowRight";
const LEFT_KEY: &str = "ArrowLeft";
const ESCAPE_KEY: &str = "Escape";
/// The window's least size (answer 979), and the widths walked: the least, and a narrow window's, where Munge's tabs do
/// not all fit (nothing may be cut however small the window: 2932 A).
const LEAST_WINDOW: (u32, u32) = (1280, 800);
const NARROW_WIDTH: u32 = 800;
const WIDTHS: [u32; 2] = [LEAST_WINDOW.0, NARROW_WIDTH];
/// The layout rule that holds a row of tabs' ends.
const TAB_ROW_RULE: &str = "24:";

/// Munge's row of tabs at one tab, in a window of one width: rule 24's problems told, the picture recorded under the
/// width and the tab.
fn hold_the_ends(tour: &mut UiTour, width: u32, at: usize) {
    let report: crate::window::UiStopReport = tour.ask(&UiDoorStep::Stop);
    let broken: Vec<&String> =
        report.layout_problems().iter().filter(|each| each.starts_with(TAB_ROW_RULE)).collect();
    tour.expect(broken.is_empty(), format!("Munge's tab {at}, {width} wide: {broken:?}"));
    tour.picture_named(&format!("Munge {width} wide tab {at}"));
}

/// On a pattern's page: Munge opened in the window's least size and in a narrow window, where its tabs do not all fit,
/// stepped right to its last tab and left back to its first, its row of tabs holding rule 24 at each; ESC closes it,
/// and the window comes back to its least size.
pub(crate) fn munges_tabs_show_whole_with_their_more_marks_in_a_narrow_window(tour: &mut UiTour) {
    let (_, height) = LEAST_WINDOW;
    for width in WIDTHS {
        let _: String = tour.ask(&UiDoorStep::Size { width, height });
        tour.press(&[MUNGE_KEY]);
        let last = MungeTab::ALL.len() - 1;
        hold_the_ends(tour, width, 0);
        for at in 1..=last {
            tour.press(&[RIGHT_KEY]);
            hold_the_ends(tour, width, at);
        }
        for at in (0..last).rev() {
            tour.press(&[LEFT_KEY]);
            hold_the_ends(tour, width, at);
        }
        tour.press(&[ESCAPE_KEY]);
    }
    let (width, height) = LEAST_WINDOW;
    let _: String = tour.ask(&UiDoorStep::Size { width, height });
}
