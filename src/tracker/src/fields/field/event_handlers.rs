// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a field does when a key changes it: the handlers a page hangs on it, and the edit handed to them.

use std::rc::Rc;

use super::{Edit, Field, Steps};
use crate::fields::handlers::EditOutcome;
use crate::fields::question::Question;
use crate::page_core::app::App;

impl Field {
    /// The control with what ENTER or Space does on it, a button or a toggle.
    pub(crate) fn on_press(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.press = Some(Rc::new(handler));
        self
    }

    /// The control with what a value stepped, typed or chosen does.
    pub(crate) fn on_change(mut self, handler: impl Fn(&mut App, &Edit) + 'static) -> Field {
        self.handlers.change = Some(Rc::new(handler));
        self
    }

    /// The control with what Bksp does.
    pub(crate) fn on_clear(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.clear = Some(Rc::new(handler));
        self
    }

    /// The control with what ENTER opens: a prompt, a picker or another page.
    pub(crate) fn on_open(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.open = Some(Rc::new(handler));
        self
    }

    /// The control with what ENTER asks for, a picker or a prompt: the page asks it, and the answer comes back to the
    /// control's change handler.
    pub(crate) fn with_question(mut self, asked: impl Fn(&App) -> Question + 'static) -> Field {
        self.handlers.question = Some(Rc::new(move |app| Ok(asked(app))));
        self
    }

    /// The control with a picker of choices as what ENTER asks for, which `[` and `]` also step through, stopping at
    /// both ends: the answer and each step come back to the control's change handler as the choice.
    pub(crate) fn with_stepped_question(self, asked: impl Fn(&App) -> Question + 'static) -> Field {
        let asked = Rc::new(asked);
        let stepping = asked.clone();
        let mut field = self.with_question(move |app| asked(app));
        field.handlers.step = Some(Rc::new(move |app, offset| {
            Steps::of_picker(stepping(app))?.stepped(offset)
        }));
        field
    }

    /// The control with the choices `[` and `]` step through, worked out from the set as each step is taken; each step
    /// comes back to the control's change handler as the choice.
    pub(crate) fn with_steps(mut self, steps: impl Fn(&App) -> Steps + 'static) -> Field {
        self.handlers.step = Some(Rc::new(move |app, offset| steps(app).stepped(offset)));
        self
    }

    /// The control with what ENTER asks for, or the refusal saying why nothing can be asked, such as a picker of a list
    /// the set has nothing in.
    pub(crate) fn with_question_unless(
        mut self,
        asked: impl Fn(&App) -> Result<Question, &'static str> + 'static,
    ) -> Field {
        self.handlers.question = Some(Rc::new(asked));
        self
    }

    /// Hand an edit to the handler for its event; nothing where the field has none.
    pub(crate) fn handle(&self, app: &mut App, edit: Edit) -> Option<EditOutcome> {
        self.handlers.handle(app, self.control.as_ref(), edit)
    }
}
