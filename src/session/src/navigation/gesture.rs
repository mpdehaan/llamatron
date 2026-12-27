// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gestures a person makes of many inputs that are one undo step: whose the one going on is, and what the digits
//! typed on a page and a drag along a gauge store of theirs from one input to the next.

use llamatron_model::pages::own_editors::{StepPlace, MINUS};
use llamatron_model::pages::pattern_cursor::PatternCursor;

use crate::navigation::focus::Focus;
use crate::navigation::trail::VisitId;

/// What a gesture is made of, by which its next change is told from any other edit: the steps of `[` and `]` through the
/// values of a place of a page, a field or a cell of a drawing; the digits of a number typed on such a place; a press of
/// the pointer until it is let go; or the changes of the Chord dialog until it closes.
#[derive(Clone, Debug, PartialEq)]
pub enum GestureOwner {
    Steps(PlaceOnPage),
    Digits(PlaceOnPage),
    Press,
    ChordDialog,
}

impl GestureOwner {
    /// The place the cursor must stay on for the gesture to continue; none for one that ends otherwise.
    pub fn place(&self) -> Option<&PlaceOnPage> {
        match self {
            GestureOwner::Steps(place) | GestureOwner::Digits(place) => Some(place),
            GestureOwner::Press | GestureOwner::ChordDialog => None,
        }
    }
}

/// A place of one opening of a page, and the cells that the cursors of the page's drawings are on: a pattern's, and that
/// of a setting's own editor.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceOnPage {
    pub(crate) visit: VisitId,
    pub(crate) focus: Focus,
    pub(crate) pattern_cell: PatternCursor,
    pub(crate) editor_cell: StepPlace,
}

/// Whether an edit made now is part of the gesture going on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GesturePhase {
    /// The gesture's owner makes a change: the edit is part of it.
    Changing,
    /// The gesture waits for its owner's next change: any edit ends it.
    Paused,
}

/// The gesture going on: whose it is, and whether an edit made now is part of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OpenGesture {
    pub(crate) owner: GestureOwner,
    pub(crate) phase: GesturePhase,
}

/// The digits typed into a field, or on a row of a pattern's steps, so far.
#[derive(Clone, PartialEq)]
pub struct TypedDigits {
    place: Focus,
    text: String,
}

impl TypedDigits {
    /// The digits typed on a place so far.
    pub fn on(place: Focus, text: String) -> TypedDigits {
        TypedDigits { place, text }
    }

    /// The digits typed so far on a place; none where they were typed elsewhere.
    pub fn text_on(&self, place: &Focus) -> Option<&str> {
        (self.place == *place).then_some(self.text.as_str())
    }

    /// Whether these are the number typed before continued on its place: a digit after it, or its sign turned; not where
    /// a digit that does not fit begins another number.
    pub(crate) fn is_continuing(&self, before: &TypedDigits) -> bool {
        let digits = before.text.trim_start_matches(MINUS);
        self.place == before.place
            && !before.text.is_empty()
            && self.text != before.text
            && self.text.trim_start_matches(MINUS).starts_with(digits)
    }

    /// The place they are typed on.
    pub(crate) fn place(&self) -> &Focus {
        &self.place
    }
}

/// A drag along a gauge as it began: where the pointer was along the gauge, and the steps of `[` and `]` it has moved
/// the gauge so far.
#[derive(Clone, Copy, PartialEq)]
pub struct DragStart {
    pointer: f64,
    moved: i64,
}

impl DragStart {
    /// A drag beginning with the pointer at a place along the gauge.
    pub fn new(pointer: f64) -> DragStart {
        DragStart { pointer, moved: 0 }
    }

    /// Where the pointer was along the gauge as the drag began.
    pub fn pointer(&self) -> f64 {
        self.pointer
    }

    /// The steps the drag has moved the gauge so far.
    pub fn moved(&self) -> i64 {
        self.moved
    }

    /// The same drag, having moved the gauge some steps in all.
    pub fn with_moved(self, moved: i64) -> DragStart {
        DragStart { moved, ..self }
    }
}
