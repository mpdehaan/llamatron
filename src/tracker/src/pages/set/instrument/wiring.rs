// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Connects the fields of the instrument page to the reset key that puts back the part each belongs to, and a kit's
//! voices' names to their renaming.

use std::rc::Rc;

use llamatron_synthesis::constants::spec;

use super::reset::ResetTarget;
use super::InstrumentEditor;
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::prelude::*;

pub(in crate::pages::set) struct Wiring {
    /// The instrument whose page the fields are on; none on the mixers page, which has no reset key.
    editor: Option<InstrumentEditor>,
    pub(super) is_kit: bool,
}

impl Wiring {
    pub(super) fn of(editor: &InstrumentEditor) -> Wiring {
        Wiring { editor: Some(editor.clone()), is_kit: false }
    }

    /// The wiring of a mixer's fields, which no reset key puts back.
    pub(in crate::pages::set) fn of_mixer() -> Wiring {
        Wiring { editor: None, is_kit: false }
    }

    /// The field, the reset key putting back the part of an instrument's sound it belongs to, where it belongs to one; a
    /// kit's oscillators are its voices, each reset of its own.
    pub(super) fn with_reset(&self, target: Option<ResetTarget>, field: Field) -> Field {
        let Some(editor) = &self.editor else {
            return field;
        };
        let kit_oscillators = self.is_kit.then_some(ResetTarget::Part(spec::OSCILLATORS));
        let Some(target) = target.filter(|target| Some(*target) != kit_oscillators) else {
            return field;
        };
        let editor = editor.clone();
        field.on_reset(move |app| editor.ask_reset(app, target))
    }

    /// A kit's voice's name, by its number from 1, renamed by what is typed into it, its slot's name again with `Bksp`,
    /// and the voice put back as it starts with the reset key.
    pub(super) fn voice_name(&self, number: usize, field: Field) -> Field {
        let Some(editor) = self.editor.clone() else {
            return field;
        };
        let renamed =
            Rc::new(move |app: &mut App, edit: &Edit| editor.rename_voice(app, number, edit));
        self.with_reset(Some(ResetTarget::Voice(number)), with_edit_handlers(field, renamed))
    }
}

impl InstrumentEditor {
    pub(super) fn event(
        &self,
        action: fn(&InstrumentEditor, &mut App),
    ) -> impl Fn(&mut App) + 'static {
        let editor = self.clone();
        move |app| action(&editor, app)
    }
}
