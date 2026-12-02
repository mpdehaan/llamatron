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
use crate::ui::app::App;

/// The value a control's change gives: stepped by `[` or `]`, typed, chosen, or several picked together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// A step along the control's values, back for a negative count.
    Stepped(i64),
    Number(i64),
    Typed(String),
    Chosen(String),
    /// The values picked in a pick-many picker, in its options' order.
    Picked(Vec<String>),
}

/// What an event that gives no value does.
pub(crate) type OnEvent = Rc<dyn Fn(&mut App)>;

/// What a change does with the value it gives.
pub(crate) type OnChange = Rc<dyn Fn(&mut App, &Change)>;

/// The choice a step of `[` or `]` gives, by its signed count of places, where the control steps through choices.
pub(crate) type OnStep = Rc<dyn Fn(&App, i64) -> Option<String>>;

/// What ENTER on a control asks for, a picker or a prompt, or the refusal saying why nothing can be asked.
pub(crate) type OnAsk = Rc<dyn Fn(&App) -> Result<Question, &'static str>>;

/// What a control's handlers made of an edit: it is done, a picker or a prompt is to be asked, whose answer comes back
/// to the control's change handler, or nothing can be done, for the reason given.
#[derive(Debug, PartialEq)]
pub(crate) enum Handled {
    Done,
    Asks(Question),
    Refused(&'static str),
}

/// A control's handlers, each left out where the control has no such event.
#[derive(Clone, Default)]
pub(crate) struct Handlers {
    pub(crate) press: Option<OnEvent>,
    pub(crate) change: Option<OnChange>,
    pub(crate) clear: Option<OnEvent>,
    pub(crate) open: Option<OnEvent>,
    /// What ENTER asks for, where it asks rather than acts.
    pub(crate) asks: Option<OnAsk>,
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
            self.asks.is_some(),
            self.step.is_some(),
        ];
        formatter.debug_list().entries(present).finish()
    }
}

impl Change {
    /// The edit the change stands for, for a control whose events one function answers as edits.
    pub(crate) fn edit(&self) -> Edit {
        match self {
            Change::Stepped(offset) => Edit::Adjust(*offset),
            Change::Number(number) => Edit::Number(*number),
            Change::Typed(text) => Edit::Text(text.clone()),
            Change::Chosen(chosen) => Edit::Choice(chosen.clone()),
            Change::Picked(picked) => Edit::Picked(picked.clone()),
        }
    }
}

/// What answers each of a control's events as the edit it stands for, where one table of the control's kind, such as a
/// generator's views or an instrument's writes, says what every edit does.
pub(crate) type OnEdit = Rc<dyn Fn(&mut App, &Edit)>;

/// A field with handlers handing each of its events to one function as an edit: a value stepped, typed or chosen,
/// Bksp, ENTER, and a toggle switched or a button pressed.
pub(crate) fn with_edit_handlers(field: Field, on_edit: OnEdit) -> Field {
    let pressed = field.control.pressed();
    let changed = Rc::clone(&on_edit);
    let cleared = Rc::clone(&on_edit);
    let opened = Rc::clone(&on_edit);
    let field = field
        .on_change(move |app, change| changed(app, &change.edit()))
        .on_clear(move |app| cleared(app, &Edit::Clear))
        .on_open(move |app| opened(app, &Edit::Enter));
    let Some(pressed) = pressed else {
        return field;
    };
    field.on_press(move |app| on_edit(app, &pressed))
}

/// A field whose events that have no handler yet go to one function as edits, the handlers it has kept.
pub(crate) fn with_edit_handlers_where_none(field: Field, on_edit: OnEdit) -> Field {
    let own = field.handlers.clone();
    let mut field = with_edit_handlers(field, on_edit);
    let filled = &mut field.handlers;
    filled.press = own.press.or(filled.press.take());
    filled.change = own.change.or(filled.change.take());
    filled.clear = own.clear.or(filled.clear.take());
    filled.open = own.open.or(filled.open.take());
    field
}

impl Handlers {
    /// Hand an edit of a control to the handler for its event; nothing where the control has none.
    pub(crate) fn handle(
        &self,
        app: &mut App,
        control: &dyn Control,
        edit: Edit,
    ) -> Option<Handled> {
        let edit = self.stepped_to_choice(app, edit);
        let call = self.call_for(control, &edit)?;
        match call {
            Call::Event(event) => event(app),
            Call::Change(on_change, change) => on_change(app, &change),
            Call::Ask(asks) => return Some(asked(asks(app))),
        }
        Some(Handled::Done)
    }

    /// The handler an edit goes to, with the value it gives, where the control has one for its event.
    fn call_for(&self, control: &dyn Control, edit: &Edit) -> Option<Call> {
        let pressed = control.is_button();
        match edit {
            Edit::Toggle(_) => event(&self.press),
            Edit::Enter if pressed => event(&self.press),
            Edit::Enter => match &self.asks {
                Some(asks) => Some(Call::Ask(asks.clone())),
                None => event(&self.open),
            },
            Edit::Clear => event(&self.clear),
            Edit::Adjust(offset) => self.changed(Change::Stepped(*offset)),
            Edit::Number(number) => self.changed(Change::Number(*number)),
            Edit::Text(text) => self.changed(Change::Typed(text.clone())),
            Edit::Choice(chosen) => self.changed(Change::Chosen(chosen.clone())),
            Edit::Picked(picked) => self.changed(Change::Picked(picked.clone())),
        }
    }

    /// A step of `[` or `]` as the choice it gives, where the control steps through choices; any other edit as it is.
    fn stepped_to_choice(&self, app: &App, edit: Edit) -> Edit {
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

    fn changed(&self, change: Change) -> Option<Call> {
        let on_change = self.change.clone()?;
        Some(Call::Change(on_change, change))
    }
}

/// An event's handler, where the control has one.
fn event(handler: &Option<OnEvent>) -> Option<Call> {
    handler.clone().map(Call::Event)
}

/// What a control that asks made of ENTER.
fn asked(asking: Result<Question, &'static str>) -> Handled {
    match asking {
        Ok(question) => Handled::Asks(question),
        Err(refusal) => Handled::Refused(refusal),
    }
}

/// The handler an edit goes to, with the value a change gives it.
enum Call {
    Event(OnEvent),
    Change(OnChange, Change),
    Ask(OnAsk),
}
