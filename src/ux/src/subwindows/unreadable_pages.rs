// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog naming each page file the window could not read, beside why, so that a page that opens nothing is never
//! silent: a window built before its pages' descriptions changed reads none of them.

use llamatron_strings::text::window::ERR_WINDOW_UNREADABLE_PAGES;

use crate::actions::{ActionId, ActionStanding};
use crate::description::button_bar::BarButton;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::sample_pages::page_sample::UnreadablePage;

/// The first of the dialog's targets, past the keys list's.
const FIRST_TARGET: u32 = 8000;

/// The dialog, a row a page file that does not read with why; none where every page file reads.
pub fn unreadable_pages(unreadable: &[UnreadablePage]) -> Option<SubwindowDescription> {
    if unreadable.is_empty() {
        return None;
    }
    let rows = unreadable.iter().map(|page| vec![page.name.clone(), page.reason.clone()]);
    let list = ListDescription::of_rows(rows.collect(), FIRST_TARGET);
    Some(SubwindowDescription::Open {
        title: ERR_WINDOW_UNREADABLE_PAGES.to_string(),
        close: BarButton::of(ActionId::Back, ActionStanding::Applies),
        look: Box::new(PageDescription::List(list)),
    })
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
        let page = UnreadablePage { name: PAGE.into(), reason: REASON.into() };
        let Some(SubwindowDescription::Open { title, look, .. }) = unreadable_pages(&[page]) else {
            panic!("a dialog opens");
        };
        assert_eq!(title, ERR_WINDOW_UNREADABLE_PAGES);
        let PageDescription::List(list) = *look else { panic!("the dialog lists the pages") };
        let cells: Vec<&str> = list.rows[0].cells.iter().map(|cell| cell.text.as_str()).collect();
        assert_eq!(cells, [PAGE, REASON]);
    }
}
