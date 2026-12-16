// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own: under the stripe of the page its field stands on, the row it edits drawn
//! as every front end draws it, the cursor in it; and the step drawn under the pointer.

use llamatron_document::Document;
use llamatron_drawing::switch_row::SwitchRowDrawing;
use llamatron_model::pages::own_editors::{EditedRow, EditedSetting};
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::own_editor::EditorPage;

use crate::description::details::UiDetailsDescription;
use crate::description::grid::UiCharacterGrid;
use crate::looks::bespoke::{character_grid, drawn_page};
use crate::looks::pages::object_page;
use crate::window::input::UiGridCell;
use crate::window::targets::UiTargetId;

/// The target the editor's drawing stands for, the page's only one.
const DRAWING: UiTargetId = UiTargetId(1);

/// A setting's own editor, its cursor on a step: the stripe of the page of what the setting is of, over the row's
/// drawing, the cursor in it as the page opens; none where the set holds no such setting.
pub fn describe_own_editor(
    document: &Document,
    edited: &EditedSetting,
    step: usize,
) -> Option<UiDetailsDescription> {
    let object = PageObject::showing(&edited.rows.address())?;
    let stripe = object_page(&object, document)?.stripe;
    let page = EditorPage { document, edited, step };
    let lines = with_drawing(&page, |drawing| drawing.lines())?;
    let grid = UiCharacterGrid { target: Some(DRAWING), ..character_grid(&lines) };
    let mut described = drawn_page(stripe, grid);
    described.cursor = Some(DRAWING);
    Some(described)
}

/// The step of an editor's row drawn at a character of a target; none off the row's cells or off its drawing.
pub(crate) fn step_on_cell(
    page: &EditorPage<'_>,
    target: UiTargetId,
    cell: UiGridCell,
) -> Option<usize> {
    let at = (cell.line as usize, cell.column as usize);
    with_drawing(page, |drawing| drawing.step_on_cell(at.0, at.1))
        .flatten()
        .filter(|_| target == DRAWING)
}

/// What a reading of the editor's drawing gives, its cursor on the page's; none where the set holds no such setting.
fn with_drawing<T>(
    page: &EditorPage<'_>,
    read: impl FnOnce(&SwitchRowDrawing<'_>) -> T,
) -> Option<T> {
    let EditedRow::Switches(row) = &page.edited.editor()?.row;
    let switches = page.switches()?;
    Some(read(&SwitchRowDrawing { row, switches: &switches, step: page.cursor_step() }))
}
