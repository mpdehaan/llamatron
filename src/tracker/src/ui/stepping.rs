// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which way a key moves, and moving a place through a list: an arrow pressed is a direction, made once from the key,
//! and a step back or forward moves a place through a list, stopping at both ends and safe on an empty list.

use llamatron_names::keys;

/// Back or forward, one place through a list or one step of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Back,
    Forward,
}

impl Step {
    /// The step as a signed count of places: one back or one forward.
    pub fn offset(self) -> i64 {
        match self {
            Step::Back => -1,
            Step::Forward => 1,
        }
    }
}

/// Which way an arrow key points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// The direction an arrow key points, or None for any other key.
    pub fn of_key(key: &str) -> Option<Direction> {
        match key {
            keys::UP => Some(Direction::Up),
            keys::DOWN => Some(Direction::Down),
            keys::LEFT => Some(Direction::Left),
            keys::RIGHT => Some(Direction::Right),
            _ => None,
        }
    }

    /// Whether the direction moves between rows rather than along one.
    pub fn is_vertical(self) -> bool {
        matches!(self, Direction::Up | Direction::Down)
    }

    /// The step the direction takes along its own axis: up and left go back, down and right forward.
    pub fn step(self) -> Step {
        match self {
            Direction::Up | Direction::Left => Step::Back,
            Direction::Down | Direction::Right => Step::Forward,
        }
    }
}

/// The direction of a key a binding of arrows passed: its own, and Right for any other key.
pub fn arrow_direction(key: &str) -> Direction {
    Direction::of_key(key).unwrap_or(Direction::Right)
}

/// The step an arrow key takes along its own axis, and forward for any other key.
pub fn arrow_step(key: &str) -> Step {
    Direction::of_key(key).map_or(Step::Forward, Direction::step)
}

/// A place moved one step through a list of `count` places, stopping at both ends; the first place in an empty list.
pub fn stepped_place(place: usize, count: usize, step: Step) -> usize {
    offset_place(place, count, step.offset())
}

/// A place moved a signed count of places through a list of `count` places, stopping at both ends; the first place in
/// an empty list.
pub fn offset_place(place: usize, count: usize, offset: i64) -> usize {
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
        assert_eq!(stepped_place(first, count, Step::Back), first);
        assert_eq!(stepped_place(last, count, Step::Forward), last);
        assert_eq!(stepped_place(first, count, Step::Forward), first + 1);
        assert_eq!(stepped_place(last, count, Step::Back), last - 1);
    }

    #[test]
    fn an_empty_list_keeps_the_first_place() {
        let empty = 0;
        let first = 0;
        assert_eq!(stepped_place(first, empty, Step::Back), first);
        assert_eq!(stepped_place(first, empty, Step::Forward), first);
    }

    #[test]
    fn a_place_past_a_shortened_list_comes_back_inside_it() {
        let count = 2;
        let past = 5;
        let last = count - 1;
        assert_eq!(stepped_place(past, count, Step::Back), last);
        assert_eq!(stepped_place(past, count, Step::Forward), last);
    }

    #[test]
    fn each_arrow_is_a_direction_and_its_step() {
        let arrows = [
            (keys::UP, Direction::Up, Step::Back),
            (keys::DOWN, Direction::Down, Step::Forward),
            (keys::LEFT, Direction::Left, Step::Back),
            (keys::RIGHT, Direction::Right, Step::Forward),
        ];
        for (key, direction, step) in arrows {
            assert_eq!(Direction::of_key(key), Some(direction));
            assert_eq!(direction.step(), step);
        }
        assert_eq!(Direction::of_key(keys::ENTER), None);
    }
}
