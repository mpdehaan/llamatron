// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one window onto a run of places longer than its room: a list's rows, a box's lines, an editor's steps. Every
//! scrolled thing works out where its window starts here, by one of two ways of following the place that must be shown.

use std::ops::Range;

use llamatron_names::units::HALVES;

/// How a window follows the place that must be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// Moves as little as keeps the place in sight: the settings pages, the tab box, the step editors.
    LeastScroll,
    /// Keeps the place in the middle where the run allows, the window full at either end: the list pages, the pickers.
    Centered,
}

/// A window onto a run of places: how many places there are, how many the window has room for, where the window
/// started before, and the place it must show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub count: usize,
    pub room: usize,
    pub start: usize,
    pub important: usize,
}

impl Window {
    /// The places a window with room for so many shows of a run of places, centered on one of them.
    pub fn centered_on(count: usize, important: usize, room: usize) -> Range<usize> {
        let window = Window {
            count,
            room,
            start: 0,
            important,
        };
        window.shown(Follow::Centered)
    }

    /// The first place the window shows, followed the given way. A run that fits its room starts at its first place.
    pub fn first_visible(&self, follow: Follow) -> usize {
        let last_start = self.count.saturating_sub(self.room);
        match follow {
            Follow::Centered => self
                .important
                .saturating_sub(self.room / HALVES)
                .min(last_start),
            Follow::LeastScroll => self.least_scroll_start(last_start),
        }
    }

    /// The places the window shows, followed the given way.
    pub fn shown(&self, follow: Follow) -> Range<usize> {
        let first = self.first_visible(follow);
        first..(first + self.room).min(self.count)
    }

    /// The start that keeps the important place in sight, moved as little as it can from where it was.
    fn least_scroll_start(&self, last_start: usize) -> usize {
        let first = self.start.min(last_start);
        if self.important < first {
            self.important
        } else if self.important >= first + self.room {
            // A place past the run's end, as a page asks of a list that shrank, shows the run's end.
            (self.important + 1 - self.room).min(last_start)
        } else {
            first
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The most of each number the tests try.
    const MOST: usize = 9;

    /// Every window of a run of so many places with room for so many: every start and every place inside the run.
    fn windows_of(count: usize, room: usize) -> Vec<Window> {
        let mut windows = Vec::new();
        for start in 0..MOST {
            for important in 0..count {
                windows.push(Window {
                    count,
                    room,
                    start,
                    important,
                });
            }
        }
        windows
    }

    /// Every window up to a small bound.
    fn every_window() -> Vec<Window> {
        let mut windows = Vec::new();
        for count in 1..MOST {
            for room in 1..MOST {
                windows.extend(windows_of(count, room));
            }
        }
        windows
    }

    #[test]
    fn either_way_shows_the_important_place_and_no_blank_past_the_end() {
        for window in every_window() {
            for follow in [Follow::LeastScroll, Follow::Centered] {
                let shown = window.shown(follow);
                assert!(shown.contains(&window.important), "{window:?} {follow:?}");
                assert_eq!(
                    shown.len(),
                    window.room.min(window.count),
                    "{window:?} {follow:?}"
                );
            }
        }
    }

    #[test]
    fn least_scroll_keeps_its_start_while_the_place_is_in_sight() {
        for window in every_window() {
            let first = window.first_visible(Follow::LeastScroll);
            let kept = window.start.min(window.count.saturating_sub(window.room));
            let in_sight = (kept..kept + window.room).contains(&window.important);
            if in_sight {
                assert_eq!(first, kept, "{window:?}");
            } else {
                assert!(first == window.important || first + window.room == window.important + 1);
            }
        }
    }

    #[test]
    fn centered_keeps_the_place_nearest_the_middle_the_run_allows() {
        for window in every_window() {
            let first = window.first_visible(Follow::Centered);
            let middle = window.room / HALVES;
            let room_after = window.count.saturating_sub(window.room);
            let wanted = window.important.saturating_sub(middle);
            assert_eq!(first, wanted.min(room_after), "{window:?}");
        }
    }
}
