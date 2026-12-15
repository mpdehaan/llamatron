// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Turns keys into directions, and moves an index through a list without passing its ends.

use crate::keys::constants::keys;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StepWay {
    Back,
    Forward,
}

impl StepWay {
    pub(crate) fn offset(self) -> i64 {
        match self {
            StepWay::Back => -1,
            StepWay::Forward => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArrowDirection {
    Up,
    Down,
    Left,
    Right,
}

impl ArrowDirection {
    pub(crate) fn of_key(key: &str) -> Option<ArrowDirection> {
        match key {
            keys::UP => Some(ArrowDirection::Up),
            keys::DOWN => Some(ArrowDirection::Down),
            keys::LEFT => Some(ArrowDirection::Left),
            keys::RIGHT => Some(ArrowDirection::Right),
            _ => None,
        }
    }

    pub(crate) fn is_vertical(self) -> bool {
        matches!(self, ArrowDirection::Up | ArrowDirection::Down)
    }

    pub(crate) fn step(self) -> StepWay {
        match self {
            ArrowDirection::Up | ArrowDirection::Left => StepWay::Back,
            ArrowDirection::Down | ArrowDirection::Right => StepWay::Forward,
        }
    }
}

/// Returns Right for a key that is not an arrow.
pub(crate) fn arrow_direction(key: &str) -> ArrowDirection {
    ArrowDirection::of_key(key).unwrap_or(ArrowDirection::Right)
}

/// Returns Forward for a key that is not an arrow.
pub(crate) fn arrow_step(key: &str) -> StepWay {
    ArrowDirection::of_key(key).map_or(StepWay::Forward, ArrowDirection::step)
}

pub(crate) fn stepped_place(place: usize, count: usize, step: StepWay) -> usize {
    offset_place(place, count, step.offset())
}

pub(crate) fn offset_place(place: usize, count: usize, offset: i64) -> usize {
    let last = count.saturating_sub(1);
    let moved = place.saturating_add_signed(offset as isize);
    moved.min(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_moved_several_places_stops_at_both_ends() {
        let count = 5;
        let middle = 2;
        let far = 9;
        let near = 2;
        assert_eq!(offset_place(middle, count, far), count - 1);
        assert_eq!(offset_place(middle, count, -far), 0);
        assert_eq!(offset_place(middle, count, near), middle + near as usize);
        assert_eq!(offset_place(middle, 0, 1), 0);
    }

    #[test]
    fn a_place_stops_at_both_ends() {
        let count = 3;
        let first = 0;
        let last = count - 1;
        assert_eq!(stepped_place(first, count, StepWay::Back), first);
        assert_eq!(stepped_place(last, count, StepWay::Forward), last);
        assert_eq!(stepped_place(first, count, StepWay::Forward), first + 1);
        assert_eq!(stepped_place(last, count, StepWay::Back), last - 1);
    }

    #[test]
    fn an_empty_list_keeps_the_first_place() {
        let empty = 0;
        let first = 0;
        assert_eq!(stepped_place(first, empty, StepWay::Back), first);
        assert_eq!(stepped_place(first, empty, StepWay::Forward), first);
    }

    #[test]
    fn a_place_past_a_shortened_list_comes_back_inside_it() {
        let count = 2;
        let past = 5;
        let last = count - 1;
        assert_eq!(stepped_place(past, count, StepWay::Back), last);
        assert_eq!(stepped_place(past, count, StepWay::Forward), last);
    }

    #[test]
    fn each_arrow_is_a_direction_and_its_step() {
        let arrows = [
            (keys::UP, ArrowDirection::Up, StepWay::Back),
            (keys::DOWN, ArrowDirection::Down, StepWay::Forward),
            (keys::LEFT, ArrowDirection::Left, StepWay::Back),
            (keys::RIGHT, ArrowDirection::Right, StepWay::Forward),
        ];
        for (key, direction, step) in arrows {
            assert_eq!(ArrowDirection::of_key(key), Some(direction));
            assert_eq!(direction.step(), step);
        }
        assert_eq!(ArrowDirection::of_key(keys::ENTER), None);
    }
}
