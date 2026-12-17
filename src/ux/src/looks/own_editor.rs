// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own: under the stripe of the page its field stands on, the row it edits drawn
//! as every front end draws it at the glass's width, the cursor in it; and the step and the gauge's level drawn under
//! the pointer.

use llamatron_document::Document;
use llamatron_drawing::step_row::StepRowDrawing;
use llamatron_model::pages::own_editors::{EditedSetting, StepPlace};
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::side_showing;
use llamatron_session::own_editor::EditorPage;

use crate::description::details::{UiDetailsDescription, UiPageStripe};
use crate::description::grid::UiCharacterGrid;
use crate::looks::bespoke::pattern::drawing_room;
use crate::looks::bespoke::{character_grid, drawn_page};
use crate::looks::pages::UiShownVisit;
use crate::window::input::{UiGlassRoom, UiGridCell};
use crate::window::targets::UiTargetId;

/// The target the editor's drawing stands for, the page's only one.
const DRAWING: UiTargetId = UiTargetId(1);

/// A setting's own editor, its cursor on the place its visit holds, drawn in the room the glass has: the stripe of the
/// page of the object the setting is of, over the row's drawing, the cursor in it as the page opens; none where the set
/// holds no such setting.
pub fn describe_own_editor(
    document: &Document,
    object: &PageObject,
    edited: &EditedSetting,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let scope = document.scope();
    let stripe = UiPageStripe::of(object, side_showing(&edited.rows.address()), scope)?;
    let page = EditorPage { document, edited, place: shown.visit.editor_place };
    let lines = with_drawing(&page, shown.room, |drawing| drawing.lines())?;
    let grid = UiCharacterGrid { target: Some(DRAWING), ..character_grid(&lines) };
    let mut described = drawn_page(stripe, grid);
    described.cursor = Some(DRAWING);
    Some(described)
}

/// The place of an editor's row drawn at a character of a target, and the level of its gauge there; none off the
/// row's cells or off its drawing.
pub(crate) fn place_on_cell(
    page: &EditorPage<'_>,
    room: Option<UiGlassRoom>,
    target: UiTargetId,
    cell: UiGridCell,
) -> Option<(StepPlace, Option<i64>)> {
    let (line, column) = (cell.line as usize, cell.column as usize);
    let found = with_drawing(page, room, |drawing| {
        Some((drawing.place_on_cell(line, column)?, drawing.level_on_line(line)))
    });
    found.flatten().filter(|_| target == DRAWING)
}

/// The level of an editor's gauge a drag stands at on a character, held to the gauge's top and bottom; none on a row
/// of switches.
pub(crate) fn level_toward(
    page: &EditorPage<'_>,
    room: Option<UiGlassRoom>,
    cell: UiGridCell,
) -> Option<i64> {
    with_drawing(page, room, |drawing| drawing.level_toward(cell.line as usize)).flatten()
}

/// What a reading of the editor's drawing at the glass's width gives, its cursor on the page's; none where the set
/// holds no such setting.
fn with_drawing<T>(
    page: &EditorPage<'_>,
    room: Option<UiGlassRoom>,
    read: impl FnOnce(&StepRowDrawing<'_>) -> T,
) -> Option<T> {
    let editor = page.edited.editor()?;
    let held = page.held()?;
    let lock = page.lock();
    let width = drawing_room(room).width;
    Some(read(&StepRowDrawing { editor, held: &held, place: page.cursor(), lock, width }))
}
