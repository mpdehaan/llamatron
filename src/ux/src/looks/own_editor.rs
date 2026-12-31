// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the row of steps that a setting is edited as: among the settings of a box, under a page's settings, or alone on
//! a page of its own. Also finds the step and the gauge's level that are under the pointer.

use llamatron_document::Document;
use llamatron_drawing::step_boxes::StepBoxesDrawing;
use llamatron_drawing::step_drawing::StepDrawing;
use llamatron_drawing::step_row::StepRowDrawing;
use llamatron_model::pages::artwork::PageArtwork;
use llamatron_model::pages::own_editors::{EditedSetting, EditorPlace};
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::own_editor::EditorPage;

use crate::description::details::{UiDetailsDescription, UiFieldControl, UiFieldSubject};
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::pattern::drawing_room;
use crate::looks::pages::UiShownVisit;
use crate::window::input::{UiGlassRoom, UiGridCell};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The target of the drawing of an editor that is a page of its own, the page's only one.
const DRAWING: UiTargetId = UiTargetId(UiTargetRange::Page.first());

/// A setting's own editor, its cursor on the place its visit has, drawn in the room the glass has: the row's drawing, the
/// cursor in it as the page opens, over the picture of the object's page where the editor is its body; none where the
/// set has no such setting.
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
    Some(UiDetailsDescription {
        grid: Some(row),
        cursor: Some(DRAWING),
        artwork: body_artwork(object, &shown.visit.address),
        ..UiDetailsDescription::default()
    })
}

/// The row a setting is edited as, its cursor on the step its visit has, drawn in the room the glass has, under a
/// target; none where the set has no such setting.
pub fn edited_row(
    document: &Document,
    edited: &EditedSetting,
    shown: &UiShownVisit,
    target: UiTargetId,
) -> Option<UiDrawing> {
    let page = EditorPage { document, edited, step: shown.visit.editor_step };
    let drawing = with_drawing(&page, shown.room, |row| row.drawing())?;
    Some(UiDrawing::new(Some(target), drawing))
}

/// The steps of a setting that is edited among the settings of its box, with the cursor on a step; None for any other
/// setting. The drawing has the field's own target.
pub(super) fn steps_in_field(
    document: &Document,
    subject: &UiFieldSubject,
    (target, step): (UiTargetId, usize),
) -> Option<UiDrawing> {
    let edited = subject.edited_setting().filter(EditedSetting::is_in_field)?;
    let page = EditorPage { document, edited: &edited, step };
    let drawing = with_drawing(&page, None, |steps| steps.drawing())?;
    Some(UiDrawing::new(Some(target), drawing))
}

/// Puts the cursor of each row of steps among a page's settings on a step. The page draws it only in the row that the
/// page's own cursor is on.
pub(super) fn show_cursor_step(
    details: &mut UiDetailsDescription,
    document: &Document,
    step: usize,
) {
    for field in details.fields_mut() {
        let (UiFieldControl::Steps { steps }, Some(subject)) = (&mut field.control, &field.subject)
        else {
            continue;
        };
        if let Some(shown) = steps_in_field(document, subject, (field.target, step)) {
            *steps = shown;
        }
    }
}

/// The picture of the object's page where the editor is that page's body, as a groove's cells are its page; none for
/// a setting's own editor opened from another page.
fn body_artwork(object: &PageObject, address: &PageAddress) -> Option<PageArtwork> {
    let is_page_body = !matches!(address, PageAddress::OwnEditor(_));
    Page::of(object).artwork().filter(|_| is_page_body).cloned()
}

/// The step of an editor's row drawn at a character of its drawing, and the level of its gauge there; none off the
/// row's cells.
pub(crate) fn step_on_cell(
    page: &EditorPage<'_>,
    room: Option<UiGlassRoom>,
    cell: UiGridCell,
) -> Option<(usize, Option<i64>)> {
    let (line, column) = (cell.line as usize, cell.column as usize);
    let found = with_drawing(page, room, |drawing| {
        Some((drawing.step_on_cell(line, column)?, drawing.level_on_line(line)))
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
    read: impl FnOnce(&dyn StepDrawing) -> T,
) -> Option<T> {
    let editor = page.edited.editor()?;
    let held = &page.held()?;
    let step = page.cursor();
    Some(match editor.place {
        EditorPlace::Field => read(&StepBoxesDrawing { held, step, most: editor.counts.most }),
        EditorPlace::Page { .. } => {
            let (lock, width) = (page.lock(), drawing_room(room).width);
            read(&StepRowDrawing { editor, held, step, lock, width })
        }
    })
}
