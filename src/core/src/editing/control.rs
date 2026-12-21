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

    /// A number moved some steps of its stride and held to its lowest and highest: it lands on the stride's multiples,
    /// one between them going to the next multiple in the direction moved, such as 37 to 40 up or to 35 down by fives,
    /// and a multiple moving by whole strides; a step that would pass either end stops there, and one from an end
    /// outward leaves the number where it is.
    pub fn stepped(self, from: i64, offset: i64, (lowest, highest): (i64, i64)) -> i64 {
        let stride = self.stride_at(from);
        let below = from.div_euclid(stride) * stride;
        let moved = if from == below || offset == 0 {
            from + offset * stride
        } else if offset > 0 {
            below + offset * stride
        } else {
            below + (offset + 1) * stride
        };
        moved.clamp(lowest, highest)
    }
}

#[cfg(test)]
mod tests {
    use super::Strides;

    /// A range of numbers stepped by fives, and one stepped by ones.
    const RANGE: (i64, i64) = (0, 100);
    const VOICES: (i64, i64) = (2, 6);

    /// Steps up and down.
    const UP: i64 = 1;
    const DOWN: i64 = -1;

    #[test]
    fn a_step_moves_a_number_by_its_stride_onto_the_strides_multiples() {
        let (between, next_up, next_down) = (37, 40, 35);
        assert_eq!(Strides::PERCENT.stepped(between, UP, RANGE), next_up);
        assert_eq!(Strides::PERCENT.stepped(between, DOWN, RANGE), next_down);
        let (multiple, two_up, after) = (40, 2, 50);
        assert_eq!(Strides::PERCENT.stepped(multiple, two_up, RANGE), after);
        let second_voice = 3;
        assert_eq!(Strides::ONES.stepped(VOICES.0, UP, VOICES), second_voice);
    }

    #[test]
    fn a_step_out_from_either_end_leaves_the_number_at_that_end() {
        let (lowest, highest) = VOICES;
        assert_eq!(Strides::ONES.stepped(highest, UP, VOICES), highest);
        assert_eq!(Strides::ONES.stepped(lowest, DOWN, VOICES), lowest);
        assert_eq!(Strides::PERCENT.stepped(RANGE.1, UP, RANGE), RANGE.1);
        assert_eq!(Strides::PERCENT.stepped(RANGE.0, DOWN, RANGE), RANGE.0);
    }

    #[test]
    fn a_step_that_would_pass_an_end_stops_at_it() {
        let (near_highest, near_lowest, three_up) = (98, 3, 3);
        assert_eq!(Strides::PERCENT.stepped(near_highest, UP, RANGE), RANGE.1);
        assert_eq!(Strides::PERCENT.stepped(near_lowest, DOWN, RANGE), RANGE.0);
        assert_eq!(Strides::TIME.stepped(RANGE.1, three_up, RANGE), RANGE.1);
    }

    #[test]
    fn a_step_finer_near_none_takes_the_stride_beside_its_bound() {
        let time_range = (0, 10_000);
        let (short, short_after) = (10, 11);
        let (middle, middle_after) = (300, 310);
        let (long, long_before) = (3000, 2900);
        assert_eq!(Strides::TIME.stepped(short, UP, time_range), short_after);
        assert_eq!(Strides::TIME.stepped(middle, UP, time_range), middle_after);
        assert_eq!(Strides::TIME.stepped(long, DOWN, time_range), long_before);
    }
}
