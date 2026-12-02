// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one window onto a run of places longer than its room: a list's rows, a box's lines, an editor's steps. Every
//! scrolled thing works out where its window starts here, by one of two ways of following the place that must be shown.

use std::ops::Range;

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
            Follow::Centered => self.important.saturating_sub(self.room / 2).min(last_start),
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

/// A window onto a run of places of different sizes: how many places there are, the room the window has, and the size
/// of any run of neighboring places, which need not be the sum of theirs, as a rule between two may be left out.
pub struct SizedWindow<'a> {
    pub count: usize,
    pub room: usize,
    pub size_of: &'a dyn Fn(Range<usize>) -> usize,
}

impl SizedWindow<'_> {
    /// The first place shown, moved from where it was only as far as keeps a place in sight, where there is one to keep.
    pub fn first_visible(&self, start: usize, important: Option<usize>) -> usize {
        let last = self.count.saturating_sub(1);
        let Some(important) = important.map(|place| place.min(last)) else {
            return start.min(last);
        };
        let mut first = start.min(important);
        while first < important && !self.fits(first..important + 1) {
            first += 1;
        }
        first
    }

    /// A first place moved back while the run from it to the end still fits, so that no room is left empty after it.
    pub fn filled_to_end(&self, first: usize) -> usize {
        let mut first = first;
        while first > 0 && self.fits(first - 1..self.count) {
            first -= 1;
        }
        first
    }

    /// The places shown from the first on: as many as fit, and one at least where there are any.
    pub fn shown_from(&self, first: usize) -> Range<usize> {
        let mut end = first + 1;
        while end < self.count && self.fits(first..end + 1) {
            end += 1;
        }
        first..end.min(self.count)
    }

    fn fits(&self, places: Range<usize>) -> bool {
        (self.size_of)(places) <= self.room
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sizes of a run of places, the third larger than the rest.
    const SIZES: [usize; 5] = [1, 2, 4, 1, 1];

    /// The total size of some of the places.
    fn total_size(places: Range<usize>) -> usize {
        SIZES[places].iter().sum()
    }

    /// A window onto the places with so much room.
    fn sized_window(room: usize) -> SizedWindow<'static> {
        SizedWindow {
            count: SIZES.len(),
            room,
            size_of: &total_size,
        }
    }

    #[test]
    fn a_sized_window_shows_the_important_place_however_little_room_there_is() {
        for room in 0..MOST {
            let window = sized_window(room);
            for start in 0..MOST {
                for important in 0..SIZES.len() {
                    let first = window.first_visible(start, Some(important));
                    let shown = window.shown_from(first);
                    assert!(shown.contains(&important), "{room} {start} {important}");
                }
            }
        }
    }

    #[test]
    fn a_sized_window_stays_where_it_was_while_the_place_is_in_sight() {
        let room = total_size(0..SIZES.len());
        let window = sized_window(room);
        for start in 0..SIZES.len() {
            assert_eq!(window.first_visible(start, None), start);
            assert_eq!(window.first_visible(start, Some(SIZES.len() - 1)), start);
        }
    }

    #[test]
    fn a_sized_window_filled_to_its_end_leaves_no_room_for_one_more() {
        for room in 0..MOST {
            let window = sized_window(room);
            let last = SIZES.len() - 1;
            let first = window.filled_to_end(last);
            assert_eq!(window.shown_from(first).end, SIZES.len());
            assert!(first == 0 || total_size(first - 1..SIZES.len()) > room);
        }
    }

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
            let middle = window.room / 2;
            let room_after = window.count.saturating_sub(window.room);
            let wanted = window.important.saturating_sub(middle);
            assert_eq!(first, wanted.min(room_after), "{window:?}");
        }
    }
}
