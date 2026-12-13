// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog naming each page file the window could not read, beside why, so that a page that opens nothing is never
//! silent: a window built before its pages' descriptions changed reads none of them.

use llamatron_strings::text::window::ERR_WINDOW_UNREADABLE_PAGES;

use crate::captured_pages::page_capture::UiUnreadablePage;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;

/// The first of the dialog's targets, past the keys list's.
const FIRST_TARGET: u32 = 8000;

/// The dialog, a row a page file that does not read with why; none where every page file reads.
pub fn unreadable_pages(unreadable: &[UiUnreadablePage]) -> Option<UiSubwindowDescription> {
    if unreadable.is_empty() {
        return None;
    }
    let rows = unreadable.iter().map(|page| vec![page.name.clone(), page.reason.clone()]);
    let list = UiListDescription::of_rows(rows.collect(), FIRST_TARGET);
    let look = UiPageDescription::List(list);
    Some(UiSubwindowDescription::dialog(ERR_WINDOW_UNREADABLE_PAGES, look, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page file that does not read, and why.
    const PAGE: &str = "a track's page";
    const REASON: &str = "unknown field `envelope`";

    #[test]
    fn a_page_file_that_does_not_read_is_named_with_why_in_a_dialog_and_none_opens_where_all_read()
    {
        assert_eq!(unreadable_pages(&[]), None);
        let page = UiUnreadablePage { name: PAGE.into(), reason: REASON.into() };
        let Some(UiSubwindowDescription::Open { title, look, .. }) = unreadable_pages(&[page])
        else {
            panic!("a dialog opens");
        };
        assert_eq!(title, ERR_WINDOW_UNREADABLE_PAGES);
        let UiPageDescription::List(list) = *look else { panic!("the dialog lists the pages") };
        let cells: Vec<&str> = list.rows[0].cells.iter().map(|cell| cell.text.as_str()).collect();
        assert_eq!(cells, [PAGE, REASON]);
    }
}
