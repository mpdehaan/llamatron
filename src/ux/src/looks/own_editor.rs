// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's own editor on a page: the row it edits drawn as every front end draws it at the glass's width, under a
//! page's settings, or as a page of its own in the group of the page its field is on, the cursor in it; and the step
//! and the gauge's level drawn under the pointer.

use llamatron_document::Document;
use llamatron_drawing::step_row::StepRowDrawing;
use llamatron_model::pages::artwork::PageArtwork;
use llamatron_model::pages::own_editors::{EditedSetting, StepPlace};
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::own_editor::EditorPage;

use crate::description::details::{page_color, UiDetailsDescription};
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::drawn_page;
use crate::looks::bespoke::pattern::drawing_room;
use crate::looks::pages::UiShownVisit;
use crate::window::input::{UiGlassRoom, UiGridCell};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The target of the drawing of an editor that is a page of its own, the page's only one.
const DRAWING: UiTargetId = UiTargetId(UiTargetRange::Page.first());

/// A setting's own editor, its cursor on the place its visit holds, drawn in the room the glass has: the group of the
/// page of the object the setting is of, and the row's drawing, the cursor in it as the page opens, under the picture
/// of the object's page where the editor is its body; none where the set holds no such setting.
pub fn describe_own_editor(
    document: &Document,
    object: &PageObject,
    edited: &EditedSetting,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    if !object.exists(document.scope()) {
        return None;
    }
    let row = edited_row(document, edited, shown, DRAWING)?;
    let mut described = drawn_page(page_color(object), row);
    described.cursor = Some(DRAWING);
    described.artwork = body_artwork(object, &shown.visit.address);
    Some(described)
}

/// The row a setting is edited as, its cursor on the place its visit has, drawn in the room the glass has, under a
/// target; none where the set has no such setting.
pub fn edited_row(
    document: &Document,
    edited: &EditedSetting,
    shown: &UiShownVisit,
    target: UiTargetId,
) -> Option<UiDrawing> {
    let page = EditorPage { document, edited, place: shown.visit.editor_place };
    let drawing = with_drawing(&page, shown.room, |row| row.drawing())?;
    Some(UiDrawing::new(Some(target), drawing))
}

/// The picture of the object's page where the editor is that page's body, as a groove's cells are its page; none for
/// a setting's own editor opened from another page.
fn body_artwork(object: &PageObject, address: &PageAddress) -> Option<PageArtwork> {
    let is_page_body = !matches!(address, PageAddress::OwnEditor(_));
    Page::of(object).artwork().filter(|_| is_page_body).cloned()
}

/// The place of an editor's row drawn at a character of its drawing, and the level of its gauge there; none off the
/// row's cells.
pub(crate) fn place_on_cell(
    page: &EditorPage<'_>,
    room: Option<UiGlassRoom>,
    cell: UiGridCell,
) -> Option<(StepPlace, Option<i64>)> {
    let (line, column) = (cell.line as usize, cell.column as usize);
    let found = with_drawing(page, room, |drawing| {
        Some((drawing.place_on_cell(line, column)?, drawing.level_on_line(line)))
    });
    found.flatten()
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
