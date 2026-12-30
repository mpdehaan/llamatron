// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gestures a person makes of many inputs that are one undo step: whose the one going on is, how far it has moved a
//! gauge, and what the digits typed on a page store from one input to the next.

use llamatron_model::objects::pattern::hit_edits::KitPlace;
use llamatron_model::pages::own_editors::MINUS;
use llamatron_model::pages::pattern_cursor::PatternCursor;

use crate::chord_page::FlyoutRow;
use crate::navigation::focus::Focus;
use crate::navigation::open_pages::VisitId;

/// What a gesture is made of, by which its next change is told from any other edit: the steps of `[` and `]` through the
/// values of a place of a page, a field or a cell of a drawing; the digits of a number typed on such a place; a press of
/// the pointer until it is let go; or a scale type of the Chord window's fly-out that the chord plays while the cursor
/// is on it, whose end takes its change back.
#[derive(Clone, Debug, PartialEq)]
pub enum GestureOwner {
    Steps(PlaceOnPage),
    Digits(PlaceOnPage),
    Press,
    ScalePreview { place: PlaceOnPage, row: FlyoutRow },
}

impl GestureOwner {
    /// The place the cursor must stay on for the gesture to continue; none for one that ends otherwise.
    pub fn place(&self) -> Option<&PlaceOnPage> {
        match self {
            GestureOwner::Steps(place)
            | GestureOwner::Digits(place)
            | GestureOwner::ScalePreview { place, .. } => Some(place),
            GestureOwner::Press => None,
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
    pub(crate) editor_step: usize,
}

impl PlaceOnPage {
    /// The same place with another cell of the pattern's drawing.
    pub fn with_pattern_cell(self, pattern_cell: PatternCursor) -> PlaceOnPage {
        PlaceOnPage { pattern_cell, ..self }
    }
}

/// Whether an edit made now is part of the gesture going on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GesturePhase {
    /// The gesture's owner makes a change: the edit is part of it.
    Changing,
    /// The gesture waits for its owner's next change: any edit ends it.
    Paused,
}

/// The gesture going on: whose it is, whether an edit made now is part of it, the steps of `[` and `]` it has moved a
/// gauge or a hit from where that was as it began, up as a positive number, and the hit it steps as it was first named.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OpenGesture {
    pub(crate) owner: GestureOwner,
    pub(crate) phase: GesturePhase,
    pub(crate) steps: i64,
    pub(crate) first_hit: Option<KitPlace>,
}

impl OpenGesture {
    /// An owner's gesture as it begins, no change made yet.
    pub(crate) fn from_owner(owner: GestureOwner) -> OpenGesture {
        OpenGesture { owner, phase: GesturePhase::Paused, steps: 0, first_hit: None }
    }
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
