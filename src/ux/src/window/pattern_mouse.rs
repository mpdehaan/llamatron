// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's piano roll and kit's grid by the mouse. On the Roll tab (UX plan 3.11) a click on a cell puts the roll's
//! cursor there, and on an empty cell puts a note of the entry size, as Space does (1544 A); two clicks on a note open
//! its Chord dialog, as H does; a note pressed and dragged
//! by its body moves to the step and pitch under the pointer, and by its right edge (its last cell's last column or the
//! divider after it) ends on the step under the pointer, a step at a time. A whole drag is one undo step. On the Kit tab a click
//! on a cell puts the cursor there and does what Space does there, on a voice putting a hit (1545 A).

use llamatron_model::objects::pattern::Pattern;
use llamatron_session::drawing::roll_grid::{RollGrip, RollSpot};
use llamatron_session::music::patterns::note_span;
use llamatron_session::pattern_page::roll_edits::{RollAct, RollDrag};
use llamatron_session::pattern_page::PatternPage;

use crate::description::page::UiPageDescription;
use crate::keys::constants::SPACE;
use crate::looks::bespoke::pattern::{drawing_room, shown_pattern, UiPatternTab, UiShownPattern};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::dragging::UiPressOrigin;
use crate::window::input::{UiClickCount, UiDragStep, UiGridCell, UiPointerPress};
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
    undo_steps: u64,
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

impl UiWindow {
    /// The pattern's page shown on a tab, where a press on a target is on its drawing.
    fn drawing_under(&self, target: UiTargetId, tab: UiPatternTab) -> Option<UiShownPattern> {
        let shown = shown_pattern(&self.session.document, self.trail.top())?;
        let page = self.describe_page();
        let UiPageDescription::Details(details) = page.as_ref() else { return None };
        let is_drawing = details.grid.as_ref().is_some_and(|grid| grid.target == Some(target));
        (shown.tab == tab && is_drawing).then_some(shown)
    }

    /// A click on a cell of a kit's grid: the cursor goes there, and does what Space does there. False for a click
    /// anywhere else.
    pub(crate) fn click_on_kit(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = self.drawing_under(press.target, UiPatternTab::Kit) else { return false };
        let Some(cell) = press.cell else { return false };
        let room = drawing_room(self.trail.top());
        let page = shown.page(&self.session.document);
        let laid_out = page.laid_out(room, room.height);
        let page = PatternPage { view: &laid_out, ..page };
        let Some(view) = page.kit_view_on_cell(room, cell.line as usize, cell.column as usize)
        else {
            return false;
        };
        let visit = self.trail.top_mut();
        visit.pattern = view.clone();
        visit.cursor = Some(UiCursorPlace::Drawing);
        visit.typed = None;
        self.press_on_kit(&UiShownPattern { view, ..shown }, SPACE);
        true
    }

    /// The cell of the shown roll drawn at a character of its drawing, as the window lays it out.
    fn roll_spot(&self, shown: &UiShownPattern, cell: UiGridCell) -> Option<RollSpot> {
        let room = drawing_room(self.trail.top());
        let page = shown.page(&self.session.document);
        let laid_out = page.laid_out(room, room.height);
        let page = PatternPage { view: &laid_out, ..page };
        page.roll_spot(room, cell.line as usize, cell.column as usize)
    }

    /// A click on a cell of the piano roll: the roll's cursor goes there; on an empty cell a note is put there, as Space
    /// puts it; a single press on a note begins a drag of it. False for a click anywhere else.
    pub(crate) fn click_on_roll(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = self.drawing_under(press.target, UiPatternTab::Roll) else {
            return false;
        };
        let Some(spot) = press.cell.and_then(|cell| self.roll_spot(&shown, cell)) else {
            return false;
        };
        let visit = self.trail.top_mut();
        visit.pattern.go_to_step(spot.step);
        visit.pattern.go_to_pitch(Some(spot.pitch));
        visit.cursor = Some(UiCursorPlace::Drawing);
        visit.typed = None;
        let shown = UiShownPattern { view: UiPatternTab::Roll.view(visit), ..shown };
        let has_note = shown.page(&self.session.document).roll_target().note_under_cursor.is_some();
        match (press.clicks, has_note) {
            (UiClickCount::Double, true) => self.pick_chord_on_roll(),
            (_, false) => self.act_on_roll(RollAct::Place),
            (UiClickCount::Single, true) => {}
        }
        if press.clicks == UiClickCount::Single {
            self.begin_roll_press(&shown.name, spot);
        }
        true
    }

    /// A press on the note under the roll's cursor begins, by where on its cell it was pressed; nothing where no note is
    /// there.
    fn begin_roll_press(&mut self, name: &str, spot: RollSpot) {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        let Some(start) = shown.page(&self.session.document).roll_target().note_under_cursor else {
            return;
        };
        let setlist = self.session.document.setlist();
        let Some(before) = setlist.pattern(name).cloned() else { return };
        let span = note_span(&before, start, setlist.pattern_step_size(&before));
        // Only the note's last cell's right edge stretches it; any other cell's moves it.
        let grip = if spot.step + 1 == start + span { spot.grip } else { RollGrip::Body };
        let press = UiRollPress {
            name: name.to_string(),
            before,
            start,
            grip,
            offset: spot.step - start,
            undo_steps: self.session.document.undo_step_count(),
        };
        self.begin_press(UiPressOrigin::RollNote(Box::new(press)));
    }

    /// A step of a drag of a note of the roll: the note moved or stretched to the cell under the pointer, from the
    /// pattern as it stood when pressed, joined to the drag's undo step; a moved note takes the cursor with it.
    pub(crate) fn drag_roll_note(&mut self, press: &UiRollPress, step: &UiDragStep) {
        let shown = shown_pattern(&self.session.document, self.trail.top());
        let Some(shown) = shown.filter(|shown| shown.name == press.name) else { return };
        let Some(spot) = step.cell.and_then(|cell| self.roll_spot(&shown, cell)) else { return };
        let drag = press.drag_to(spot);
        let document = &mut self.session.document;
        if document.undo_step_count() > press.undo_steps {
            document.continue_edit();
        }
        let made = document.make_roll_drag(&press.name, &press.before, drag);
        if let (Ok(()), RollDrag::Move { to, pitch, .. }) = (&made, drag) {
            let visit = self.trail.top_mut();
            visit.pattern.go_to_step(to + press.offset);
            visit.pattern.go_to_pitch(Some(pitch));
        }
        self.finish_pattern_edit(made);
    }
}

#[cfg(test)]
#[path = "pattern_mouse_tests.rs"]
mod tests;
