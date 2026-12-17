// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The control a front end draws a row with: a hint, which nothing but the drawing depends on.

/// The control that suits a row: text typed in, a value chosen from a list in its order, a name picked from the set's
/// items listed by name, a number stepped or typed, a number only stepped, a switch turned on and off, a number drawn
/// as a gauge, text typed in a prompt that ENTER opens, such as an arpeggio's steps, or several of a list's names, a
/// switch for each name it offers, such as the draws a scene starts again, its left-out text standing below them, or a
/// value edited on a page of its own that ENTER opens, such as the generators a scene lists, or a sound picked among
/// its families, each tried by playing it, such as an instrument's General MIDI sound; text of several lines typed in
/// an area of its own size, such as the set's description; or text of several lines whose row shows its first line,
/// typed in an area of its own size in the box ENTER opens, such as the set's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Typed,
    Chosen,
    Picked,
    Stepped,
    StepOnly,
    Toggle,
    Gauge(Gauge),
    Prompted,
    MultiPicker,
    OwnEditor,
    SoundPicker,
    TextArea(TextArea),
    BoxedTextArea(TextArea),
}

impl ControlKind {
    /// Whether the row's value is text typed in, on one line or in an area.
    pub fn is_typed(self) -> bool {
        matches!(self, ControlKind::Typed) || self.typing_area().is_some()
    }

    /// The area the row's text of several lines is typed in; none where it is typed on one line or not typed.
    pub fn typing_area(self) -> Option<TextArea> {
        match self {
            ControlKind::TextArea(area) | ControlKind::BoxedTextArea(area) => Some(area),
            _ => None,
        }
    }
}

/// The size of an area text of several lines is typed in, in characters: its rows and its columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct TextArea {
    pub rows: u32,
    pub columns: u32,
}

/// A number drawn as a bar beside its value: how the bar grows along the number, and how far a step moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gauge {
    pub growth: Growth,
    pub strides: Strides,
}

impl Gauge {
    /// A gauge that grows evenly and steps by a stride.
    pub const fn even(strides: Strides) -> Gauge {
        Gauge { growth: Growth::Even, strides }
    }
}

/// How a gauge's bar grows along its number: evenly, or as times and rates are heard, on a logarithmic scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Even,
    Logarithmic,
}

impl Growth {
    /// How far along its bar a number stands between two bounds, from 0 to 1, times and rates as they are heard.
    pub fn share(self, number: i64, (lowest, highest): (i64, i64)) -> f64 {
        let distance = (number - lowest) as f64;
        let span = ((highest - lowest) as f64).max(1.0);
        match self {
            Growth::Even => distance / span,
            Growth::Logarithmic => distance.ln_1p() / span.ln_1p(),
        }
    }
}

/// How far a step moves a number: by `longest`, except below each bound, where it moves by the stride beside that bound,
/// the first bound the number is under deciding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strides {
    pub bounds: &'static [(i64, i64)],
    pub longest: i64,
}

impl Strides {
    /// Every step one.
    pub const ONES: Strides = Strides { bounds: &[], longest: 1 };
    /// A percentage steps by fives.
    pub const PERCENT: Strides = Strides { bounds: &[], longest: 5 };
    /// A time in milliseconds steps finer near none.
    pub const TIME: Strides =
        Strides { bounds: &[(20, 1), (100, 5), (500, 10), (2000, 50)], longest: 100 };
    /// A time in tenths of a second steps finer near none.
    pub const TENTH_SECONDS: Strides =
        Strides { bounds: &[(20, 1), (50, 2), (100, 5), (300, 10)], longest: 50 };
    /// A frequency in hertz steps finer near none.
    pub const HERTZ: Strides = Strides {
        bounds: &[(100, 5), (500, 10), (1000, 25), (2000, 50), (5000, 100), (10000, 250)],
        longest: 500,
    };

    /// The stride a number moves by: the stride beside the first bound it is under, else the longest.
    pub fn stride_at(self, number: i64) -> i64 {
        let found = self.bounds.iter().find(|(below, _)| number < *below);
        found.map_or(self.longest, |(_, stride)| *stride)
    }

    /// A number moved some steps of its stride, landing on the stride's multiples: one between them goes to the next
    /// multiple in the direction moved, such as 37 to 40 up or to 35 down by fives, and a multiple moves by whole strides.
    pub fn stepped(self, from: i64, offset: i64) -> i64 {
        let stride = self.stride_at(from);
        let below = from.div_euclid(stride) * stride;
        if from == below || offset == 0 {
            return from + offset * stride;
        }
        if offset > 0 {
            below + offset * stride
        } else {
            below + (offset + 1) * stride
        }
    }
}
