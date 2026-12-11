// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The functions that a field calls when something happens to it.

use std::fmt;
use std::rc::Rc;

use crate::fields::controls::FieldControl;
use crate::fields::field::{Edit, Field};
use crate::fields::question::Question;
use crate::fields::settings_target::SettingsTarget;
use crate::prelude::*;

pub(crate) type OnEvent = Rc<dyn Fn(&mut App)>;

pub(crate) type OnEdit = Rc<dyn Fn(&mut App, &Edit)>;

pub(crate) type OnStep = Rc<dyn Fn(&App, i64) -> Option<String>>;

pub(crate) type OnQuestion = Rc<dyn Fn(&App) -> Result<Question, &'static str>>;

#[derive(Debug, PartialEq)]
pub(crate) enum EditOutcome {
    Done,
    OpenDialog(Question),
    Refused(&'static str),
}

#[derive(Clone, Default)]
pub(crate) struct Handlers {
    pub(crate) press: Option<OnEvent>,
    pub(crate) change: Option<OnEdit>,
    pub(crate) clear: Option<OnEvent>,
    pub(crate) open: Option<OnEvent>,
    pub(crate) question: Option<OnQuestion>,
    pub(crate) step: Option<OnStep>,
    /// Called each time a key moves the cursor to the field.
    pub(crate) focus: Option<OnEvent>,
    pub(crate) reset: Option<OnEvent>,
}

impl fmt::Debug for Handlers {
    /// Shows which handlers exist, because functions cannot be printed.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let present = [
            self.press.is_some(),
            self.change.is_some(),
            self.clear.is_some(),
            self.open.is_some(),
            self.question.is_some(),
            self.step.is_some(),
            self.focus.is_some(),
            self.reset.is_some(),
        ];
        formatter.debug_list().entries(present).finish()
    }
}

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
    pub(crate) fn store_in_setting<T: SettingsTarget>(
        self,
        target: &T,
        setting: T::SettingId,
    ) -> Field {
        let control = self.control.cloned();
        let target = target.clone();
        let store: OnEdit = Rc::new(move |app, edit| {
            if let Some(value) = control.value_to_store(edit) {
                target.write(app, setting, value);
            }
        });
        with_edit_handlers(self, store)
    }
}

fn clear_selects_unset(control: &dyn FieldControl, edit: Edit) -> Edit {
    match &edit {
        Edit::Choice(chosen) if control.is_unset_choice(chosen) => Edit::Clear,
        _ => edit,
    }
}

impl Handlers {
    pub(crate) fn handle(
        &self,
        app: &mut App,
        control: &dyn FieldControl,
        edit: Edit,
    ) -> Option<EditOutcome> {
        let edit = self.step_as_choice(app, edit);
        let edit = clear_selects_unset(control, edit);
        let call = self.find_call(control, &edit)?;
        match call {
            HandlerCall::Event(event) => event(app),
            HandlerCall::Change(on_change, change) => on_change(app, &change),
            HandlerCall::Ask(asks) => return Some(question_outcome(asks(app))),
        }
        Some(EditOutcome::Done)
    }

    fn find_call(&self, control: &dyn FieldControl, edit: &Edit) -> Option<HandlerCall> {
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

fn event(handler: &Option<OnEvent>) -> Option<HandlerCall> {
    handler.clone().map(HandlerCall::Event)
}

fn question_outcome(question: Result<Question, &'static str>) -> EditOutcome {
    match question {
        Ok(question) => EditOutcome::OpenDialog(question),
        Err(refusal) => EditOutcome::Refused(refusal),
    }
}

enum HandlerCall {
    Event(OnEvent),
    Change(OnEdit, Edit),
    Ask(OnQuestion),
}
