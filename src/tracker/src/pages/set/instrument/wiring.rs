// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a field of the Instrument page writes, and the wiring that gives each field that writes its handlers: its
//! edits go to the editor, and ENTER asks through a picker of the page's own where what it writes has one.

use std::rc::Rc;

use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::pages::set::instrument::{pickers, InstrumentEditor};
use crate::ui::app::App;

/// What a field of the page writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Write {
    /// One of the instrument's own settings, the engine that plays it, whether it is percussion, its General MIDI sound.
    Setting(&'static str),
    EngineOf,
    Percussion,
    GmSound,
    /// One of its sound's own settings, a part's type or setting, an item or entry of a part's list, or a setting of an
    /// item of one of its sound's lists by its number from 1.
    Sound(&'static str),
    /// One of the voice's connections, such as To Amp's, shown on where the sound holds it unhooked as false.
    Connection(&'static str),
    PartType(&'static str),
    Part(&'static str, &'static str),
    /// A setting of an item of a part's list, by the item's number from 1, such as one of Basic's oscillators' Waves.
    ListItem(&'static str, usize, &'static str),
    /// An entry of a part's list of numbers, by its key and its place from 0, such as one of a drum's knobs.
    ListEntry(&'static str, &'static str, usize),
    Item(&'static str, usize, &'static str),
}

/// What makes the page's fields write: the editor each field that writes hands its edits to.
pub(super) struct Wiring {
    editor: InstrumentEditor,
    /// Each field that writes, with what it writes, for the tests to find it by.
    #[cfg(test)]
    pub(super) wired: Vec<(Write, Field)>,
}

impl Wiring {
    pub(super) fn of(editor: &InstrumentEditor) -> Wiring {
        Wiring {
            editor: editor.clone(),
            #[cfg(test)]
            wired: Vec::new(),
        }
    }

    /// A field with handlers writing what it is said to write.
    pub(super) fn wired(&mut self, write: Write, field: Field) -> Field {
        let field = self.editor.handled(field, write);
        #[cfg(test)]
        self.wired.push((write, field.clone()));
        field
    }
}

impl InstrumentEditor {
    /// A field with handlers writing what it is said to write.
    fn handled(&self, field: Field, write: Write) -> Field {
        let editor = self.clone();
        let handled = with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| editor.edit_write(app, write, edit)),
        );
        if !pickers::asks_for(write) {
            return handled;
        }
        let asker = self.clone();
        handled.asks(move |app| pickers::asked(asker.instrument(app), write))
    }

    /// One of the editor's methods as a handler of an event that gives no value, holding the editor.
    pub(super) fn event(
        &self,
        act: fn(&InstrumentEditor, &mut App),
    ) -> impl Fn(&mut App) + 'static {
        let editor = self.clone();
        move |app| act(&editor, app)
    }
}
