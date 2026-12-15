// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the shared screen reader reads the tracker: what the tracker drew, the keys it is pressed with and the marks it
//! draws, and how a key binding shows in a legend.

use llamatron_screen_reader::interface::{
    Area, Arrow, LegendKey, Marks, Regions, ScreenImage, Screenable,
};
use llamatron_session::drawing::geometry::WidgetArea;
use llamatron_session::drawing::{BoxCharacters, SELECTED_MARK};

use crate::keys::bindings::Binding;
use crate::keys::constants::keys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;

impl Screenable for Tracker {
    fn drawn(&self) -> ScreenImage {
        let drawn = self.screen_drawn();
        let regions = drawn.map.regions;
        ScreenImage {
            lines: drawn.lines.iter().map(|line| line.text()).collect(),
            cursor: drawn.map.cursor().map(reader_area),
            regions: Regions {
                header: regions.header.map(reader_area),
                status: regions.status.map(reader_area),
                legend: regions.legend.map(reader_area),
                dialog: regions.dialog.map(reader_area),
            },
        }
    }

    fn press_key(&mut self, key: &str) {
        self.press(key);
    }

    fn arrow_key(&self, arrow: Arrow) -> &'static str {
        match arrow {
            Arrow::Up => keys::UP,
            Arrow::Down => keys::DOWN,
            Arrow::Left => keys::LEFT,
            Arrow::Right => keys::RIGHT,
        }
    }

    fn marks(&self) -> Marks {
        Marks {
            cursor: SELECTED_MARK,
            bottom_left: BoxCharacters::BOTTOM_LEFT,
            double_top_left: BoxCharacters::DOUBLE_TOP_LEFT,
            double_top_right: BoxCharacters::DOUBLE_TOP_RIGHT,
            double_bottom_left: BoxCharacters::DOUBLE_BOTTOM_LEFT,
            bar: BoxCharacters::BAR,
            double_bar: BoxCharacters::DOUBLE_BAR,
            heavy_bar: BoxCharacters::HEAVY_BAR,
        }
    }
}

impl LegendKey for Binding {
    fn label(&self) -> &'static str {
        self.name
    }

    fn what(&self) -> &'static str {
        self.what
    }

    fn first_key(&self) -> &'static str {
        first_key(self)
    }
}

/// An area of the drawn screen as the reader names it.
fn reader_area(area: WidgetArea) -> Area {
    Area { left: area.left, top: area.top, width: area.size.width, height: area.size.height }
}
