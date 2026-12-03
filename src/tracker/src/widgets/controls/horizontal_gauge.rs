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

fn gauge_bar(share: f64, cells: usize) -> String {
    let filled = ((share * cells as f64).round_ties_even() as usize).min(cells);
    format!(
        "{}{}",
        synths::MSG_SOUND_GAUGE_FULL.repeat(filled),
        synths::MSG_SOUND_GAUGE_EMPTY.repeat(cells - filled)
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaugeLayout {
    Field,
    InARow,
    Bare,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextGauge<'a> {
    pub share: f64,
    pub cells: usize,
    pub value: &'a str,
    pub layout: GaugeLayout,
}

impl TextGauge<'_> {
    pub fn shown(&self) -> String {
        let bar = gauge_bar(self.share, self.cells);
        let template = match self.layout {
            GaugeLayout::Field => synths::MSG_SOUND_GAUGE,
            GaugeLayout::InARow => synths::MSG_NARROW_GAUGE,
            GaugeLayout::Bare => synths::MSG_BARE_GAUGE,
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
    pub cells: usize,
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
            share: self.share(),
            cells: self.cells,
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
