// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a note, in its window of settings: the parts of its settings listed down its left side, and under the
//! settings of its chord, the chord's name over its notes on a keyboard.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_drawing::chord_keyboard::chord_drawing;
use llamatron_model::addresses::note_ref::NoteRef;
use llamatron_model::pages::row_sections::RowSection;

use crate::description::details::{UiDetailsDescription, UiTabDirection};
use crate::description::drawing::UiDrawing;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};

/// A note's page on one of its tabs.
pub(super) fn describe_note(
    document: &Document,
    note: &NoteRef,
    (page, tab): (&UiSourcedPage, Option<TabName>),
) -> Option<UiDetailsDescription> {
    let mut described = describe_sourced_page(page, tab, document)?;
    described.tabs.direction = UiTabDirection::Down;
    if tab == Some(RowSection::Chord.tab()) {
        let chord = note.chord(document.scope());
        let drawing = chord.as_ref().and_then(chord_drawing);
        described.grid = drawing.map(|drawing| UiDrawing::new(None, drawing));
    }
    Some(described)
}
