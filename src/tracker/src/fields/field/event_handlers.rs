// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Connects a field's events to what they do.

use std::rc::Rc;

use super::{ChoiceStepper, Edit, Field};
use crate::fields::handlers::EditOutcome;
use crate::fields::question::Question;
use crate::prelude::*;

impl Field {
    pub(crate) fn on_press(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.press = Some(Rc::new(handler));
        self
    }

    pub(crate) fn on_change(mut self, handler: impl Fn(&mut App, &Edit) + 'static) -> Field {
        self.handlers.change = Some(Rc::new(handler));
        self
    }

    pub(crate) fn on_clear(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.clear = Some(Rc::new(handler));
        self
    }

    pub(crate) fn on_open(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.open = Some(Rc::new(handler));
        self
    }

    pub(crate) fn on_focus(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.focus = Some(Rc::new(handler));
        self
    }

    pub(crate) fn focus(&self, app: &mut App) {
        if let Some(handler) = &self.handlers.focus {
            handler(app);
        }
    }

    pub(crate) fn on_reset(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.reset = Some(Rc::new(handler));
        self
    }

    pub(crate) fn can_reset(&self) -> bool {
        self.handlers.reset.is_some()
    }

    pub(crate) fn reset(&self, app: &mut App) {
        if let Some(handler) = &self.handlers.reset {
            handler(app);
        }
    }

    pub(crate) fn with_question(mut self, question: impl Fn(&App) -> Question + 'static) -> Field {
        self.handlers.question = Some(Rc::new(move |app| Ok(question(app))));
        self
    }

    pub(crate) fn with_stepped_question(
        self,
        question: impl Fn(&App) -> Question + 'static,
    ) -> Field {
        let question = Rc::new(question);
        let question_for_steps = question.clone();
        let mut field = self.with_question(move |app| question(app));
        field.handlers.step = Some(Rc::new(move |app, offset| {
            ChoiceStepper::from_question(question_for_steps(app))?.stepped(offset)
        }));
        field
    }

    /// The steps are worked out each time, because the set may have changed.
    pub(crate) fn with_steps(mut self, steps: impl Fn(&App) -> ChoiceStepper + 'static) -> Field {
        self.handlers.step = Some(Rc::new(move |app, offset| steps(app).stepped(offset)));
        self
    }

    pub(crate) fn with_question_unless(
        mut self,
        question: impl Fn(&App) -> Result<Question, &'static str> + 'static,
    ) -> Field {
        self.handlers.question = Some(Rc::new(question));
        self
    }

    pub(crate) fn handle(&self, app: &mut App, edit: Edit) -> Option<EditOutcome> {
        self.handlers.handle(app, self.control.as_ref(), edit)
    }
}
