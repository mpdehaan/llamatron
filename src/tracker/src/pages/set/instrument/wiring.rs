// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Connects the fields of the instrument page to what they write.

use std::rc::Rc;

use llamatron_backend::parts::Setting;

use super::reset::ResetTarget;
use super::{pickers, InstrumentEditor};
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::page_core::app::App;

/// One number of a setting of an item of a part's list, such as a voice's Decay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ItemEntry {
    pub part: &'static str,
    pub number: usize,
    pub setting: &'static Setting,
    pub index: usize,
}

/// What a field writes. The number of an item counts from 1, and the index of a ListEntry from 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Write {
    Setting(&'static str),
    Engine,
    GmSound,
    Sound(&'static str),
    Connection(&'static str),
    PartType(&'static str),
    Part(&'static str, &'static str),
    ListItem(&'static str, usize, &'static str),
    ListEntry(&'static str, &'static str, usize),
    ListItemEntry(ItemEntry),
    Item(&'static str, usize, &'static str),
}

pub(super) struct Wiring {
    editor: InstrumentEditor,
    pub(super) is_kit: bool,
    #[cfg(test)]
    pub(super) connected: Vec<(Write, Field)>,
}

impl Wiring {
    pub(super) fn of(editor: &InstrumentEditor) -> Wiring {
        Wiring {
            editor: editor.clone(),
            is_kit: false,
            #[cfg(test)]
            connected: Vec::new(),
        }
    }

    pub(super) fn connected(&mut self, write: Write, field: Field) -> Field {
        let field = self.editor.handled(field, write);
        let field = self.with_reset(write, field);
        #[cfg(test)]
        self.connected.push((write, field.clone()));
        field
    }

    /// The field, resetting what it writes to if that is a part of the sound.
    pub(super) fn with_reset(&self, write: Write, field: Field) -> Field {
        let Some(target) = ResetTarget::of(write, self.is_kit) else {
            return field;
        };
        let editor = self.editor.clone();
        field.on_reset(move |app| editor.ask_reset(app, target))
    }
}

impl InstrumentEditor {
    fn handled(&self, field: Field, write: Write) -> Field {
        let editor = self.clone();
        let handled = with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| editor.edit_write(app, write, edit)),
        );
        if !pickers::has_question(write) {
            return handled;
        }
        let asker = self.clone();
        handled.with_question(move |app| pickers::question_for(asker.instrument(app), write))
    }

    pub(super) fn event(
        &self,
        action: fn(&InstrumentEditor, &mut App),
    ) -> impl Fn(&mut App) + 'static {
        let editor = self.clone();
        move |app| action(&editor, app)
    }
}
