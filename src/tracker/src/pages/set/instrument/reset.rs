// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts the part of a sound under the cursor back as its Type starts.

use llamatron_backend::parts::effects::texts::MSG_EFFECT_BLOCK_LABEL;
use llamatron_model::file::data::Data;
use llamatron_names::file_format::InstrumentSetting;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, messages, named, synths};

use super::kit::voice_name;
use super::values::part_list;
use super::wiring::Write;
use super::InstrumentEditor;
use crate::dialogs::{Answer, ConfirmDialog, OpensOn};
use crate::document::settings::named_in;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::playback::instrument_sound::Sound;
use crate::widgets::panels::dialog::TitleKind;

/// What a reset puts back. Voices and slots are counted from 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ResetTarget {
    Part(&'static str),
    Voice(usize),
    Slot(&'static str, usize),
}

impl ResetTarget {
    /// What a field that writes to a sound resets, if it belongs to a part.
    pub(super) fn of(write: Write, is_kit: bool) -> Option<ResetTarget> {
        match write {
            Write::ListItem(_, number, _) if is_kit => Some(ResetTarget::Voice(number)),
            Write::ListItemEntry(entry) => Some(ResetTarget::Voice(entry.number)),
            Write::PartType(spec::OSCILLATORS) if is_kit => None,
            Write::PartType(part)
            | Write::Part(part, _)
            | Write::ListItem(part, _, _)
            | Write::ListEntry(part, _, _) => Some(ResetTarget::Part(part)),
            Write::Sound(spec::VOLUME) => Some(ResetTarget::Part(spec::AMP)),
            Write::Sound(spec::VOICES) => Some(ResetTarget::Part(spec::OSCILLATORS)),
            Write::Connection(spec::DISCONNECT_AMP) => Some(ResetTarget::Part(spec::ENV1)),
            Write::Connection(spec::DISCONNECT_FILTER) => Some(ResetTarget::Part(spec::ENV2)),
            Write::Item(list, number, _) => Some(ResetTarget::Slot(list, number)),
            Write::Sound(_)
            | Write::Connection(_)
            | Write::Setting(_)
            | Write::Engine
            | Write::GmSound => None,
        }
    }

    fn shown_name(self, sound: &Sound) -> String {
        match self {
            ResetTarget::Part(part) => named_in(labels::MSG_PART_HEADINGS, part),
            ResetTarget::Voice(number) => voice_name(sound, number),
            ResetTarget::Slot(list, number) => {
                let template = match list {
                    spec::EFFECTS => MSG_EFFECT_BLOCK_LABEL,
                    spec::LFOS => synths::MSG_LFO_LABEL,
                    _ => synths::MSG_SLOT_HEADING,
                };
                named(template, &[(fill::NUMBER, number.into())])
            }
        }
    }

    fn reset(self, sound: &Sound) -> Option<Data> {
        match self {
            ResetTarget::Part(part) => {
                let mut changed = sound.with_part_reset(part);
                if let Some(setting) = setting_beside(part) {
                    changed.remove(setting);
                }
                Some(changed)
            }
            ResetTarget::Voice(number) => {
                let list = part_list(sound, spec::OSCILLATORS)?;
                Some(sound.with_list_item_reset(&list, number))
            }
            ResetTarget::Slot(list, number) => {
                let type_key = match list {
                    spec::EFFECTS => spec::EFFECT,
                    _ => spec::TYPE,
                };
                Some(sound.with_item_reset(list, number, type_key))
            }
        }
    }
}

/// The setting that a part's tab shows and the sound stores beside the part.
fn setting_beside(part: &str) -> Option<&'static str> {
    match part {
        spec::OSCILLATORS => Some(spec::VOICES),
        spec::AMP => Some(spec::VOLUME),
        spec::ENV1 => Some(spec::DISCONNECT_AMP),
        spec::ENV2 => Some(spec::DISCONNECT_FILTER),
        _ => None,
    }
}

impl InstrumentEditor {
    pub(super) fn ask_reset(&self, app: &mut App, target: ResetTarget) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let what = target.shown_name(&Sound::of(instrument));
        let words = [(fill::WHAT, what.as_str().into())];
        let question = named(messages::MSG_RESET_QUESTION, &words);
        let editor = self.clone();
        let no_lines = Vec::new();
        let dialog = ConfirmDialog::new(&question, no_lines, OpensOn::Yes, TitleKind::Confirm)
            .then(Box::new(move |app: &mut App, _: &Answer| {
                editor.reset(app, target);
            }));
        app.show_dialog(Box::new(dialog));
    }

    fn reset(&self, app: &mut App, target: ResetTarget) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let changed = target.reset(&Sound::of(instrument));
        if changed.is_some() {
            self.target().write(app, InstrumentSetting::SOUND, changed);
        }
    }
}
