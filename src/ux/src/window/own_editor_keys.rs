// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's own editor by keys and by the mouse: the arrows, Home and End move its cursor along the row, stopping at
//! either end, from where the keys go on as from a page's edge; Space and ENTER flip the step's switch, a click on the
//! step the cursor is on flips it, a right click does what `Bksp` does; Insert step and Remove step put in and take out
//! the cursor's step. The session says what each does (session/own_editor.rs); each change is one undo step, and a
//! refusal is lit in the status.

use llamatron_model::pages::own_editors::{EditedSetting, StepRowEdit};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::own_editor::EditorPage;

use crate::looks::own_editor::step_on_cell;
use crate::window::input::UiPointerPress;
use crate::window::pattern_keys::move_of;
use crate::window::pattern_mouse::pointer_press;
use crate::window::UiWindow;

impl UiWindow {
    /// The setting edited on the page on top, where it is a setting's own editor.
    pub(crate) fn own_editor(&self) -> Option<EditedSetting> {
        match self.page_address() {
            PageAddress::OwnEditor(edited) => Some(edited.clone()),
            _ => None,
        }
    }

    /// What a key does on a setting's own editor; false where the page on top is none, or where the key does nothing
    /// there and goes on, as from a page's edge.
    pub(crate) fn press_on_own_editor(&mut self, key: Key) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let step = self.session.navigation.trail().top().editor_step;
        let page = EditorPage { document: &self.session.document, edited: &edited, step };
        if let Some(way) = move_of(key) {
            let Some(moved) = page.moved(way) else { return false };
            self.session.navigation.trail_mut().top_mut().editor_step = moved;
            return true;
        }
        let Some(edit) = page.act(key) else { return false };
        self.edit_own(&edited, edit);
        true
    }

    /// A press of the pointer on a step of a setting's own editor: the cursor put there, and what the session says the
    /// press does there done; false for a press anywhere else.
    pub(crate) fn click_on_own_editor(&mut self, press: &UiPointerPress) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            step: visit.editor_step,
        };
        let Some(step) = press.cell.and_then(|cell| step_on_cell(&page, press.target, cell)) else {
            return false;
        };
        let pressed = page.press(step, pointer_press(press));
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.editor_step = pressed.step;
        visit.cursor = Some(Focus::GridCell);
        if let Some(edit) = pressed.edit {
            self.edit_own(&edited, edit);
        }
        true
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
        let step = self.session.navigation.trail().top().editor_step;
        EditorPage { document: &self.session.document, edited, step }.step_edit(edit)
    }

    /// An edit of a setting's own editor made as one undo step, a refusal lit in the status.
    fn edit_own(&mut self, edited: &EditedSetting, edit: StepRowEdit) {
        if let Err(refusal) = self.session.edit_own(edited, edit) {
            self.show_refusal(refusal);
        }
    }
}
