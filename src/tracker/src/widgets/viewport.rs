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

/// A scrolling list whose items have different sizes.
pub struct VariableSizeList<'a> {
    pub item_count: usize,
    pub visible_size: usize,
    /// Measures a range, not one item, because a list can draw lines between its items.
    pub size_of: &'a dyn Fn(Range<usize>) -> usize,
}

impl VariableSizeList<'_> {
    /// Returns the first visible item.
    pub fn scroll_to_cursor(&self, previous_first: usize, cursor: Option<usize>) -> usize {
        let last = self.item_count.saturating_sub(1);
        let Some(cursor) = cursor.map(|cursor| cursor.min(last)) else {
            return previous_first.min(last);
        };
        let mut first = previous_first.min(cursor);
        while first < cursor && !self.fits(first..cursor + 1) {
            first += 1;
        }
        first
    }

    /// Scrolls back while there is enough empty space after the last item to show one more.
    pub fn fill_empty_space(&self, first: usize) -> usize {
        let mut first = first;
        while first > 0 && self.fits(first - 1..self.item_count) {
            first -= 1;
        }
        first
    }

    /// Includes the item at `first` even if it doesn't fit.
    pub fn visible_items(&self, first: usize) -> Range<usize> {
        let mut end = first + 1;
        while end < self.item_count && self.fits(first..end + 1) {
            end += 1;
        }
        first..end.min(self.item_count)
    }

    fn fits(&self, items: Range<usize>) -> bool {
        (self.size_of)(items) <= self.visible_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [usize; 5] = [1, 2, 4, 1, 1];
    const TEST_LIMIT: usize = 9;

    fn total_size(items: Range<usize>) -> usize {
        SIZES[items].iter().sum()
    }

    fn variable_size_list(visible_size: usize) -> VariableSizeList<'static> {
        VariableSizeList {
            item_count: SIZES.len(),
            visible_size,
            size_of: &total_size,
        }
    }

    #[test]
    fn a_variable_size_list_shows_the_cursor_at_any_size() {
        for visible_size in 0..TEST_LIMIT {
            let list = variable_size_list(visible_size);
            for previous_first in 0..TEST_LIMIT {
                for cursor in 0..SIZES.len() {
                    let first = list.scroll_to_cursor(previous_first, Some(cursor));
                    let visible = list.visible_items(first);
                    assert!(
                        visible.contains(&cursor),
                        "{visible_size} {previous_first} {cursor}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_variable_size_list_does_not_scroll_while_the_cursor_is_visible() {
        let list = variable_size_list(total_size(0..SIZES.len()));
        for first in 0..SIZES.len() {
            assert_eq!(list.scroll_to_cursor(first, None), first);
            assert_eq!(list.scroll_to_cursor(first, Some(SIZES.len() - 1)), first);
        }
    }

    #[test]
    fn filling_empty_space_leaves_no_space_for_another_item() {
        for visible_size in 0..TEST_LIMIT {
            let list = variable_size_list(visible_size);
            let first = list.fill_empty_space(SIZES.len() - 1);
            assert_eq!(list.visible_items(first).end, SIZES.len());
            assert!(first == 0 || total_size(first - 1..SIZES.len()) > visible_size);
        }
    }

    fn lists_of_size(item_count: usize, visible_count: usize) -> Vec<ScrollingList> {
        let mut lists = Vec::new();
        for previous_first in 0..TEST_LIMIT {
            for cursor in 0..item_count {
                lists.push(ScrollingList {
                    item_count,
                    visible_count,
                    previous_first,
                    cursor,
                });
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
