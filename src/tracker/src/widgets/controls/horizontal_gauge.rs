// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a value as a horizontal bar followed by its text.

use llamatron_names::fill;
use llamatron_strings::{named, synths};

use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

pub(crate) const GAUGE_CELLS: usize = 12;

/// Times and rates are heard on a logarithmic scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Even,
    Logarithmic,
}

/// Filled from the origin to the share, both of them shares of the bar. A gauge that goes both ways marks its middle
/// with a thin line in the empty cells either side of it, so that a value at the middle, which fills nothing, still
/// shows where it stands.
fn gauge_bar(origin: f64, share: f64, cells: usize) -> String {
    let cell_at = |share: f64| ((share * cells as f64).round_ties_even() as usize).min(cells);
    let (start, end) = (cell_at(origin.min(share)), cell_at(origin.max(share)));
    let mut bar: Vec<&str> = (0..cells)
        .map(|cell| {
            if (start..end).contains(&cell) {
                synths::MSG_SOUND_GAUGE_FULL
            } else {
                synths::MSG_SOUND_GAUGE_EMPTY
            }
        })
        .collect();
    let middle = cell_at(origin);
    let is_two_way = origin > 0.0 && middle > 0 && middle < cells;
    if is_two_way && start == middle {
        bar[middle - 1] = synths::MSG_SOUND_GAUGE_MIDDLE_BEFORE;
    }
    if is_two_way && end == middle {
        bar[middle] = synths::MSG_SOUND_GAUGE_MIDDLE_AFTER;
    }
    bar.concat()
}

/// Where zero is on a gauge, as a share of it. A gauge that does not go both ways starts at its lowest.
pub(crate) fn gauge_origin(lowest: i64, highest: i64) -> f64 {
    if lowest < 0 && highest > 0 {
        -lowest as f64 / (highest - lowest) as f64
    } else {
        0.0
    }
}

/// Where a gauge stands, which decides its width: a field's gauge is always GAUGE_CELLS wide, so that every gauge of a
/// page lines up; a gauge in a row of cells, and a bare gauge, as wide as the row gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaugeLayout {
    Field,
    InARow(usize),
    Bare(usize),
}

impl GaugeLayout {
    /// How many cells the gauge's bar takes.
    pub fn cells(self) -> usize {
        match self {
            GaugeLayout::Field => GAUGE_CELLS,
            GaugeLayout::InARow(cells) | GaugeLayout::Bare(cells) => cells,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextGauge<'a> {
    /// Where the bar fills from.
    pub origin: f64,
    pub share: f64,
    pub value: &'a str,
    pub layout: GaugeLayout,
}

impl TextGauge<'_> {
    pub fn shown(&self) -> String {
        let bar = gauge_bar(self.origin, self.share, self.layout.cells());
        let template = match self.layout {
            GaugeLayout::Field => synths::MSG_SOUND_GAUGE,
            GaugeLayout::InARow(_) => synths::MSG_NARROW_GAUGE,
            GaugeLayout::Bare(_) => synths::MSG_BARE_GAUGE,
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

impl Widget for TextGauge<'_> {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.shown()).draw(width, map)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HorizontalGauge<'a> {
    pub number: i64,
    pub lowest: i64,
    pub highest: i64,
    pub unit: &'a str,
    pub growth: Growth,
    pub divisor: i64,
}

impl HorizontalGauge<'_> {
    fn share(&self) -> f64 {
        let distance = (self.number - self.lowest) as f64;
        let span = (self.highest - self.lowest) as f64;
        match self.growth {
            Growth::Even => distance / span,
            Growth::Logarithmic => distance.ln_1p() / span.ln_1p(),
        }
    }

    fn value(&self) -> String {
        if self.divisor == 1 {
            return named(self.unit, &[(fill::NUMBER, self.number.into())]);
        }
        let divided = self.number as f64 / self.divisor as f64;
        named(self.unit, &[(fill::NUMBER, divided.into())])
    }

    pub fn shown(&self) -> String {
        let value = self.value();
        let text_gauge = TextGauge {
            origin: gauge_origin(self.lowest, self.highest),
            share: self.share(),
            value: &value,
            layout: GaugeLayout::Field,
        };
        text_gauge.shown()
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
    fn a_gauge_that_goes_both_ways_fills_from_its_middle() {
        let ends = 100;
        let shown_at = |number: i64| {
            let gauge = HorizontalGauge {
                number,
                lowest: -ends,
                highest: ends,
                unit: synths::MSG_SOUND_PERCENT_SHOWN,
                growth: Growth::Even,
                divisor: 1,
            };
            gauge.shown()
        };
        assert_eq!(full_cells(&shown_at(0)), 0);
        let half = GAUGE_CELLS / 2;
        assert_eq!(full_cells(&shown_at(ends)), half);
        assert_eq!(full_cells(&shown_at(-ends)), half);
        assert_ne!(shown_at(ends), shown_at(-ends));
    }

    #[test]
    fn a_gauge_that_goes_both_ways_marks_its_middle_and_one_way_does_not() {
        let ends = 100;
        let half = GAUGE_CELLS / 2;
        let bar_at = |number: i64, lowest: i64| {
            let origin = gauge_origin(lowest, ends);
            let share = (number - lowest) as f64 / (ends - lowest) as f64;
            gauge_bar(origin, share, GAUGE_CELLS)
        };
        let cell = |bar: &str, place: usize| bar.chars().nth(place).map(String::from);
        let before = synths::MSG_SOUND_GAUGE_MIDDLE_BEFORE.to_string();
        let after = synths::MSG_SOUND_GAUGE_MIDDLE_AFTER.to_string();
        let at_middle = bar_at(0, -ends);
        assert_eq!(cell(&at_middle, half - 1), Some(before.clone()));
        assert_eq!(cell(&at_middle, half), Some(after.clone()));
        let raised = bar_at(ends, -ends);
        assert_eq!(cell(&raised, half - 1), Some(before));
        let lowered = bar_at(-ends, -ends);
        assert_eq!(cell(&lowered, half), Some(after));
        let one_way = bar_at(0, 0);
        assert!(!one_way.contains(synths::MSG_SOUND_GAUGE_MIDDLE_BEFORE));
        assert!(!one_way.contains(synths::MSG_SOUND_GAUGE_MIDDLE_AFTER));
    }

    #[test]
    fn a_gauge_fills_as_far_as_its_number_is_between_its_ends() {
        let cells = GAUGE_CELLS;
        let highest = 100;
        let middle = 50;
        let half = GAUGE_CELLS / 2;
        let gauge = HorizontalGauge {
            number: middle,
            lowest: 0,
            highest,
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
        let highest = 2000;
        let early = 200;
        let even = HorizontalGauge {
            number: early,
            lowest: 0,
            highest,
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
