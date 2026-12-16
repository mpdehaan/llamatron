// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own, as every front end holds it while it is open: the step its cursor is on
//! along the row it edits, what a key or a click does there, and each edit made as one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::pages::own_editors::{EditedRow, EditedSetting, StepRowEdit, SwitchRow};

use crate::input::key::Key;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::grids::{row_act, row_click_act};
use crate::pattern_page::rows::edits::{RowAct, RowKind};
use crate::set_session::SetSession;

/// Whether an editor's row is a drum's, whose keys put its notes: never, so that its keys are a switch row's.
const IS_DRUM: bool = false;

/// A setting's own editor as it stands: the set, the setting edited, and the step its cursor is on.
#[derive(Clone, Copy)]
pub struct EditorPage<'a> {
    pub document: &'a Document,
    pub edited: &'a EditedSetting,
    pub step: usize,
}

/// A row of switches with its cursor on a step, a line of cells taking the keys and clicks a pattern's switch row
/// takes.
struct SwitchCells<'a> {
    row: &'a SwitchRow,
    switches: Vec<bool>,
    step: usize,
}

impl SwitchCells<'_> {
    /// A key or a click's act on a switch row made on the cursor's step: a flip.
    fn edit_of(&self, act: Option<RowAct>) -> Option<StepRowEdit> {
        (act? == RowAct::Toggle).then_some(StepRowEdit::Flip(self.step))
    }
}

impl Grid for SwitchCells<'_> {
    type Cursor = usize;
    type Act = StepRowEdit;

    fn step_count(&self) -> usize {
        self.switches.len()
    }

    fn line_count(&self) -> usize {
        1
    }

    fn place(&self) -> GridPlace {
        GridPlace { line: 0, step: self.step.min(self.step_count().saturating_sub(1)) }
    }

    fn cursor_at(&self, place: GridPlace) -> usize {
        place.step
    }

    /// Space and ENTER flip the step's switch, as on a pattern's switch row.
    fn act(&self, key: Key, _typed: &str) -> Option<StepRowEdit> {
        self.edit_of(row_act(RowKind::Toggle, IS_DRUM, key))
    }

    /// A click on the step the cursor stands on flips it, as on a pattern's switch row.
    fn click(&self, click: CellClick) -> Option<StepRowEdit> {
        self.edit_of(row_click_act(RowKind::Toggle, IS_DRUM, click))
    }
}

/// A press of the pointer on a step of an editor's row: the step the cursor goes to, and the edit the press makes there.
pub struct EditorPress {
    pub step: usize,
    pub edit: Option<StepRowEdit>,
}

impl<'a> EditorPage<'a> {
    /// The row of switches the page edits, with the switches the setting holds; none where the set holds no such
    /// setting.
    fn cells(&self) -> Option<SwitchCells<'a>> {
        let editor = self.edited.editor()?;
        let held = editor.held(&self.edited.rows, self.document.scope())?;
        let EditedRow::Switches(row) = &editor.row;
        Some(SwitchCells { row, switches: row.switches(held.as_ref()), step: self.step })
    }

    /// The row's switches, each on or off; none where the set holds no such setting.
    pub fn switches(&self) -> Option<Vec<bool>> {
        Some(self.cells()?.switches)
    }

    /// The step the cursor is on, held to the row.
    pub fn cursor_step(&self) -> usize {
        self.cells().map_or(0, |cells| cells.place().step)
    }

    /// The step the cursor moves to; none where it stands at the row's edge that way.
    pub fn moved(&self, way: GridMove) -> Option<usize> {
        self.cells()?.moved(way)
    }

    /// What a key does on the cursor's step; none for a key the step takes nothing from.
    pub fn act(&self, key: Key) -> Option<StepRowEdit> {
        self.cells()?.act(key, "")
    }

    /// A press of the pointer on a step: the cursor put there, and what the press does there, by whether the cursor
    /// already stood on it.
    pub fn press(&self, step: usize, press: PointerPress) -> EditorPress {
        let is_on_cursor = step == self.cursor_step();
        let pressed = EditorPage { step, ..*self };
        let edit = pressed.cells().and_then(|cells| cells.press(press, is_on_cursor));
        EditorPress { step, edit }
    }

    /// Insert step and Remove step on the cursor's step, where the row's count lets them; none where it does not.
    pub fn step_edit(&self, edit: fn(usize) -> StepRowEdit) -> Option<StepRowEdit> {
        let cells = self.cells()?;
        let made = edit(cells.place().step);
        cells.row.allows(cells.step_count(), made).then_some(made)
    }
}

impl SetSession {
    /// An edit of a setting's own editor made as one step of the set's history; refused, nothing changed, where the
    /// setting's rows refuse it.
    pub fn edit_own(&mut self, edited: &EditedSetting, edit: StepRowEdit) -> Result<(), Refused> {
        let Some(editor) = edited.editor() else { return Ok(()) };
        self.document.change_set_in(|scope| editor.edit(&edited.rows, scope, edit))?;
        self.document.record_edit();
        Ok(())
    }
}
