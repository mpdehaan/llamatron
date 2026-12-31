// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Clicks and drags in a pattern's drawing, each cell found by its row's name and its step.

use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;

use super::finding::expect_shown;
use super::roll::UiPatternGridShown;
use super::UiDescriptionReader;
use crate::window::input::{
    UiClickCount, UiDragPhase, UiDragStep, UiGridCell, UiModifiers, UiPointerButton,
    UiPointerPress, UiRowsScroll, UiUserInput,
};
use crate::window::targets::UiTargetId;

/// The most strokes of an arrow that a move to a cell takes, more than the MIDI notes.
const MOST_STROKES: usize = 150;

/// A cell of a pattern's drawing: its row's name, and its step, counted from 1.
pub type UiNamedCell<'a> = (&'a str, usize);

impl UiDescriptionReader {
    /// The page of a pattern opened by its name in the sidebar.
    #[track_caller]
    pub fn open_pattern(&mut self, name: &str) {
        self.show_mode(PageName::PATTERNS);
        self.click(name, UiClickCount::Double);
    }

    #[track_caller]
    pub fn pattern_grid(&self) -> UiPatternGridShown<'_> {
        let shown = self.drawing().and_then(UiPatternGridShown::new);
        expect_shown(shown, "grid of a pattern", "", || self.tab_titles())
    }

    /// The words of the button under the notes whose box is open.
    pub fn open_box(&self) -> Option<&str> {
        let open = self.details()?.box_buttons.iter().find(|button| button.is_open);
        open.map(|button| button.label.as_str())
    }

    /// Whether the button of a box under the notes says that steps have settings of their own in it.
    #[track_caller]
    pub fn has_settings_in_box(&self, label: &str) -> bool {
        let buttons = self.details().into_iter().flat_map(|page| &page.box_buttons);
        let button = buttons.clone().find(|button| button.label == label);
        let labels = || buttons.clone().map(|button| button.label.clone()).collect::<Vec<_>>();
        expect_shown(button, "button under the notes", label, labels).has_settings
    }

    #[track_caller]
    pub fn step_cell(&self, (row, step): UiNamedCell<'_>) -> UiGridCell {
        let grid = self.pattern_grid();
        expect_shown(grid.cell(row, step), "cell of the drawing", row, || grid.cell_names())
    }

    /// Press Down until the cursor is in the page's drawing.
    #[track_caller]
    pub fn move_into_drawing(&mut self) {
        for _ in 0..MOST_STROKES {
            if self.is_cursor_in_drawing() {
                return;
            }
            self.press(Key::Down);
        }
        assert!(self.is_cursor_in_drawing(), "Down goes into the drawing");
    }

    /// Press Up until the cursor leaves the page's drawing by its top.
    #[track_caller]
    pub fn move_over_drawing(&mut self) {
        for _ in 0..MOST_STROKES {
            if !self.is_cursor_in_drawing() {
                return;
            }
            self.press(Key::Up);
        }
        assert!(!self.is_cursor_in_drawing(), "Up leaves the drawing");
    }

    #[track_caller]
    pub fn move_to_cell(&mut self, (row, step): UiNamedCell<'_>) {
        self.move_to_step(step);
        self.move_to_grid_row(row);
    }

    /// Move the cursor by the arrows along its row to a step, counted from 1.
    #[track_caller]
    pub fn move_to_step(&mut self, step: usize) {
        for _ in 0..MOST_STROKES {
            match self.pattern_grid().cursor() {
                Some((_, at)) if at < step => self.press(Key::Right),
                Some((_, at)) if at > step => self.press(Key::Left),
                _ => break,
            };
        }
        let at = self.pattern_grid().cursor().filter(|(_, at)| *at == step);
        expect_shown(at, "step the arrows reach", &step.to_string(), || {
            self.pattern_grid().steps().iter().map(|(step, _)| step.to_string()).collect()
        });
    }

    /// Move the cursor by the arrows to a row of the drawing or of the box under it, on the step it is on, from the drawing
    /// or from a button under it.
    #[track_caller]
    pub fn move_to_grid_row(&mut self, row: &str) {
        if !self.is_cursor_in_drawing() {
            self.press(Key::Up);
        }
        let is_above = {
            let grid = self.pattern_grid();
            let names = grid.cell_names();
            let place = |row: &str| names.iter().position(|name| name == row);
            let on = grid.cursor().and_then(|(on, _)| place(&on));
            place(row).is_some_and(|at| on.is_some_and(|on| at < on))
        };
        let keys = if is_above { [Key::Up, Key::Down] } else { [Key::Down, Key::Up] };
        let has_moved = keys.into_iter().any(|key| self.move_along_rows(row, key));
        expect_shown(has_moved.then_some(()), "row the arrows reach", row, || {
            self.pattern_grid().cell_names()
        });
    }

    /// Press an arrow until the cursor is on a row or leaves the drawing; whether it got there.
    fn move_along_rows(&mut self, row: &str, key: Key) -> bool {
        if !self.is_cursor_in_drawing() {
            self.press(key);
        }
        for _ in 0..MOST_STROKES {
            match self.pattern_grid().cursor() {
                Some((on, _)) if on == row => return true,
                Some(_) if self.is_cursor_in_drawing() => self.press(key),
                _ => return false,
            };
        }
        false
    }

    /// The right edge of the note whose last step a cell is.
    #[track_caller]
    pub fn right_edge(&self, (row, step): UiNamedCell<'_>) -> UiGridCell {
        let grid = self.pattern_grid();
        expect_shown(grid.right_edge(row, step), "cell of the drawing", row, || grid.cell_names())
    }

    #[track_caller]
    pub fn click_step(&mut self, row: &str, step: usize, clicks: UiClickCount) {
        self.click_drawing(self.step_cell((row, step)), (UiPointerButton::Main, clicks));
    }

    #[track_caller]
    pub fn click_step_with_secondary(&mut self, row: &str, step: usize) {
        let press = (UiPointerButton::Secondary, UiClickCount::Single);
        self.click_drawing(self.step_cell((row, step)), press);
    }

    /// A drag from the middle of a cell through the middles of others, let go on the last.
    #[track_caller]
    pub fn drag_steps(&mut self, from: UiNamedCell<'_>, through: &[UiNamedCell<'_>]) {
        self.drag_through(self.step_cell(from), through);
    }

    /// A drag from the right edge of the note whose last step a cell is, through the middles of other cells.
    #[track_caller]
    pub fn drag_right_edge(&mut self, of: UiNamedCell<'_>, through: &[UiNamedCell<'_>]) {
        self.drag_through(self.right_edge(of), through);
    }

    #[track_caller]
    pub fn drag_through(&mut self, from: UiGridCell, through: &[UiNamedCell<'_>]) {
        let through: Vec<UiGridCell> = through.iter().map(|cell| self.step_cell(*cell)).collect();
        self.drag_in_drawing(from, &through);
    }

    /// Turn the wheel or drag the map beside the rows, so that a row, counted from 0, is the first on screen.
    pub fn scroll_rows(&mut self, first: u32) {
        self.send(UiUserInput::Rows(UiRowsScroll { first }));
    }

    /// A press on a character of the page's drawing let go where it was pressed.
    #[track_caller]
    pub fn click_drawing(&mut self, cell: UiGridCell, press: (UiPointerButton, UiClickCount)) {
        let target = self.press_drawing(cell, press);
        self.send(drawing_drag(target, UiDragPhase::End, cell));
    }

    /// Press on a character of the page's drawing and drag through more of them, let go on the last.
    #[track_caller]
    pub fn drag_in_drawing(&mut self, from: UiGridCell, through: &[UiGridCell]) {
        self.carry_in_drawing(from, through);
        self.let_go();
    }

    /// Press on a character of the page's drawing and drag through more of them, not yet letting go.
    #[track_caller]
    pub fn carry_in_drawing(&mut self, from: UiGridCell, through: &[UiGridCell]) {
        let press = (UiPointerButton::Main, UiClickCount::Single);
        let target = self.press_drawing(from, press);
        self.send(drawing_drag(target, UiDragPhase::Start, from));
        for cell in through {
            self.send(drawing_drag(target, UiDragPhase::Move, *cell));
        }
        let last = *through.last().unwrap_or(&from);
        self.letting_go = Some(drawing_drag(target, UiDragPhase::End, last));
    }

    #[track_caller]
    fn press_drawing(
        &mut self,
        cell: UiGridCell,
        (button, clicks): (UiPointerButton, UiClickCount),
    ) -> UiTargetId {
        let target = self.placed_drawing().and_then(|drawing| drawing.target);
        let target = expect_shown(target, "drawing that takes a press", "", || self.tab_titles());
        let press = UiPointerPress { target, button, clicks, cell: Some(cell) };
        self.send(UiUserInput::Pointer(press));
        target
    }
}

/// A step of a drag begun on a drawing, the pointer over a character of it.
fn drawing_drag(target: UiTargetId, phase: UiDragPhase, cell: UiGridCell) -> UiUserInput {
    let modifiers = UiModifiers::default();
    let (fraction, over, cell) = (0.0, Some(target), Some(cell));
    UiUserInput::Drag(UiDragStep { target, phase, fraction, over, modifiers, cell })
}
