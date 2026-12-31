// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing by the mouse, a roll and a kit: the window finds the cell under the pointer and the
//! session says what a press there does (its grids in session/pattern_page/grids.rs); a note or a hit pressed and
//! dragged by its body moves to the step and row under the pointer; on the roll a note dragged by its right edge (its
//! last cell's last column or the divider after it) ends at the quarter of a step nearest the pointer, and a press on an
//! empty cell and a drag draws a note that ends there. A whole drag is one undo step. The wheel and
//! the map of the rows move the rows on screen, and a click or a drag on the whole pattern drawn small over the grid the
//! steps, the cursor staying.

use llamatron_drawing::roll_grid::{RollGrip, RollSpot};
use llamatron_math::Rational;
use llamatron_model::objects::pattern::notes::NoteEnd;
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::Pattern;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::GestureOwner;
use llamatron_session::navigation::grid::PointerPress;
use llamatron_session::pattern_page::roll_edits::RollDrag;
use llamatron_session::pattern_page::CellPlace;

use crate::description::page::UiPageDescription;
use crate::looks::bespoke::pattern::{drawing_room, UiShownPattern};
use crate::window::dragging::UiPressOrigin;
use crate::window::input::{
    UiClickCount, UiDragStep, UiGridCell, UiPointerButton, UiPointerPress, UiRowsScroll,
};
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// What a drag of a pressed note does to it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum UiNoteDragKind {
    /// Moves it, pressed on its body.
    Move,
    /// Ends it on another step, pressed on its right edge.
    Stretch,
    /// Draws it as long as the drag, pressed on an empty cell.
    Draw,
}

/// How far along the steps the pointer goes from where it was pressed before the press draws a note as long as the drag.
const LEAST_DRAWN: Rational = Rational::from_lowest_terms(1, 4);

/// A note pressed with the main button: its pattern's name, the pattern as it was before a drag of it, the step it starts
/// on, the row pressed, what a drag does to it, how many steps after its start the pressed cell is, and how far across
/// that cell it was pressed.
#[derive(Clone, Debug, PartialEq)]
pub struct UiNotePress {
    name: String,
    before: Pattern,
    start: usize,
    row: i64,
    kind: UiNoteDragKind,
    offset: usize,
    across: Rational,
}

impl UiNotePress {
    /// Where a note drawn by a drag to a spot ends; none where the spot is before the note or about where the pointer
    /// was pressed, which leaves the note as long as a click puts it.
    fn drawn_end(&self, spot: RollSpot) -> Option<NoteEnd> {
        let end = NoteEnd { step: spot.step, across: spot.across };
        let is_dragged = (end.steps_after(self.start) - self.across).abs() >= LEAST_DRAWN;
        (spot.step >= self.start && is_dragged).then_some(end)
    }

    /// The drag that puts the note's pressed cell on the cell under the pointer.
    fn drag_to(&self, spot: RollSpot) -> RollDrag {
        let UiNotePress { start, row: from_row, .. } = *self;
        match self.kind {
            UiNoteDragKind::Move => {
                let to = spot.step.saturating_sub(self.offset);
                RollDrag::Move { start, from_row, to, row: spot.row }
            }
            UiNoteDragKind::Stretch => {
                RollDrag::Stretch { start, end: NoteEnd { step: spot.step, across: spot.across } }
            }
            UiNoteDragKind::Draw => {
                RollDrag::Draw { start, pitch: from_row, end: self.drawn_end(spot) }
            }
        }
    }
}

/// The press of the pointer a press of the page's is: a click of the secondary button, or the main button's first or
/// second click.
pub(crate) fn pointer_press(press: &UiPointerPress) -> PointerPress {
    match (press.button, press.clicks) {
        (UiPointerButton::Secondary, _) => PointerPress::SecondaryClick,
        (UiPointerButton::Main, UiClickCount::Single) => PointerPress::Click,
        (UiPointerButton::Main, UiClickCount::Double) => PointerPress::DoubleClick,
    }
}

impl UiWindow {
    /// A click on a cell of the pattern's drawing: the window finds the cell under the pointer,
    /// the session puts the cursor there and says what the click does, and the window does it; a single press on a note
    /// then begins a drag of it. False for a click anywhere else.
    pub(crate) fn click_on_pattern(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = self.shown_pattern() else { return false };
        let Some(cell) = press.cell.filter(|_| self.is_drawing(press.target)) else { return false };
        if self.press_on_overview(&shown, press, cell) {
            return true;
        }
        let spot = self.note_spot(&shown, cell);
        let Some(at) = self.cell_under(&shown, spot, cell) else { return false };
        let is_secondary = pointer_press(press) == PointerPress::SecondaryClick;
        let stretched =
            spot.filter(|_| !is_secondary).and_then(|spot| self.note_edge(&shown, spot));
        let pressed = shown.page(&self.session.document).press(at, pointer_press(press));
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern = pressed.view.clone();
        visit.cursor = Some(Focus::GridCell);
        visit.typed = None;
        let shown = UiShownPattern { view: pressed.view, ..shown };
        // The edge of a chord's other note, whose row the chord's own note is not on, grips the chord.
        let is_empty = self.note_under_cursor(&shown).is_none();
        let is_put = is_empty && stretched.is_none();
        let before_put = is_put.then(|| self.pattern_named(&shown.name)).flatten();
        if let Some(act) = pressed.act.filter(|_| !is_empty || is_put) {
            self.change_in_gesture(GestureOwner::Press, |window| {
                window.perform_cell_act(&shown, act);
            });
        }
        let is_click = pointer_press(press) == PointerPress::Click;
        if let (true, Some(spot)) = (is_click, spot) {
            match stretched {
                Some(start) => self.begin_stretch(&shown.name, start, spot),
                None => self.begin_note_press(&shown.name, spot, before_put),
            }
        }
        true
    }

    /// A press on the whole pattern drawn small over the grid: beside the frame around the steps on screen, those shown
    /// around the step pressed; a drag then moves the steps on screen with the pointer. The pattern's cursor stays, the
    /// keys in the drawing. False anywhere else.
    fn press_on_overview(
        &mut self,
        shown: &UiShownPattern,
        press: &UiPointerPress,
        cell: UiGridCell,
    ) -> bool {
        let room = drawing_room(self.room);
        let document = &self.session.document;
        let drawing = shown.drawing(document, self.pattern_scroll()).laid_out(room);
        let Some(step) = drawing.overview_step(room, cell.line as usize, cell.x()) else {
            return false;
        };
        if pointer_press(press) == PointerPress::SecondaryClick {
            return false;
        }
        let steps = drawing.steps_on_screen(room);
        let is_in_frame = steps.contains(&step);
        let offset = if is_in_frame { step - steps.start } else { steps.len() / 2 };
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.cursor = Some(Focus::GridCell);
        if !is_in_frame {
            visit.pattern.show_from_step(step.saturating_sub(offset));
        }
        self.begin_press(UiPressOrigin::Overview { offset });
        true
    }

    /// A step of a drag begun on the whole pattern drawn small: the steps on screen moved so that the step grabbed is
    /// under the pointer, or as far as they go.
    pub(crate) fn drag_on_overview(&mut self, offset: usize, step: &UiDragStep) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(cell) = step.cell else { return };
        let room = drawing_room(self.room);
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        let drawing = drawing.laid_out(room);
        let Some(over) = drawing.overview_step_toward(room, cell.x()) else { return };
        let steps = drawing.steps_on_screen(room);
        let last = shown.page(&self.session.document).step_count();
        let first = over.saturating_sub(offset).min(last.saturating_sub(steps.len()));
        self.session.navigation.trail_mut().top_mut().pattern.show_from_step(first);
    }

    /// The step the note starts on whose drawn right edge is at a spot of the roll, a chord's from any of its notes;
    /// none off a note's last cell's right edge, or where the notes have no lengths.
    fn note_edge(&self, shown: &UiShownPattern, spot: RollSpot) -> Option<usize> {
        let page = shown.page(&self.session.document);
        if spot.grip != RollGrip::RightEdge || !page.offers_lengths() {
            return None;
        }
        let roll = page.roll();
        let note = roll.note_on(spot.row, spot.step)?;
        (spot.step == note.last_step()).then(|| note.first_step())
    }

    /// The cell of the page's drawing at a character: the one of the grid at a spot, else one of the box under the grid;
    /// none where no cell is drawn there.
    fn cell_under(
        &self,
        shown: &UiShownPattern,
        spot: Option<RollSpot>,
        cell: UiGridCell,
    ) -> Option<CellPlace> {
        let document = &self.session.document;
        let page = shown.page(document);
        if let Some(spot) = spot {
            return Some(page.grid_cell(spot.row, spot.step));
        }
        let room = drawing_room(self.room);
        let at = (cell.line as usize, cell.column as usize);
        let drawing = shown.drawing(document, self.pattern_scroll());
        let (row, step) = drawing.laid_out(room).box_cell(room, at)?;
        Some(page.box_cell(row, step))
    }

    /// Whether a target is the page's drawing.
    fn is_drawing(&self, target: UiTargetId) -> bool {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = page.as_ref() else { return false };
        details.grid.as_ref().is_some_and(|grid| grid.target == Some(target))
    }

    /// The rows of the pattern shown scrolled so that one is the first on screen, or as far as they go, the cursor
    /// staying; nothing on any other page.
    pub(crate) fn scroll_rows(&mut self, rows: UiRowsScroll) {
        let Some(shown) = self.shown_pattern() else { return };
        let scrolled = shown.page(&self.session.document).scrolled_to(rows.first as usize);
        if let Some(view) = scrolled {
            self.session.navigation.trail_mut().top_mut().pattern = view;
        }
    }

    /// The cells of the shown pattern's grid by the characters of its drawing, as the window lays it out, drawn once.
    pub(super) fn note_spots(
        &self,
        shown: &UiShownPattern,
    ) -> impl Fn(UiGridCell) -> Option<RollSpot> {
        let room = drawing_room(self.room);
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        let spots = drawing.laid_out(room).spots(room);
        move |cell| spots(cell.line as usize, cell.x())
    }

    /// The cell of the shown pattern's grid drawn at a character of its drawing.
    pub(super) fn note_spot(&self, shown: &UiShownPattern, cell: UiGridCell) -> Option<RollSpot> {
        self.note_spots(shown)(cell)
    }

    fn note_under_cursor(&self, shown: &UiShownPattern) -> Option<usize> {
        shown.page(&self.session.document).note_under_cursor()
    }

    /// A copy of the set's pattern of a name, as it is now; none where the set has no such pattern.
    fn pattern_named(&self, name: &str) -> Option<Pattern> {
        self.session.document.setlist().pattern(name).cloned()
    }

    /// A press on the right edge of the note that starts on a step begins: a drag of it ends the note on another step.
    fn begin_stretch(&mut self, name: &str, start: usize, spot: RollSpot) {
        let Some(before) = self.pattern_named(name) else { return };
        let kind = UiNoteDragKind::Stretch;
        let name = name.to_string();
        let RollSpot { row, across, .. } = spot;
        let press = UiNotePress { name, before, start, row, kind, offset: 0, across };
        self.begin_press(UiPressOrigin::Note(Box::new(press)));
    }

    /// A press on the body of the note under the cursor begins, a drag of it moving the note, or, where the press put a
    /// note that has a length, a drag drawing it from the pattern as it was before; nothing where no note is there.
    fn begin_note_press(&mut self, name: &str, spot: RollSpot, before_put: Option<Pattern>) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(start) = self.note_under_cursor(&shown) else { return };
        let Some(now) = self.pattern_named(name) else { return };
        let (kind, before) = match before_put {
            Some(before) if shown.page(&self.session.document).offers_lengths() => {
                (UiNoteDragKind::Draw, before)
            }
            _ => (UiNoteDragKind::Move, now),
        };
        let (name, offset) = (name.to_string(), spot.step - start);
        let RollSpot { row, across, .. } = spot;
        let press = UiNotePress { name, before, start, row, kind, offset, across };
        self.begin_press(UiPressOrigin::Note(Box::new(press)));
    }

    /// A step of a drag of a note: the note moved or stretched to the cell under the pointer, or past the steps drawn to
    /// the step next beyond them, from the pattern as it was when pressed, as part of the press's undo step; a moved note
    /// takes the cursor with it, and a stretched or drawn note's step nearest the pointer takes it, so that the grid
    /// scrolls along with the drag.
    pub(crate) fn drag_note(&mut self, press: &UiNotePress, step: &UiDragStep) {
        let shown = self.shown_pattern();
        let Some(shown) = shown.filter(|shown| shown.name == press.name) else { return };
        let Some(spot) = step.cell.and_then(|cell| self.note_drag_spot(&shown, cell)) else {
            return;
        };
        let drag = press.drag_to(spot);
        let page = shown.page(&self.session.document);
        let (operation, target) = page.drag(drag, &press.before);
        let is_changed = self
            .change_in_gesture(GestureOwner::Press, |window| window.run_on_cell(operation, target));
        if !is_changed {
            return;
        }
        let view = match drag {
            RollDrag::Move { to, row, .. } => {
                shown.page(&self.session.document).dragged_to(row, to + press.offset)
            }
            RollDrag::Stretch { start, .. } | RollDrag::Draw { start, .. } => {
                let mut view = shown.view.clone();
                view.go_to_step(spot.step.clamp(start, self.note_last_step(&shown, start)));
                view
            }
        };
        self.session.navigation.trail_mut().top_mut().pattern = view;
    }

    /// The last step of the note a pattern starts on a step, as it is now drawn on the cursor's row.
    fn note_last_step(&self, shown: &UiShownPattern, start: usize) -> usize {
        if self.session.document.setlist().pattern(&shown.name).is_none() {
            return start;
        }
        let roll = shown.page(&self.session.document).roll();
        let pitch = roll.cursor_pitch(shown.view.pitch(), &roll.rows());
        roll.note_on(pitch, start).map_or(start, RollNote::last_step)
    }

    /// The cell of the shown pattern's grid a drag of a note is on at a character of its drawing, as the window lays it
    /// out, past the steps drawn the step next beyond them.
    fn note_drag_spot(&self, shown: &UiShownPattern, cell: UiGridCell) -> Option<RollSpot> {
        let room = drawing_room(self.room);
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        drawing.laid_out(room).drag_spot(room, cell.line as usize, cell.x())
    }
}

#[cfg(test)]
#[path = "pattern_mouse_tests.rs"]
mod tests;
