// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A horizontal gauge: a continuous value between its ends shown as a bar of cells as full as the value is along the
//! way, evenly or growing as a time or a rate grows, then the value in its unit.

use llamatron_names::fill;
use llamatron_strings::{named, synths};

use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// How many cells a gauge's bar takes.
pub(crate) const GAUGE_CELLS: usize = 12;

/// How a gauge's bar fills along its value: evenly, or quickly at first and slowly after, as a time or a rate is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Even,
    Logarithmic,
}

/// A gauge's bar, as many of its cells full as a share from 0 to 1 of the way along.
fn gauge_bar(share: f64, cells: usize) -> String {
    let filled = ((share * cells as f64).round_ties_even() as usize).min(cells);
    format!(
        "{}{}",
        synths::MSG_SOUND_GAUGE_FULL.repeat(filled),
        synths::MSG_SOUND_GAUGE_EMPTY.repeat(cells - filled)
    )
}

/// How a gauge's bar and value are laid: between edges with a field's room for the value, between edges with a
/// narrower room in a row of cells, or bare, a cell a step, as a generator's few steps are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breadth {
    Field,
    InARow,
    Bare,
}

/// A gauge whose value is shown as given, such as a rate with its hertz or a time by its word at none: its bar as full
/// as a share from 0 to 1 of the way along, its cells, its value's text, and the room its value is given.
#[derive(Clone, Debug, PartialEq)]
pub struct WordedGauge<'a> {
    pub share: f64,
    pub cells: usize,
    pub value: &'a str,
    pub breadth: Breadth,
}

impl WordedGauge<'_> {
    /// The gauge as shown: its bar, then its value.
    pub fn shown(&self) -> String {
        let bar = gauge_bar(self.share, self.cells);
        let template = match self.breadth {
            Breadth::Field => synths::MSG_SOUND_GAUGE,
            Breadth::InARow => synths::MSG_NARROW_GAUGE,
            Breadth::Bare => synths::MSG_BARE_GAUGE,
        };
        named(
            template,
            &[
                (fill::GAUGE, bar.as_str().into()),
                (fill::VALUE, self.value.into()),
            ],
        )
    }
}

impl Widget for WordedGauge<'_> {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.shown()).draw(width, map)
    }
}

/// A gauge of a whole number: the number, its ends, how many cells its bar takes, the unit it is shown in, how its bar
/// fills, and what the number is divided by to be shown.
#[derive(Clone, Debug, PartialEq)]
pub struct HorizontalGauge<'a> {
    pub number: i64,
    pub lowest: i64,
    pub highest: i64,
    pub cells: usize,
    pub unit: &'a str,
    pub growth: Growth,
    pub divisor: i64,
}

impl HorizontalGauge<'_> {
    /// How far along its ends the number is, from 0 to 1.
    fn share(&self) -> f64 {
        let along = (self.number - self.lowest) as f64;
        let span = (self.highest - self.lowest) as f64;
        match self.growth {
            Growth::Even => along / span,
            Growth::Logarithmic => along.ln_1p() / span.ln_1p(),
        }
    }

    /// The number in its unit, divided where the gauge shows a fraction of it.
    fn value(&self) -> String {
        if self.divisor == 1 {
            return named(self.unit, &[(fill::NUMBER, self.number.into())]);
        }
        let divided = self.number as f64 / self.divisor as f64;
        named(self.unit, &[(fill::NUMBER, divided.into())])
    }

    /// The gauge as shown: its bar, then its value.
    pub fn shown(&self) -> String {
        let value = self.value();
        let worded = WordedGauge {
            share: self.share(),
            cells: self.cells,
            value: &value,
            breadth: Breadth::Field,
        };
        worded.shown()
    }
}

impl Widget for HorizontalGauge<'_> {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.shown()).draw(width, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::text::cell_width;

    fn full_cells(shown: &str) -> usize {
        shown.matches(synths::MSG_SOUND_GAUGE_FULL).count()
    }

    #[test]
    fn a_gauge_fills_as_far_as_its_number_is_between_its_ends() {
        let cells = 10;
        let highest = 100;
        let middle = 50;
        let half = 5;
        let gauge = HorizontalGauge {
            number: middle,
            lowest: 0,
            highest,
            cells,
            unit: synths::MSG_SOUND_PERCENT_SHOWN,
            growth: Growth::Even,
            divisor: 1,
        };
        assert_eq!(full_cells(&gauge.shown()), half);
        let empty = HorizontalGauge {
            number: 0,
            ..gauge.clone()
        };
        assert_eq!(full_cells(&empty.shown()), 0);
        let full = HorizontalGauge {
            number: highest,
            ..gauge.clone()
        };
        assert_eq!(full_cells(&full.shown()), cells);
        assert_eq!(cell_width(&empty.shown()), cell_width(&full.shown()));
    }

    #[test]
    fn a_logarithmic_gauge_fills_faster_at_first() {
        let cells = 12;
        let highest = 2000;
        let early = 200;
        let even = HorizontalGauge {
            number: early,
            lowest: 0,
            highest,
            cells,
            unit: synths::MSG_MILLISECONDS_SHOWN,
            growth: Growth::Even,
            divisor: 1,
        };
        let logarithmic = HorizontalGauge {
            growth: Growth::Logarithmic,
            ..even.clone()
        };
        assert!(full_cells(&logarithmic.shown()) > full_cells(&even.shown()));
    }
}
