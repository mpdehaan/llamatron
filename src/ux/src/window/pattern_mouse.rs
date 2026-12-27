// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing by the mouse, on its Roll, Grid and Kit tabs: the window finds the cell under the pointer and
//! the session says what a press there does (its grids in session/pattern_page/grids.rs); a press on the Degree gauge
//! and a drag up and down from it put the step's note at the degree under the pointer; on the roll a note pressed
//! and dragged by its body moves to the step and pitch under the pointer, and by its right edge (its last cell's last
//! column or the divider after it) ends on the step under the pointer, a step at a time, and a press on an empty cell and
//! a drag draws a note as long as the drag, a whole drag one undo step. The wheel and the roll's scroll bar move the rows
//! on screen, and a click or a drag on the whole pattern drawn small over the roll the steps, the cursor staying.

use llamatron_document::history::GestureStart;
use llamatron_drawing::pattern::steps::StepsLine;
use llamatron_drawing::roll_grid::{RollGrip, RollSpot};
use llamatron_model::commands::operation::Target;
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::DRAG_NOTE;
use llamatron_model::objects::pattern::roll_notes::RollNote;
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
use crate::window::input::{
    UiClickCount, UiDragStep, UiGridCell, UiPointerButton, UiPointerPress, UiRowsScroll,
};
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// What a drag of a pressed note of the piano roll does to it.
#[derive(Clone, Debug, PartialEq)]
enum UiNoteDragKind {
    /// Moves it, pressed on its body.
    Move,
    /// Ends it on another step, pressed on its right edge.
    Stretch,
    /// Draws it as long as the drag, pressed on an empty cell of the row of its pitch.
    Draw { pitch: i64 },
}

/// What a drag of the roll starts from: the pattern as it stood, and where the set's undo steps stood.
#[derive(Clone, Debug, PartialEq)]
struct UiDragStart {
    before: Pattern,
    gesture: GestureStart,
}

/// A note of the piano roll pressed with the main button: its pattern's name, what a drag of it starts from, the step
/// it starts on, what a drag does to it, and how many steps after its start the pressed cell is.
#[derive(Clone, Debug, PartialEq)]
pub struct UiRollPress {
    name: String,
    from: UiDragStart,
    start: usize,
    kind: UiNoteDragKind,
    offset: usize,
}

impl UiRollPress {
    /// The drag that puts the note's pressed cell on the cell under the pointer; a note drawn is as long as a click
    /// puts it until the pointer is past its first step.
    fn drag_to(&self, spot: RollSpot) -> RollDrag {
        let start = self.start;
        match self.kind {
            UiNoteDragKind::Move => RollDrag::Move {
                start,
                to: spot.step.saturating_sub(self.offset),
                pitch: spot.pitch,
            },
            UiNoteDragKind::Stretch => RollDrag::Stretch { start, last: spot.step },
            UiNoteDragKind::Draw { pitch } => {
                let last = (spot.step > start).then_some(spot.step);
                RollDrag::Draw { start, pitch, last }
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
    /// A click on a cell of the pattern's drawing on its Roll, Grid or Kit tab: the window finds the cell under the
    /// pointer, the session puts the cursor there and says what the click does, and the window does it; a single
    /// press on a note of the roll then begins a drag of it. False for a click anywhere else.
    pub(crate) fn click_on_pattern(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = self.shown_pattern().filter(|shown| is_pattern_drawing(shown.tab)) else {
            return false;
        };
        let Some(cell) = press.cell else { return false };
        if shown.tab == tabs::ROLL && self.press_on_overview(&shown, press, cell) {
            return true;
        }
        let Some((at, level)) = self.cursor_under(&shown, press.target, cell) else {
            return false;
        };
        let spot = (shown.tab == tabs::ROLL).then(|| self.roll_spot(&shown, cell)).flatten();
        let is_secondary = pointer_press(press) == PointerPress::SecondaryClick;
        let stretched =
            spot.filter(|_| !is_secondary).and_then(|spot| self.note_edge(&shown, spot));
        let page = shown.page(&self.session.document);
        let gesture = self.session.document.gesture_start();
        let pressed = page.press(at, pointer_press(press), level);
        let place = PatternPage { view: &pressed.view, ..page }.focus();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern = pressed.view.clone();
        visit.cursor = Some(place);
        visit.typed = None;
        let shown = UiShownPattern { view: pressed.view, ..shown };
        // The edge of a chord's other note, whose row the chord's own note is not on, takes hold of the chord.
        let is_empty = self.pressed_note(&shown).is_none();
        let is_put = is_empty && stretched.is_none();
        let before_put = is_put.then(|| self.drag_start(&shown.name)).flatten();
        if let Some(act) = pressed.act.filter(|_| !is_empty || is_put) {
            self.perform_cell_act(&shown, act);
        }
        let is_click = pointer_press(press) == PointerPress::Click;
        if is_click && level.is_some() {
            self.begin_press(UiPressOrigin::GaugeStep(gesture));
        }
        if let (true, Some(spot)) = (is_click, spot) {
            match stretched {
                Some(start) => self.begin_stretch(&shown.name, start),
                None => self.begin_roll_press(&shown.name, spot, before_put),
            }
        }
        true
    }

    /// A press on the whole pattern drawn small over the roll: beside the frame around the steps on screen, those shown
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
        let drawing = shown.drawing(document, self.pattern_scroll()).roll_laid_out(room);
        let Some(step) = drawing.overview_step(room, cell.line as usize, cell.x()) else {
            return false;
        };
        if pointer_press(press) == PointerPress::SecondaryClick || !self.is_drawing(press.target) {
            return false;
        }
        let steps = drawing.roll_steps(room);
        let is_in_frame = steps.contains(&step);
        let offset = if is_in_frame { step - steps.start } else { steps.len() / 2 };
        let place = shown.page(document).focus();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.cursor = Some(place);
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
        let drawing = drawing.roll_laid_out(room);
        let Some(over) = drawing.overview_step_toward(room, cell.x()) else { return };
        let steps = drawing.roll_steps(room);
        let last = drawing.roll().pattern.step_count() as usize;
        let first = over.saturating_sub(offset).min(last.saturating_sub(steps.len()));
        self.session.navigation.trail_mut().top_mut().pattern.show_from_step(first);
    }

    /// The step the note starts on whose drawn right edge is at a spot of the roll, a chord's from any of its notes;
    /// none off a note's last cell's right edge, or where the roll offers no lengths.
    fn note_edge(&self, shown: &UiShownPattern, spot: RollSpot) -> Option<usize> {
        let roll = shown.page(&self.session.document).roll();
        let note = roll.note_on(spot.pitch, spot.step).filter(|_| roll.plays_lengths())?;
        let is_edge = spot.grip == RollGrip::RightEdge && spot.step == note.last_step();
        is_edge.then(|| note.first_step())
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

    /// The rows of the piano roll or the kit shown scrolled so that a row is the first on screen, or as far as they go,
    /// the cursor staying; nothing on any other page.
    pub(crate) fn scroll_rows(&mut self, rows: UiRowsScroll) {
        let Some(shown) = self.shown_pattern() else { return };
        let scrolled = shown.page(&self.session.document).scrolled_to(rows.first as usize);
        if let Some(view) = scrolled {
            self.session.navigation.trail_mut().top_mut().pattern = view;
        }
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

    /// The cells of the shown roll by the characters of its drawing, as the window lays it out, the roll drawn once.
    pub(super) fn roll_spots(
        &self,
        shown: &UiShownPattern,
    ) -> impl Fn(UiGridCell) -> Option<RollSpot> {
        let room = drawing_room(self.room);
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        let spots = drawing.roll_laid_out(room).roll_spots(room);
        move |cell| spots(cell.line as usize, cell.x())
    }

    /// The cell of the shown roll drawn at a character of its drawing.
    pub(super) fn roll_spot(&self, shown: &UiShownPattern, cell: UiGridCell) -> Option<RollSpot> {
        self.roll_spots(shown)(cell)
    }

    /// The step the note under a pattern's cursor starts on; none where no note is there.
    fn pressed_note(&self, shown: &UiShownPattern) -> Option<usize> {
        shown.page(&self.session.document).note_place().note_under_cursor
    }

    /// What a drag of a pattern's roll begun now starts from; none where the set holds no such pattern.
    fn drag_start(&self, name: &str) -> Option<UiDragStart> {
        let document = &self.session.document;
        let before = document.setlist().pattern(name)?.clone();
        Some(UiDragStart { before, gesture: document.gesture_start() })
    }

    /// A press on the right edge of the note that starts on a step begins: a drag of it ends the note on another step.
    fn begin_stretch(&mut self, name: &str, start: usize) {
        let Some(from) = self.drag_start(name) else { return };
        let kind = UiNoteDragKind::Stretch;
        let press = UiRollPress { name: name.to_string(), from, start, kind, offset: 0 };
        self.begin_press(UiPressOrigin::RollNote(Box::new(press)));
    }

    /// A press on the body of the note under the roll's cursor begins, a drag of it moving the note, or, where the press
    /// put the note, a drag drawing it from the pattern as it stood before; nothing where no note is there.
    fn begin_roll_press(&mut self, name: &str, spot: RollSpot, before_put: Option<UiDragStart>) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(start) = self.pressed_note(&shown) else { return };
        let Some(now) = self.drag_start(name) else { return };
        let roll = shown.page(&self.session.document).roll();
        let (kind, from) = match before_put {
            Some(before) if roll.plays_lengths() => {
                (UiNoteDragKind::Draw { pitch: spot.pitch }, before)
            }
            _ => (UiNoteDragKind::Move, now),
        };
        let offset = spot.step - start;
        let press = UiRollPress { name: name.to_string(), from, start, kind, offset };
        self.begin_press(UiPressOrigin::RollNote(Box::new(press)));
    }

    /// A step of a drag of a note of the roll: the note moved or stretched to the cell under the pointer, or past the
    /// steps drawn to the step next beyond them, from the pattern as it stood when pressed, joined to the drag's undo
    /// step; a moved note takes the cursor with it, and a stretched or drawn note's step nearest the pointer takes it, so
    /// that the roll scrolls along with the drag.
    pub(crate) fn drag_roll_note(&mut self, press: &UiRollPress, step: &UiDragStep) {
        let shown = self.shown_pattern();
        let Some(shown) = shown.filter(|shown| shown.name == press.name) else { return };
        let Some(spot) = step.cell.and_then(|cell| self.roll_drag_spot(&shown, cell)) else {
            return;
        };
        let drag = press.drag_to(spot);
        let note_drag = drag.to_note_drag(&shown.page(&self.session.document), &press.from.before);
        self.session.document.continue_gesture(press.from.gesture);
        if !self.run_on_cell(&DRAG_NOTE, Target::NoteDrag(Box::new(note_drag))) {
            return;
        }
        let (step, pitch) = match drag {
            RollDrag::Move { to, pitch, .. } => (to + press.offset, Some(pitch)),
            RollDrag::Stretch { start, .. } | RollDrag::Draw { start, .. } => {
                (spot.step.clamp(start, self.note_last_step(&shown, start)), None)
            }
        };
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern.go_to_step(step);
        if pitch.is_some() {
            visit.pattern.go_to_pitch(pitch);
        }
    }

    /// The last step of the note a pattern starts on a step, as it is now drawn on the cursor's row.
    fn note_last_step(&self, shown: &UiShownPattern, start: usize) -> usize {
        if self.session.document.setlist().pattern(&shown.name).is_none() {
            return start;
        }
        let roll = shown.page(&self.session.document).roll();
        let rows = roll.rows(shown.view.fixed_rows());
        let pitch = roll.cursor_pitch(shown.view.pitch(), &rows);
        roll.note_on(pitch, start).map_or(start, RollNote::last_step)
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
