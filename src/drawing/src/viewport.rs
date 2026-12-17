// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides which items of a long list are visible on screen.

use std::ops::Range;

/// The visible items, with one item in the middle unless it is near an end of the list.
pub fn center_item(item_count: usize, item: usize, visible_count: usize) -> Range<usize> {
    let last_first = item_count.saturating_sub(visible_count);
    let first = item.saturating_sub(visible_count / 2).min(last_first);
    first..(first + visible_count).min(item_count)
}

/// A list that scrolls only to keep the cursor visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollingList {
    pub item_count: usize,
    pub visible_count: usize,
    pub previous_first: usize,
    pub cursor: usize,
}

impl ScrollingList {
    pub fn visible_items(&self) -> Range<usize> {
        let first = self.first_visible();
        first..(first + self.visible_count).min(self.item_count)
    }

    fn first_visible(&self) -> usize {
        let last_first = self.item_count.saturating_sub(self.visible_count);
        let first = self.previous_first.min(last_first);
        if self.cursor < first {
            self.cursor
        } else if self.cursor >= first + self.visible_count {
            // If the cursor is past the end of the list, show the end.
            (self.cursor + 1 - self.visible_count).min(last_first)
        } else {
            first
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_LIMIT: usize = 9;

    fn lists_of_size(item_count: usize, visible_count: usize) -> Vec<ScrollingList> {
        let mut lists = Vec::new();
        for previous_first in 0..TEST_LIMIT {
            for cursor in 0..item_count {
                lists.push(ScrollingList { item_count, visible_count, previous_first, cursor });
            }
        }
        lists
    }

    fn every_small_list() -> Vec<ScrollingList> {
        let mut lists = Vec::new();
        for item_count in 1..TEST_LIMIT {
            for visible_count in 1..TEST_LIMIT {
                lists.extend(lists_of_size(item_count, visible_count));
            }
        }
        lists
    }

    #[test]
    fn both_ways_show_the_cursor_and_leave_no_empty_space() {
        for list in every_small_list() {
            let centered = center_item(list.item_count, list.cursor, list.visible_count);
            for visible in [list.visible_items(), centered] {
                assert!(visible.contains(&list.cursor), "{list:?}");
                let expected_count = list.visible_count.min(list.item_count);
                assert_eq!(visible.len(), expected_count, "{list:?}");
            }
        }
    }

    #[test]
    fn a_scrolling_list_moves_only_when_the_cursor_is_not_visible() {
        for list in every_small_list() {
            let first = list.first_visible();
            let last_first = list.item_count.saturating_sub(list.visible_count);
            let unmoved = list.previous_first.min(last_first);
            if (unmoved..unmoved + list.visible_count).contains(&list.cursor) {
                assert_eq!(first, unmoved, "{list:?}");
            } else {
                assert!(first == list.cursor || first + list.visible_count == list.cursor + 1);
            }
        }
    }

    #[test]
    fn centering_puts_the_cursor_in_the_middle_away_from_the_ends() {
        for list in every_small_list() {
            let visible = center_item(list.item_count, list.cursor, list.visible_count);
            let last_first = list.item_count.saturating_sub(list.visible_count);
            let wanted = list.cursor.saturating_sub(list.visible_count / 2);
            assert_eq!(visible.start, wanted.min(last_first), "{list:?}");
        }
    }
}
