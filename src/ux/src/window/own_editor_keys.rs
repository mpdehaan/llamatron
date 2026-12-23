// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's own editor by keys and by the mouse: the arrows, Home and End move its cursor along the row and up and
//! down its lines, stopping at either end, from where the keys go on as from a page's edge; the keys of the row's kind edit the cursor's step, a
//! number's digits joining one undo step; a click on a gauge's level sets the step there, and a drag up and down sets
//! it where the pointer stands, one undo step; a click on the step the cursor is on flips a switch, a right click does
//! what `Bksp` does; ENTER or a double click on a progression's chord's quality, tensions or scale opens the Chord
//! dialog on the chord; Insert step and Remove step put in and take out the cursor's step. The session says what each
//! does (session/own_editor.rs); each change is one undo step, and a refusal is lit in the status.

use llamatron_document::history::GestureStart;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::pages::own_editors::{EditedSetting, StepPlace, StepRowEdit};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::TypedDigits;
use llamatron_session::navigation::grid::PointerPress;
use llamatron_session::own_editor::{EditorAct, EditorPage};
use llamatron_session::pattern_page::questions::PageQuestion;

use crate::looks::own_editor::{level_toward, place_on_cell};
use crate::window::dragging::UiPressOrigin;
use crate::window::input::{UiDragStep, UiPointerPress};
use crate::window::pattern_keys::move_of;
use crate::window::pattern_mouse::pointer_press;
use crate::window::UiWindow;

impl UiWindow {
    /// The setting whose own editor the page's cursor is in: on a page that is the editor alone, always; on a page of
    /// settings over a row, such as a draw's, where the cursor is on a step of the row.
    pub(crate) fn own_editor(&self) -> Option<EditedSetting> {
        let edited = self.page_address().edited_setting()?;
        (self.page_cursor_place() == Some(Focus::GridCell)).then_some(edited)
    }

    /// Whether the cursor is in a setting's own editor whose setting is locked, such as a factory groove's cells, so
    /// that none of its edits is offered.
    pub(crate) fn is_own_editor_locked(&self) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let row = edited.rows.row(self.session.document.scope(), edited.setting);
        row.is_some_and(|row| row.locked.is_some())
    }

    /// Whether the step under the cursor of a setting's own editor takes a key.
    pub(crate) fn is_taken_by_step(&self, key: Key) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let place = self.session.navigation.trail().top().editor_place;
        let page = EditorPage { document: &self.session.document, edited: &edited, place };
        page.act(key, "").is_some()
    }

    /// What a key does on a setting's own editor; false where the cursor is in none, or where the key does nothing
    /// there and continues to the page, as from a page's edge.
    pub(crate) fn press_on_own_editor(&mut self, key: Key) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            place: visit.editor_place,
        };
        if let Some(way) = move_of(key) {
            let Some(moved) = page.moved(way) else { return false };
            let visit = self.session.navigation.trail_mut().top_mut();
            visit.editor_place = moved;
            visit.typed = None;
            return true;
        }
        let typed = visit.typed.as_ref().and_then(|typed| typed.text_on(&Focus::GridCell));
        let Some(act) = page.act(key, typed.unwrap_or_default()) else { return false };
        self.make_own_act(&edited, act);
        true
    }

    /// A press of the pointer on a step of a setting's own editor: the cursor put there, and what the session says the
    /// press does there done, a click on a gauge beginning what a drag along it continues; false for a press anywhere
    /// else.
    pub(crate) fn click_on_own_editor(&mut self, press: &UiPointerPress) -> bool {
        let Some(edited) = self.page_address().edited_setting() else { return false };
        if self.page_place(press.target) != Some(Focus::GridCell) {
            return false;
        }
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            place: visit.editor_place,
        };
        let found = press.cell.and_then(|cell| place_on_cell(&page, self.room, cell));
        let Some((place, level)) = found else { return false };
        let pressed = page.press(place, level, pointer_press(press));
        let gesture = self.session.document.gesture_start();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.editor_place = pressed.place;
        visit.cursor = Some(Focus::GridCell);
        visit.typed = None;
        if let Some(act) = pressed.act {
            self.make_own_act(&edited, act);
        }
        if pointer_press(press) == PointerPress::Click && level.is_some() {
            self.begin_press(UiPressOrigin::GaugeStep(gesture));
        }
        true
    }

    /// A step of a drag begun on a step of a setting's own editor: on a gauge, the step's number set to the level the
    /// pointer stands at, past the top or the bottom holding there, joined to the press's one undo step.
    pub(crate) fn drag_on_own_editor(&mut self, gesture: GestureStart, step: &UiDragStep) {
        let Some(edited) = self.own_editor() else { return };
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            place: visit.editor_place,
        };
        let Some(edit) = step
            .cell
            .and_then(|cell| level_toward(&page, self.room, cell))
            .and_then(|level| page.drag_to(level))
        else {
            return;
        };
        self.session.document.continue_gesture(gesture);
        self.edit_own(&edited, edit);
    }

    /// Insert step or Remove step on the cursor's step of a setting's own editor, where its row lets it; false where
    /// the page on top is no such editor.
    pub(crate) fn edit_own_steps(&mut self, edit: fn(usize) -> StepRowEdit) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        if let Some(made) = self.own_steps_edit(&edited, edit) {
            self.edit_own(&edited, made);
        }
        true
    }

    /// Whether the page on top is a setting's own editor whose cells last a length a setting says, which Cell length
    /// changes.
    pub(crate) fn has_cell_length(&self) -> bool {
        let edited = self.own_editor();
        edited.and_then(|edited| edited.editor()?.cell).is_some()
    }

    /// Whether the setting's own editor on top offers a choice of ready-made rows by a command, such as an
    /// Accompaniment's ready-made bars by Ready-made bar.
    pub(crate) fn offers_ready_made(&self, command: Command) -> bool {
        let ready_made = self.own_editor().and_then(|edited| edited.editor()?.ready_made);
        ready_made.is_some_and(|ready_made| ready_made.command == command)
    }

    /// The command of a setting's own editor that offers its choice of ready-made rows: the choice asked, the one
    /// chosen written over the row.
    pub(crate) fn pick_ready_made(&mut self) {
        let Some(edited) = self.own_editor() else { return };
        let Some(ready_made) = edited.editor().and_then(|editor| editor.ready_made) else {
            return;
        };
        self.run_operation(ready_made.operation, Request::new(Target::Edited(edited)));
    }

    /// Whether Remove step acts on a setting's own editor: where the row has more than its fewest steps.
    pub(crate) fn can_remove_own_step(&self) -> bool {
        let edited = self.own_editor();
        edited.is_some_and(|edited| self.own_steps_edit(&edited, StepRowEdit::Remove).is_some())
    }

    /// The edit Insert step or Remove step makes on the cursor's step, where the row lets it.
    fn own_steps_edit(
        &self,
        edited: &EditedSetting,
        edit: fn(usize) -> StepRowEdit,
    ) -> Option<StepRowEdit> {
        let place: StepPlace = self.session.navigation.trail().top().editor_place;
        EditorPage { document: &self.session.document, edited, place }.step_edit(edit)
    }

    /// A key's or a press's act on a setting's own editor: the Chord dialog opened on a progression's chord; a chord's
    /// part asked among its choices in the list under its cell; or the digits it types noted, the later digits of a
    /// number joining its first's undo step, and the edit made.
    fn make_own_act(&mut self, edited: &EditedSetting, act: EditorAct) {
        let (edit, typed) = match act {
            EditorAct::Choose { home, opens_on } => return self.session.pick_chord(home, opens_on),
            EditorAct::Pick { place, dialog } => {
                return self.session.ask_on_page(PageQuestion::Part(place), dialog)
            }
            EditorAct::Edit { edit, typed } => (edit, typed),
        };
        let now = self.session.document.gesture_start();
        let visit = self.session.navigation.trail_mut().top_mut();
        let before = visit.typed.take().filter(|typed| typed.text_on(&Focus::GridCell).is_some());
        if let Some(text) = typed {
            let continues = before.filter(|before| before.is_continued_by(&text));
            let start = continues.map_or(now, |before| before.start());
            visit.typed = Some(TypedDigits::on(Focus::GridCell, text, start));
            self.session.document.continue_gesture(start);
        }
        self.edit_own(edited, edit);
    }

    /// The choice made in the list under a chord's part's cell on the setting's own editor on top, written as one undo
    /// step.
    pub(crate) fn choose_own_part(&mut self, place: StepPlace, choice: usize) {
        if let Some(edited) = self.own_editor() {
            self.edit_own(&edited, StepRowEdit::Choose(place, choice));
        }
    }

    /// An edit of a setting's own editor made as one undo step, a refusal lit in the status.
    fn edit_own(&mut self, edited: &EditedSetting, edit: StepRowEdit) {
        if let Err(refusal) = self.session.edit_own(edited, edit) {
            self.session.show_refusal(refusal);
        }
    }
}
