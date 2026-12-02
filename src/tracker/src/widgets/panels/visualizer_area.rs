// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The visualizer area widget: a visualizer's frame filling the area it is given, from what the song playing has
//! sounded since the last frame, and the mode's name centered near the area's foot for a while when it changes. Drawing
//! moves the visualizer on a frame, so the widget holds it where drawing may change it.

use std::cell::RefCell;

use llamatron_names::units::HALVES;

use crate::page_core::app::App;
use crate::screen::text::Text;
use crate::visualizers::showing::Showing;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::inset_window::laid_over;
use crate::widgets::Widget;

/// How many rows above the area's last the mode's name shows.
const NAME_ROWS_UP: usize = 2;

/// A visualizer over an area of a page: what it hears from, the visualizer showing, if one is, and the area's height.
pub struct VisualizerArea<'a> {
    pub app: &'a App,
    pub showing: &'a RefCell<Option<Showing>>,
    pub height: usize,
}

impl Widget for VisualizerArea<'_> {
    fn measure(&self, width: usize) -> Size {
        Size {
            width,
            height: self.height,
        }
    }

    /// The frame's lines, the mode's name laid over them while it shows; none where no visualizer shows.
    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        let mut held = self.showing.borrow_mut();
        let Some(showing) = held.as_mut() else {
            return Vec::new();
        };
        let mut lines = showing.frame(self.app, width, self.height);
        let Some(name) = showing.name_to_show() else {
            return lines;
        };
        let Some(row) = self.height.checked_sub(1 + NAME_ROWS_UP) else {
            return lines;
        };
        let start = width.saturating_sub(name.cell_len()) / HALVES;
        if let Some(line) = lines.get_mut(row) {
            *line = laid_over(line, start, &name);
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Document;
    use crate::main::tracker::Tracker;
    use crate::visualizers::{made, ported_modes};

    /// A set that plays in real time, its one track playing a built-in synth, of one song and one scene.
    const REAL_TIME_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/real_time_set.yml");

    /// With no visualizer the area draws nothing; with each mode it fills the area it measures, the name of what the
    /// mode shows near its foot.
    #[test]
    fn a_visualizer_fills_its_area_with_its_name_near_the_foot() {
        let setlist = llamatron_model::objects::setlist::Setlist::read_text(REAL_TIME_SET)
            .expect("the scenario's set is valid");
        let tracker = Tracker::new(Document::new(setlist, None));
        let (width, height) = (60, 16);
        let showing = RefCell::new(None);
        let area = VisualizerArea {
            app: &tracker.app,
            showing: &showing,
            height,
        };
        assert!(area.draw(width, &mut Map::default()).is_empty());
        for option in ported_modes() {
            *showing.borrow_mut() = Showing::of(option, &[]);
            let lines = area.draw(width, &mut Map::default());
            assert_eq!(area.measure(width), Size { width, height });
            assert_eq!(lines.len(), height, "{option}");
            let mode = made(option, &[]).expect("every ported mode is made");
            let name = mode.shown_name();
            let name_row = &lines[height - 1 - NAME_ROWS_UP];
            assert!(name_row.text().contains(&name), "{option}");
        }
    }
}
