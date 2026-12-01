// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a control does on each of its events, declared where the control is built: on press (ENTER or Space on a
//! button or a toggle), on change (a value stepped, typed or chosen), on clear (Bksp) and on open (ENTER opening a prompt,
//! a picker or another page). The settings page hands each event to the control under the cursor, so that no page holds
//! a function deciding what a key does to a field.

use std::fmt;
use std::rc::Rc;

use crate::forms::nodes::{Edit, Kind};
use crate::ui::app::App;

/// The value a control's change gives: stepped by `[` or `]`, typed, or chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// A step along the control's values, back for a negative count.
    Stepped(i64),
    Number(i64),
    Typed(String),
    Chosen(String),
}

/// What an event that gives no value does.
pub(crate) type OnEvent = Rc<dyn Fn(&mut App)>;

/// What a change does with the value it gives.
pub(crate) type OnChange = Rc<dyn Fn(&mut App, &Change)>;

/// A control's handlers, each left out where the control has no such event.
#[derive(Clone, Default)]
pub(crate) struct Handlers {
    pub(crate) press: Option<OnEvent>,
    pub(crate) change: Option<OnChange>,
    pub(crate) clear: Option<OnEvent>,
    pub(crate) open: Option<OnEvent>,
}

impl fmt::Debug for Handlers {
    /// Whether the control has each handler, in the order press, change, clear and open, since a handler itself has
    /// nothing to show.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let present = [
            self.press.is_some(),
            self.change.is_some(),
            self.clear.is_some(),
            self.open.is_some(),
        ];
        formatter.debug_list().entries(present).finish()
    }
}

/// An edit a control's handlers did not take, handed back for its page to apply.
pub(crate) struct Unhandled(pub(crate) Box<Edit>);

impl Handlers {
    /// Hand an edit of a control of a kind to the handler for its event, or hand it back where the control has none.
    pub(crate) fn handle(&self, app: &mut App, kind: &Kind, edit: Edit) -> Result<(), Unhandled> {
        let Some(call) = self.call_for(kind, &edit) else {
            return Err(Unhandled(Box::new(edit)));
        };
        match call {
            Call::Event(event) => event(app),
            Call::Change(on_change, change) => on_change(app, &change),
        }
        Ok(())
    }

    /// The handler an edit goes to, with the value it gives, where the control has one for its event.
    fn call_for(&self, kind: &Kind, edit: &Edit) -> Option<Call> {
        let pressed = matches!(kind, Kind::Button);
        match edit {
            Edit::Toggle(_) => event(&self.press),
            Edit::Enter if pressed => event(&self.press),
            Edit::Enter => event(&self.open),
            Edit::Clear => event(&self.clear),
            Edit::Adjust(offset) => self.changed(Change::Stepped(*offset)),
            Edit::Number(number) => self.changed(Change::Number(*number)),
            Edit::Text(text) => self.changed(Change::Typed(text.clone())),
            Edit::Choice(chosen) => self.changed(Change::Chosen(chosen.clone())),
            _ => None,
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

/// The handler an edit goes to, with the value a change gives it.
enum Call {
    Event(OnEvent),
    Change(OnChange, Change),
}
