// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gestures going on on a page that make one undo step of many inputs: digits typed into a field, steps through a
//! field's values, and a drag along a gauge.

use llamatron_document::history::GestureStart;
use llamatron_model::pages::own_editors::MINUS;

use crate::navigation::focus::Focus;

/// The digits typed into a field, or on a row of a pattern's steps, so far, and where the gesture of typing them began,
/// so that the number's digits are one step.
#[derive(Clone, PartialEq)]
pub struct TypedDigits {
    place: Focus,
    text: String,
    start: GestureStart,
}

impl TypedDigits {
    /// The digits typed on a place so far, from where their gesture began.
    pub fn on(place: Focus, text: String, start: GestureStart) -> TypedDigits {
        TypedDigits { place, text, start }
    }

    /// The digits typed so far on a place; none where they were typed elsewhere.
    pub fn text_on(&self, place: &Focus) -> Option<&str> {
        (self.place == *place).then_some(self.text.as_str())
    }

    /// The digits typed so far with one more typed on a place: the same gesture where they were typed there, else a
    /// new one, begun where a gesture would begin now.
    pub fn with_digit(
        typed: Option<TypedDigits>,
        place: Focus,
        digit: char,
        now: GestureStart,
    ) -> TypedDigits {
        match typed {
            Some(mut typed) if typed.place == place => {
                typed.text.push(digit);
                typed
            }
            _ => TypedDigits { place, text: digit.to_string(), start: now },
        }
    }

    /// The digits typed so far.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether what is typed on the same place now is the number typed so far continued: a digit after it, or its sign
    /// turned; not where a digit that does not fit begins another number.
    pub fn is_continued_by(&self, text: &str) -> bool {
        text.trim_start_matches(MINUS).starts_with(self.text.trim_start_matches(MINUS))
    }

    /// Where the gesture of typing them began.
    pub fn start(&self) -> GestureStart {
        self.start
    }
}

/// The steps of `[` and `]` through a field's values, one after another: the field, and where their gesture began.
#[derive(Clone, PartialEq)]
pub struct FieldSteps {
    place: Focus,
    start: GestureStart,
}

impl FieldSteps {
    /// The steps so far with one more on a place: the same gesture where they were made there, else a new one, begun
    /// where a gesture would begin now.
    pub fn with_step(steps: Option<FieldSteps>, place: Focus, now: GestureStart) -> FieldSteps {
        match steps {
            Some(steps) if steps.place == place => steps,
            _ => FieldSteps { place, start: now },
        }
    }

    /// Where the gesture of making them began.
    pub fn start(&self) -> GestureStart {
        self.start
    }
}

/// A drag along a gauge as it began: where the pointer was along the gauge, the steps of `[` and `]` it has moved the
/// gauge so far, and where its gesture began, so that the drag is one step.
#[derive(Clone, Copy, PartialEq)]
pub struct DragStart {
    pointer: f64,
    moved: i64,
    start: GestureStart,
}

impl DragStart {
    /// A drag beginning with the pointer at a place along the gauge, where a gesture begins now.
    pub fn new(pointer: f64, start: GestureStart) -> DragStart {
        DragStart { pointer, moved: 0, start }
    }

    /// Where the pointer was along the gauge as the drag began.
    pub fn pointer(&self) -> f64 {
        self.pointer
    }

    /// The steps the drag has moved the gauge so far.
    pub fn moved(&self) -> i64 {
        self.moved
    }

    /// Where the drag's gesture began.
    pub fn start(&self) -> GestureStart {
        self.start
    }

    /// The same drag, having moved the gauge some steps in all.
    pub fn with_moved(self, moved: i64) -> DragStart {
        DragStart { moved, ..self }
    }
}
