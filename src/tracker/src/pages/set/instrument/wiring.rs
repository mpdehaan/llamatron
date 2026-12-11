// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Connects the fields of the instrument page to what they write.

use std::rc::Rc;

use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_synthesis::constants::spec;

use super::mixer_ref::MixerRef;
use super::reset::ResetTarget;
use super::{pickers, InstrumentEditor};
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::prelude::*;

/// What a field writes. The number of an item or a kit's voice counts from 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::pages::set) enum Write {
    Setting(SettingId),
    Engine,
    GmSound,
    Sound(&'static str),
    PartType(&'static str),
    VoiceName(usize),
    Item(&'static str, usize, &'static str),
}

/// What the fields write into: an instrument's settings, or one of the song's mixers.
#[derive(Clone)]
enum WiringTarget {
    Instrument(InstrumentEditor),
    Mixer(MixerRef),
}

pub(in crate::pages::set) struct Wiring {
    owner: WiringTarget,
    pub(super) is_kit: bool,
    #[cfg(test)]
    pub(super) connected: Vec<(Write, Field)>,
}

impl Wiring {
    pub(super) fn of(editor: &InstrumentEditor) -> Wiring {
        Wiring::owned_by(WiringTarget::Instrument(editor.clone()))
    }

    /// The wiring of a mixer's fields, which write into the song's mixer.
    pub(in crate::pages::set) fn of_mixer(mixer: MixerRef) -> Wiring {
        Wiring::owned_by(WiringTarget::Mixer(mixer))
    }

    fn owned_by(owner: WiringTarget) -> Wiring {
        Wiring {
            owner,
            is_kit: false,
            #[cfg(test)]
            connected: Vec::new(),
        }
    }

    pub(in crate::pages::set) fn connected(&mut self, write: Write, field: Field) -> Field {
        let field = match &self.owner {
            WiringTarget::Instrument(editor) => {
                self.with_reset(ResetTarget::of(write), editor.handled(field, write))
            }
            WiringTarget::Mixer(mixer) => mixer.handled(field, write),
        };
        #[cfg(test)]
        self.connected.push((write, field.clone()));
        field
    }

    /// The field, the reset key putting back the part of an instrument's sound it belongs to, where it belongs to one; a
    /// kit's oscillators are its voices, each reset of its own.
    pub(super) fn with_reset(&self, target: Option<ResetTarget>, field: Field) -> Field {
        let WiringTarget::Instrument(editor) = &self.owner else {
            return field;
        };
        let kit_oscillators = self.is_kit.then_some(ResetTarget::Part(spec::OSCILLATORS));
        let Some(target) = target.filter(|target| Some(*target) != kit_oscillators) else {
            return field;
        };
        let editor = editor.clone();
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
