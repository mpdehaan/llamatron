// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The control a front end draws a row with: a hint, which nothing but the drawing depends on.

/// The control that suits a row: text typed in, a value chosen from a list, a number stepped or typed, a number only
/// stepped, a switch turned on and off, a number drawn as a gauge, text typed in a prompt that ENTER opens, such as an
/// arpeggio's steps, or several of a list's names, a switch for each name it offers, such as the draws a scene starts
/// again, its left-out text below them, or a value edited on a page of its own that ENTER opens, such as the
/// generators a scene lists, or a sound picked among its families, each tried by playing it, such as an instrument's
/// General MIDI sound; text of several lines typed in an area of its own size, such as the set's description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Typed,
    Chosen,
    Stepped,
    StepOnly,
    Toggle,
    Gauge(Gauge),
    Prompted,
    MultiPicker,
    OwnEditor,
    SoundPicker,
    TextArea(TextArea),
}

impl ControlKind {
    /// A gauge that grows evenly and steps one at a time.
    pub const GAUGE: ControlKind = ControlKind::Gauge(Gauge::even(Strides::ONES));

    /// Whether the row's value is text typed in, on one line or in an area.
    pub fn is_typed(self) -> bool {
        matches!(self, ControlKind::Typed) || self.typing_area().is_some()
    }

    /// The area the row's text of several lines is typed in; none where it is typed on one line or not typed.
    pub fn typing_area(self) -> Option<TextArea> {
        match self {
            ControlKind::TextArea(area) => Some(area),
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
/// the first bound that the numbers the step passes are under deciding. Each bound is a multiple of the strides on both
/// sides of it, so that a step back from a multiple goes to the multiple the step before came from.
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

    /// The stride a number moves by, up or down: the stride beside the first bound that the numbers next to it that way
    /// are under, else the longest.
    fn stride_from(self, number: i64, direction: i64) -> i64 {
        let passed = if direction > 0 { number } else { number - 1 };
        let found = self.bounds.iter().find(|(below, _)| passed < *below);
        found.map_or(self.longest, |(_, stride)| *stride)
    }

    /// A number moved some steps, up or down, each by the stride where the steps before it have put the number, within
    /// its lowest and highest: a step that would pass either end stops there, and one from an end outward leaves the
    /// number where it is.
    pub fn stepped(self, from: i64, offset: i64, (lowest, highest): (i64, i64)) -> i64 {
        let mut number = from;
        for _ in 0..offset.abs() {
            let next = self.after_one_step(number, offset.signum()).clamp(lowest, highest);
            if next == number {
                break;
            }
            number = next;
        }
        number
    }

    /// A number moved one step up, by 1, or down, by -1, onto its stride's multiples: a multiple moves by the whole
    /// stride, and a number between two goes to the next one that way, such as 37 to 40 up or to 35 down by fives.
    fn after_one_step(self, number: i64, direction: i64) -> i64 {
        let stride = self.stride_from(number, direction);
        let below = number.div_euclid(stride) * stride;
        if number == below || direction > 0 {
            below + direction * stride
        } else {
            below
        }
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

    /// Steps down from the top of a range visit the numbers that steps up from its bottom do, also where the steps get
    /// longer.
    #[test]
    fn a_step_down_goes_back_to_the_number_a_step_up_came_from() {
        for strides in [Strides::PERCENT, Strides::TIME, Strides::TENTH_SECONDS, Strides::HERTZ] {
            let range = (0, 20_000);
            let mut number = range.0;
            while number < range.1 {
                let above = strides.stepped(number, UP, range);
                assert_eq!(strides.stepped(above, DOWN, range), number, "{strides:?} from {above}");
                number = above;
            }
        }
    }

    /// Several steps at once go where as many steps one after another go, each by the stride where the number then is.
    #[test]
    fn several_steps_move_a_number_as_far_as_one_step_after_another() {
        let hertz_range = (20, 20_000);
        let (from, five_up, after_up) = (1800, 5, 2100);
        let (long, three_down, after_down) = (2100, -3, 1900);
        assert_eq!(Strides::HERTZ.stepped(from, five_up, hertz_range), after_up);
        assert_eq!(Strides::HERTZ.stepped(long, three_down, hertz_range), after_down);
    }
}
