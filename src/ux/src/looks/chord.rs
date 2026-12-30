// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a chord, in its window of settings: its lists side by side, with the Borrow scale fly-out over them where
//! it is open; under them the line of its other settings; and under that the sentences that say the chord, over its
//! notes on a keyboard; and the row of the lists or of the fly-out under a character of the drawing.

use llamatron_document::Document;
use llamatron_drawing::chord_keyboard::chord_drawing;
use llamatron_drawing::chord_lists::{width, ChordListsDrawing, VISIBLE_ROWS};
use llamatron_drawing::drawn::Drawing;
use llamatron_model::addresses::chord_ref::ChordRef;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_session::chord_page::{ChordListRow, ChordPage};
use llamatron_session::navigation::focus::Focus;

use crate::description::details::UiDetailsDescription;
use crate::description::drawing::UiDrawing;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::pages::UiShownVisit;
use crate::subwindows::drawn_window::{
    lay_flyout_over, mark_cursor, UiDrawnCursor, BOX_INDENT, BOX_SIDES, BOX_TOP, FLYOUT_SHIFT,
};
use crate::window::input::UiGridCell;

/// The lines the fly-out's box covers at least: the lists' heading, their rows and the blank line under them.
const FLYOUT_LINES: usize = 1 + VISIBLE_ROWS + 1;
/// The columns right of the last list that the cursor's outline reaches into.
const CURSOR_EDGE: usize = 1;

fn drawing(page: &ChordPage, cursor_list: Option<ChordList>) -> ChordListsDrawing<'_> {
    ChordListsDrawing {
        choice: &page.choice,
        rows: ChordList::ALL.map(|list| page.row(list)),
        list: cursor_list,
        flyout: page.flyout.map(|open| (open.scale_row, open.type_index)),
    }
}

/// Where the cursor is drawn: on the fly-out's row where it is open, else on its list's; none where it is beside them.
fn drawn_cursor(drawing: &ChordListsDrawing<'_>) -> Option<UiDrawnCursor> {
    match drawing.flyout_cursor() {
        Some(row) => Some(UiDrawnCursor {
            line: BOX_TOP + row,
            column: FLYOUT_SHIFT + BOX_INDENT,
            width: width() - FLYOUT_SHIFT - BOX_SIDES - BOX_INDENT,
        }),
        None => {
            let (line, column, width) = drawing.cursor_cell()?;
            Some(UiDrawnCursor { line, column, width })
        }
    }
}

fn draw_lists(lists: &ChordListsDrawing<'_>) -> Drawing {
    let lines = lists.lines();
    let mut drawn = match lists.flyout_lines() {
        Some(flyout) => lay_flyout_over(lines, &flyout, width(), FLYOUT_LINES),
        None => Drawing::from_lines(&lines),
    };
    drawn.widen_to(width() + CURSOR_EDGE);
    mark_cursor(&mut drawn, drawn_cursor(lists).as_ref());
    drawn
}

/// A chord's page as a visit shows it.
pub(super) fn describe_chord(
    document: &Document,
    chord: &ChordRef,
    (page, shown): (&UiSourcedPage, &UiShownVisit),
) -> Option<UiDetailsDescription> {
    let mut described = describe_sourced_page(page, None, document)?;
    let lists = ChordPage::new(document, &shown.visit, shown.scale_flyout)?;
    let has_cursor = shown.visit.cursor == Some(Focus::GridCell);
    let target = described.next_target();
    let drawn = draw_lists(&drawing(&lists, has_cursor.then(|| lists.list())));
    described.opening = Some(UiDrawing::new(Some(target), drawn));
    let scope = document.scope();
    let sentences = chord.words(scope)?.sentences();
    let said = chord_drawing(&sentences, &chord.sounding_notes(scope), width());
    described.grid = Some(UiDrawing::new(None, said));
    Some(described)
}

/// The row under a character of the lists' drawing: while the fly-out is open, a row of the fly-out; else a list's row;
/// none elsewhere.
pub(crate) fn chord_row_at(page: &ChordPage, cell: UiGridCell) -> Option<ChordListRow> {
    let (line, column) = (cell.line as usize, cell.column as usize);
    let drawing = drawing(page, Some(page.list()));
    if page.flyout.is_some() {
        return drawing.flyout_row_at(line.checked_sub(BOX_TOP)?).map(ChordListRow::OfFlyout);
    }
    let (list, row) = drawing.row_at(line, column)?;
    Some(ChordListRow::OfList(list, row))
}
