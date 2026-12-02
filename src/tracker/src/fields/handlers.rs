// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a control does on each of its events, declared where the control is built: on press (ENTER or Space on a
//! button or a toggle), on change (a value stepped, typed or chosen), on clear (Bksp) and on open (ENTER opening a prompt,
//! a picker or another page). The settings page hands each event to the control under the cursor, so that no page holds
//! a function deciding what a key does to a field.

use std::fmt;
use std::rc::Rc;

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Field};
use crate::fields::question::Question;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;

/// What an event that gives no value does.
pub(crate) type OnEvent = Rc<dyn Fn(&mut App)>;

/// What a control does with an edit: a change handler is handed the value stepped, typed, chosen or picked, as the
/// edit that gives it.
pub(crate) type OnEdit = Rc<dyn Fn(&mut App, &Edit)>;

/// The choice a step of `[` or `]` gives, by its signed count of places, where the control steps through choices.
pub(crate) type OnStep = Rc<dyn Fn(&App, i64) -> Option<String>>;

/// What ENTER on a control asks for, a picker or a prompt, or the refusal saying why nothing can be asked.
pub(crate) type OnQuestion = Rc<dyn Fn(&App) -> Result<Question, &'static str>>;

/// What a control's handlers made of an edit: it is done, a picker or a prompt is to be asked, whose answer comes back
/// to the control's change handler, or nothing can be done, for the reason given.
#[derive(Debug, PartialEq)]
pub(crate) enum EditOutcome {
    Done,
    OpenDialog(Question),
    Refused(&'static str),
}

/// A control's handlers, each left out where the control has no such event.
#[derive(Clone, Default)]
pub(crate) struct Handlers {
    pub(crate) press: Option<OnEvent>,
    pub(crate) change: Option<OnEdit>,
    pub(crate) clear: Option<OnEvent>,
    pub(crate) open: Option<OnEvent>,
    /// What ENTER asks for, where it asks rather than acts.
    pub(crate) question: Option<OnQuestion>,
    /// The choice a step gives, handed to the change handler as chosen, where the control steps through its picker's
    /// choices.
    pub(crate) step: Option<OnStep>,
}

impl fmt::Debug for Handlers {
    /// Whether the control has each handler, in the order press, change, clear, open and step, since a handler itself
    /// has nothing to show.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let present = [
            self.press.is_some(),
            self.change.is_some(),
            self.clear.is_some(),
            self.open.is_some(),
            self.question.is_some(),
            self.step.is_some(),
        ];
        formatter.debug_list().entries(present).finish()
    }
}

/// A field with handlers handing each of its events to one function as an edit, where one table of the control's
/// kind, such as a generator's views or an instrument's writes, says what every edit does: a value stepped, typed or chosen,
/// Bksp, ENTER, and a toggle switched or a button pressed.
pub(crate) fn with_edit_handlers(field: Field, on_edit: OnEdit) -> Field {
    let pressed = field.control.press_edit();
    let changed = Rc::clone(&on_edit);
    let cleared = Rc::clone(&on_edit);
    let opened = Rc::clone(&on_edit);
    let field = field
        .on_change(move |app, edit| changed(app, edit))
        .on_clear(move |app| cleared(app, &Edit::Clear))
        .on_open(move |app| opened(app, &Edit::Enter));
    let Some(pressed) = pressed else {
        return field;
    };
    field.on_press(move |app| on_edit(app, &pressed))
}

impl Field {
    /// A field storing what each edit makes of it in a setting of a target.
    pub(crate) fn stored_in<T: SettingsTarget>(self, target: &T, setting: &str) -> Field {
        let control = self.control.cloned();
        let target = target.clone();
        let setting = setting.to_string();
        let store: OnEdit = Rc::new(move |app, edit| {
            if let Some(value) = control.value_to_store(edit) {
                target.write(app, &setting, value);
            }
        });
        with_edit_handlers(self, store)
    }
}

/// The choice that leaves a control's setting out as the control's clear; any other edit as it is.
fn clear_selects_unset(control: &dyn Control, edit: Edit) -> Edit {
    match &edit {
        Edit::Choice(chosen) if control.is_unset_choice(chosen) => Edit::Clear,
        _ => edit,
    }
}

impl Handlers {
    /// Hand an edit of a control to the handler for its event; nothing where the control has none.
    pub(crate) fn handle(
        &self,
        app: &mut App,
        control: &dyn Control,
        edit: Edit,
    ) -> Option<EditOutcome> {
        let edit = self.step_as_choice(app, edit);
        let edit = clear_selects_unset(control, edit);
        let call = self.call_for(control, &edit)?;
        match call {
            HandlerCall::Event(event) => event(app),
            HandlerCall::Change(on_change, change) => on_change(app, &change),
            HandlerCall::Ask(asks) => return Some(question_outcome(asks(app))),
        }
        Some(EditOutcome::Done)
    }

    /// The handler an edit goes to, with the value it gives, where the control has one for its event.
    fn call_for(&self, control: &dyn Control, edit: &Edit) -> Option<HandlerCall> {
        let pressed = control.is_button();
        match edit {
            Edit::Toggle(_) => event(&self.press),
            Edit::Enter if pressed => event(&self.press),
            Edit::Enter => match &self.question {
                Some(question) => Some(HandlerCall::Ask(question.clone())),
                None => event(&self.open),
            },
            Edit::Clear => event(&self.clear),
            Edit::Adjust(_)
            | Edit::Number(_)
            | Edit::Text(_)
            | Edit::Choice(_)
            | Edit::Picked(_) => self.changed(edit.clone()),
        }
    }

    /// A step of `[` or `]` as the choice it gives, where the control steps through choices; any other edit as it is.
    fn step_as_choice(&self, app: &App, edit: Edit) -> Edit {
        let Edit::Adjust(offset) = edit else {
            return edit;
        };
        let Some(step) = &self.step else {
            return edit;
        };
        match step(app, offset) {
            Some(chosen) => Edit::Choice(chosen),
            None => edit,
        }
    }

    fn changed(&self, change: Edit) -> Option<HandlerCall> {
        let on_change = self.change.clone()?;
        Some(HandlerCall::Change(on_change, change))
    }
}

/// An event's handler, where the control has one.
fn event(handler: &Option<OnEvent>) -> Option<HandlerCall> {
    handler.clone().map(HandlerCall::Event)
}

/// What a control that asks made of ENTER.
fn question_outcome(asking: Result<Question, &'static str>) -> EditOutcome {
    match asking {
        Ok(question) => EditOutcome::OpenDialog(question),
        Err(refusal) => EditOutcome::Refused(refusal),
    }
}

/// The handler an edit goes to, with the value a change gives it.
enum HandlerCall {
    Event(OnEvent),
    Change(OnEdit, Edit),
    Ask(OnQuestion),
}
