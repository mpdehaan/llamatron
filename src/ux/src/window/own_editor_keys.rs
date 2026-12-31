// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sends keys, clicks and drags to the row of steps that a setting is edited as, and makes the changes that the session
//! says they do (`src/session/src/own_editor.rs`). A key that the row does not use goes on to the page.

use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::pages::own_editors::{EditedSetting, StepRowEdit};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::GestureOwner;
use llamatron_session::navigation::grid::PointerPress;
use llamatron_session::own_editor::{EditorAct, EditorPage};
use llamatron_session::pattern_page::questions::PageQuestion;

use crate::description::page::UiPageDescription;
use crate::looks::own_editor::{level_toward, step_on_cell};
use crate::window::dragging::UiPressOrigin;
use crate::window::input::{UiDragStep, UiPointerPress};
use crate::window::pattern_keys::move_of;
use crate::window::pattern_mouse::pointer_press;
use crate::window::UiWindow;

impl UiWindow {
    /// The setting whose row of steps the page's cursor is in.
    pub(crate) fn own_editor(&self) -> Option<EditedSetting> {
        self.editor_at(&self.page_cursor_place()?)
    }

    /// The setting whose row of steps is at a place of the page: a field's, or that of the page's own drawing.
    fn editor_at(&self, place: &Focus) -> Option<EditedSetting> {
        match place {
            Focus::GridCell => self.page_address().edited_setting(),
            Focus::Field(id) => {
                let (_, page) = self.laid_out_page();
                let UiPageDescription::Details(details) = &*page else { return None };
                let edited = details.field(id)?.subject.as_ref()?.edited_setting()?;
                edited.is_in_field().then_some(edited)
            }
            _ => None,
        }
    }

    /// Whether the cursor is in a setting's own editor whose setting cannot be changed, such as a factory groove's cells,
    /// so that none of its edits is offered.
    pub(crate) fn is_own_editor_locked(&self) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let row = edited.rows.row(self.session.document.scope(), edited.setting);
        row.is_some_and(|row| !row.can_be_changed())
    }

    /// Whether the step under the cursor of a setting's own editor takes a key.
    pub(crate) fn is_taken_by_step(&self, key: Key) -> bool {
        let Some(edited) = self.own_editor() else { return false };
        let step = self.session.navigation.trail().top().editor_step;
        let page = EditorPage { document: &self.session.document, edited: &edited, step };
        page.act(key, "").is_some()
    }

    /// What a key does on a setting's own editor; false where the cursor is in none, or where the key does nothing
    /// there and continues to the page, as from a page's edge.
    pub(crate) fn press_on_own_editor(&mut self, key: Key) -> bool {
        let Some(place) = self.page_cursor_place() else { return false };
        let Some(edited) = self.editor_at(&place) else { return false };
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            step: visit.editor_step,
        };
        if let Some(way) = move_of(key) {
            let Some(moved) = page.moved(way) else { return false };
            let visit = self.session.navigation.trail_mut().top_mut();
            visit.editor_step = moved;
            visit.typed = None;
            return true;
        }
        let typed = visit.typed.as_ref().and_then(|typed| typed.text_on(&place));
        let Some(act) = page.act(key, typed.unwrap_or_default()) else { return false };
        self.make_own_act((place, &edited), act);
        true
    }

    /// Puts the cursor on the nearest step of the row that Left or Right has moved it to: the first after Right, the
    /// last after Left.
    pub(crate) fn enter_own_editor(&mut self, key: Key) {
        if !matches!(key, Key::Left | Key::Right) {
            return;
        }
        let Some(edited) = self.own_editor() else { return };
        let page = EditorPage { document: &self.session.document, edited: &edited, step: 0 };
        let last = page.held().map_or(0, |held| held.count().saturating_sub(1));
        let step = if key == Key::Left { last } else { 0 };
        self.session.navigation.trail_mut().top_mut().editor_step = step;
    }

    /// A press of the pointer on a step of a setting's own editor: the cursor put there, and what the session says the
    /// press does there done, a click on a gauge beginning what a drag along it continues; false for a press anywhere
    /// else.
    pub(crate) fn click_on_own_editor(&mut self, press: &UiPointerPress) -> bool {
        let Some(place) = self.page_place(press.target) else { return false };
        let Some(edited) = self.editor_at(&place) else { return false };
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            step: visit.editor_step,
        };
        let found = press.cell.and_then(|cell| step_on_cell(&page, self.room, cell));
        let Some((step, level)) = found else { return false };
        let pressed = page.press(step, level, pointer_press(press));
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.editor_step = pressed.step;
        visit.cursor = Some(place.clone());
        visit.typed = None;
        if let Some(act) = pressed.act {
            self.change_in_gesture(GestureOwner::Press, |window| {
                window.make_own_act((place, &edited), act);
            });
        }
        if pointer_press(press) == PointerPress::Click && level.is_some() {
            self.begin_press(UiPressOrigin::GaugeStep);
        }
        true
    }

    /// A step of a drag begun on a step of a setting's own editor: on a gauge, the step's number set to the level the
    /// pointer is at, limited to the top and the bottom, as part of the press's one undo step.
    pub(crate) fn drag_on_own_editor(&mut self, step: &UiDragStep) {
        let Some(edited) = self.own_editor() else { return };
        let visit = self.session.navigation.trail().top();
        let page = EditorPage {
            document: &self.session.document,
            edited: &edited,
            step: visit.editor_step,
        };
        let Some(edit) = step
            .cell
            .and_then(|cell| level_toward(&page, self.room, cell))
            .and_then(|level| page.drag_to(level))
        else {
            return;
        };
        self.change_in_gesture(GestureOwner::Press, |window| window.edit_own(&edited, edit));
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

    /// Whether the setting's own editor on top offers a choice of ready-made rows, such as an Accompaniment's ready-made
    /// bars.
    pub(crate) fn offers_ready_made(&self) -> bool {
        self.own_editor().and_then(|edited| edited.editor()?.ready_made).is_some()
    }

    /// Ready-made bar on a setting's own editor: the choice asked, the one chosen written over the row.
    pub(crate) fn pick_ready_made(&mut self) {
        let Some(edited) = self.own_editor() else { return };
        let Some(ready_made) = edited.editor().and_then(|editor| editor.ready_made) else {
            return;
        };
        self.run_operation(ready_made, Request::new(Target::Edited(edited)));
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

    /// A key's or a press's act on a setting's own editor: a step's number asked in a box; or the edit made, in the undo
    /// step it belongs to.
    fn make_own_act(&mut self, (place, edited): (Focus, &EditedSetting), act: EditorAct) {
        match act {
            EditorAct::Ask { step, dialog } => {
                self.session.ask_on_page(PageQuestion::EditorStep(step), dialog);
            }
            EditorAct::Edit { edit, grouping } => {
                self.change_cell(place, grouping, |window| window.edit_own(edited, edit));
            }
        }
    }

    /// The number typed for a step of the setting's own editor on top, written as one undo step; refused where it is no
    /// number.
    pub(crate) fn answer_own_step(&mut self, step: usize, answer: &Answer) {
        let Some(edited) = self.own_editor() else { return };
        let page = EditorPage { document: &self.session.document, edited: &edited, step };
        match page.answered(answer) {
            Ok(Some(edit)) => self.edit_own(&edited, edit),
            Ok(None) => {}
            Err(refusal) => self.session.show_refusal(refusal),
        }
    }

    /// An edit of a setting's own editor made as one undo step, a refusal lit in the status.
    fn edit_own(&mut self, edited: &EditedSetting, edit: StepRowEdit) {
        if let Err(refusal) = self.session.edit_own(edited, edit) {
            self.session.show_refusal(refusal);
        }
    }
}
