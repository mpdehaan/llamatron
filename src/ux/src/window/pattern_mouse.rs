// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing by the mouse, on its Roll, Grid and Kit tabs: the window finds the cell under the pointer and
//! the session says what a press there does (its grids in session/pattern_page/grids.rs); a press on the Degree gauge
//! and a drag up and down from it put the step's note at the degree under the pointer; on the roll a note pressed
//! and dragged by its body moves to the step and pitch under the pointer, and by its right edge (its last cell's last
//! column or the divider after it) ends on the step under the pointer, a step at a time, a whole drag one undo step.

use llamatron_document::GestureStart;
use llamatron_drawing::pattern::steps::StepsLine;
use llamatron_drawing::roll_grid::{RollGrip, RollSpot};
use llamatron_model::commands::operation::Target;
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::DRAG_NOTE;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::pattern_cursor::PatternCursor;
use llamatron_session::navigation::grid::PointerPress;
use llamatron_session::pattern_page::roll_edits::RollDrag;
use llamatron_session::pattern_page::{PatternPage, PatternShown};

use crate::description::details::UiPageSection;
use crate::description::page::UiPageDescription;
use crate::looks::bespoke::pattern::{drawing_room, UiShownPattern};
use crate::window::dragging::UiPressOrigin;
use crate::window::input::{UiClickCount, UiDragStep, UiGridCell, UiPointerButton, UiPointerPress};
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// A note of the piano roll pressed with the main button: its pattern as it stood then, the step it starts on, where on
/// it the press was, how many steps after its start the pressed cell is, and the set's count of undo steps then.
#[derive(Clone, Debug, PartialEq)]
pub struct UiRollPress {
    name: String,
    before: Pattern,
    start: usize,
    grip: RollGrip,
    offset: usize,
    gesture: GestureStart,
}

impl UiRollPress {
    /// The drag that puts the note's pressed cell on the cell under the pointer.
    fn drag_to(&self, spot: RollSpot) -> RollDrag {
        match self.grip {
            RollGrip::Body => RollDrag::Move {
                start: self.start,
                to: spot.step.saturating_sub(self.offset),
                pitch: spot.pitch,
            },
            RollGrip::RightEdge => RollDrag::Stretch { start: self.start, last: spot.step },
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
    /// A click on a cell of the pattern's drawing on its Roll, Grid or Kit tab: the window finds the cell under the
    /// pointer, the session puts the cursor there and says what the click does, and the window does it; a single
    /// press on a note of the roll then begins a drag of it. False for a click anywhere else.
    pub(crate) fn click_on_pattern(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = self.shown_pattern().filter(|shown| is_pattern_drawing(shown.tab)) else {
            return false;
        };
        let Some(cell) = press.cell else { return false };
        let Some((at, level)) = self.cursor_under(&shown, press.target, cell) else {
            return false;
        };
        let page = shown.page(&self.session.document);
        let gesture = self.session.document.gesture_start();
        let pressed = page.press(at, pointer_press(press), level);
        let place = PatternPage { view: &pressed.view, ..page }.focus();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern = pressed.view.clone();
        visit.cursor = Some(place);
        visit.typed = None;
        let shown = UiShownPattern { view: pressed.view, ..shown };
        if let Some(act) = pressed.act {
            self.perform_cell_act(&shown, act);
        }
        let is_click = pointer_press(press) == PointerPress::Click;
        if is_click && level.is_some() {
            self.begin_press(UiPressOrigin::GaugeStep(gesture));
        }
        let spot = (shown.tab == tabs::ROLL).then(|| self.roll_spot(&shown, cell)).flatten();
        if let (true, Some(spot)) = (is_click, spot) {
            self.begin_roll_press(&shown.name, spot);
        }
        true
    }

    /// A step of a drag begun on the Degree gauge: the cursor's step's note put at the degree the pointer stands at,
    /// past the gauge's top or bottom holding there, joined to the press's one undo step.
    pub(crate) fn drag_on_degree_gauge(&mut self, gesture: GestureStart, step: &UiDragStep) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(cell) = step.cell else { return };
        let width = drawing_room(self.room).width;
        let level = {
            let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
            drawing.degree_toward(width, cell.line as usize)
        };
        let page = shown.page(&self.session.document);
        let Some(act) = level.and_then(|level| page.drag_to(level)) else { return };
        self.session.document.continue_gesture(gesture);
        self.perform_cell_act(&shown, act);
    }

    /// The place of the cursor on the cell of the grid the page shows drawn at a character of a target, with the level
    /// of the gauge drawn there where one is; none where no cell is drawn there.
    fn cursor_under(
        &mut self,
        shown: &UiShownPattern,
        target: UiTargetId,
        cell: UiGridCell,
    ) -> Option<(PatternCursor, Option<i64>)> {
        let without_level = |cursor| (cursor, None);
        match shown.page(&self.session.document).shown() {
            PatternShown::Steps => self.steps_cursor_at(shown, target, cell),
            PatternShown::PianoRoll => self.roll_cursor_at(shown, target, cell).map(without_level),
            PatternShown::KitGrid => self.kit_cursor_at(shown, target, cell).map(without_level),
        }
    }

    /// Whether a target is the page's drawing: the roll's, the kit's, or the steps' above their sections.
    fn is_drawing(&self, target: UiTargetId) -> bool {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = page.as_ref() else { return false };
        details.grid.as_ref().is_some_and(|grid| grid.target == Some(target))
    }

    /// The place of the steps' cursor on the cell drawn at a character of the steps, above their sections or in an
    /// open one, with the degree of the Degree gauge drawn there where it is.
    fn steps_cursor_at(
        &self,
        shown: &UiShownPattern,
        target: UiTargetId,
        cell: UiGridCell,
    ) -> Option<(PatternCursor, Option<i64>)> {
        let (line, column) = (cell.line as usize, cell.column as usize);
        let at = if self.is_drawing(target) {
            StepsLine::Above(line)
        } else {
            let page = self.describe_page();
            let UiPageDescription::Details(details) = page.as_ref() else { return None };
            let is_clicked = |each: &&UiPageSection| each.grid.target == Some(target);
            StepsLine::Section(details.sections.iter().find(is_clicked)?.section?, line)
        };
        let width = drawing_room(self.room).width;
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        let (row, step) = drawing.view_on_cell(width, at, column)?;
        let level = match at {
            StepsLine::Above(line) => drawing.degree_on_line(width, line),
            StepsLine::Section(..) => None,
        };
        Some((PatternCursor { row, step, ..shown.view.cursor() }, level))
    }

    /// The place of the roll's cursor on the cell drawn at a character of the roll.
    fn roll_cursor_at(
        &self,
        shown: &UiShownPattern,
        target: UiTargetId,
        cell: UiGridCell,
    ) -> Option<PatternCursor> {
        let spot = self.roll_spot(shown, cell).filter(|_| self.is_drawing(target))?;
        Some(PatternCursor { step: spot.step, pitch: Some(spot.pitch), ..shown.view.cursor() })
    }

    /// The place of a kit's cursor on the cell drawn at a character of its grid, the grid's scroll stored as laid out.
    fn kit_cursor_at(
        &mut self,
        shown: &UiShownPattern,
        target: UiTargetId,
        cell: UiGridCell,
    ) -> Option<PatternCursor> {
        if !self.is_drawing(target) {
            return None;
        }
        let room = drawing_room(self.room);
        let document = &self.session.document;
        let pattern = shown.page(document).pattern()?;
        let laid = shown.drawing(document, self.pattern_scroll()).kit_laid_out(room, pattern);
        let at = (cell.line as usize, cell.column as usize);
        let (kit, step) = laid.kit_view_on_cell(pattern, room, at)?;
        self.store_pattern_scroll(laid.scroll);
        Some(PatternCursor { step, kit, ..shown.view.cursor() })
    }

    /// The cell of the shown roll drawn at a character of its drawing, as the window lays it out.
    fn roll_spot(&self, shown: &UiShownPattern, cell: UiGridCell) -> Option<RollSpot> {
        let room = drawing_room(self.room);
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        drawing.roll_laid_out(room).roll_spot(room, cell.line as usize, cell.x())
    }

    /// A press on the note under the roll's cursor begins, by where on its cell it was pressed; nothing where no note is
    /// there.
    fn begin_roll_press(&mut self, name: &str, spot: RollSpot) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(start) = shown.page(&self.session.document).note_place().note_under_cursor else {
            return;
        };
        let setlist = self.session.document.setlist();
        let Some(before) = setlist.pattern(name).cloned() else { return };
        let roll = Roll::of(self.session.document.scope(), name);
        // Only the note's last cell's right edge stretches it, where the roll offers its length; any other cell's moves
        // it.
        let stretches = roll.plays_lengths() && spot.step + 1 == start + roll.note_span(start);
        let grip = if stretches { spot.grip } else { RollGrip::Body };
        let press = UiRollPress {
            name: name.to_string(),
            before,
            start,
            grip,
            offset: spot.step - start,
            gesture: self.session.document.gesture_start(),
        };
        self.begin_press(UiPressOrigin::RollNote(Box::new(press)));
    }

    /// A step of a drag of a note of the roll: the note moved or stretched to the cell under the pointer, or past the
    /// steps drawn to the step next beyond them, from the pattern as it stood when pressed, joined to the drag's undo
    /// step; a moved note takes the cursor with it, and a stretched note's last step takes it, so that the roll scrolls
    /// along with the drag.
    pub(crate) fn drag_roll_note(&mut self, press: &UiRollPress, step: &UiDragStep) {
        let shown = self.shown_pattern();
        let Some(shown) = shown.filter(|shown| shown.name == press.name) else { return };
        let Some(spot) = step.cell.and_then(|cell| self.roll_drag_spot(&shown, cell)) else {
            return;
        };
        let drag = press.drag_to(spot);
        let note_drag = drag.to_note_drag(&shown.page(&self.session.document), &press.before);
        self.session.document.continue_gesture(press.gesture);
        if !self.run_on_cell(&DRAG_NOTE, Target::NoteDrag(Box::new(note_drag))) {
            return;
        }
        let (step, pitch) = match drag {
            RollDrag::Move { to, pitch, .. } => (to + press.offset, Some(pitch)),
            RollDrag::Stretch { start, .. } => (self.note_last_step(&press.name, start), None),
        };
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern.go_to_step(step);
        if pitch.is_some() {
            visit.pattern.go_to_pitch(pitch);
        }
    }

    /// The last step of the note a pattern starts on a step, as it now stands.
    fn note_last_step(&self, name: &str, start: usize) -> usize {
        if self.session.document.setlist().pattern(name).is_none() {
            return start;
        }
        let roll = Roll::of(self.session.document.scope(), name);
        start + roll.note_span(start).saturating_sub(1)
    }

    /// The cell of the shown roll a drag of a note stands on at a character of its drawing, as the window lays it out,
    /// past the steps drawn the step next beyond them.
    fn roll_drag_spot(&self, shown: &UiShownPattern, cell: UiGridCell) -> Option<RollSpot> {
        let room = drawing_room(self.room);
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        drawing.roll_laid_out(room).roll_drag_spot(room, cell.line as usize, cell.x())
    }
}

#[cfg(test)]
#[path = "pattern_mouse_tests.rs"]
mod tests;
