// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part of an instrument's voice (its oscillators, its filter) as the settings its type's object describes: the
//! columns its rows show in, each row's facts, and a value stored through the object's setter back into the
//! instrument's sound; and the columns of a voice part's tab drawn from them.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{Editor, RowKey, ShownColumn};
use llamatron_core::editing::facts::Facts;
use llamatron_core::editing::refusal::Refusal;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::settings::Described;
use llamatron_synthesis::synth::sound;

use super::values::part_label;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::Document;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::plain_data::{data_of, plain_of};
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditedSet, FieldLabels, InstrumentRef, SettingsTarget};
use crate::fields::tab_box::TabColumn;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// A part of the voice of the instrument of a name, by its slot, such as the oscillators or the filter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VoicePartRef {
    pub instrument: String,
    pub part: &'static str,
}

/// A voice part as its type's editor edits it: the instrument's sound, the editor, and the part's data.
struct Edited {
    sound: Sound,
    editor: Editor,
    part: Data,
}

impl VoicePartRef {
    /// The part's editor and data, as the instrument's sound holds them; None where its type is edited by its
    /// description.
    fn edited(&self, setlist: &Setlist) -> Option<Edited> {
        let sound = Sound::of(setlist.instrument(&self.instrument)?);
        let editor = sound::editor(self.part, &sound.part_type(self.part))?;
        let part = sound.part(self.part);
        Some(Edited { sound, editor, part })
    }

    /// The columns the part's rows show in, as the part stands.
    pub(super) fn columns(&self, document: &Document) -> Vec<ShownColumn> {
        let edited = self.edited(document.setlist());
        edited.map_or_else(Vec::new, |edited| (edited.editor.columns)(&edited.part))
    }

    fn facts(&self, document: &Document, key: RowKey) -> Option<Facts> {
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.key == key).map(|row| row.facts)
    }

    /// The instrument's sound with a value stored through a row of its part, or why the part's object refused it;
    /// None where the instrument has no such part.
    fn stored(
        &self,
        setlist: &Setlist,
        key: RowKey,
        value: Option<&Data>,
    ) -> Option<Result<Data, Refusal>> {
        let Edited { sound, editor, part } = self.edited(setlist)?;
        let stored = (editor.store)(&part, key, &plain_of(value));
        Some(stored.map(|part| sound.with_part(self.part, part)))
    }
}

impl SettingsTarget for VoicePartRef {
    type Key = RowKey;

    fn setting_specs(&self) -> &'static [SettingSpec<VoicePartRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: RowKey) -> Option<Data> {
        data_of(self.facts(document, setting)?.own)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: RowKey, value: Option<Data>) {
        let Some(Ok(sound)) = self.stored(edited.setlist, setting, value.as_ref()) else {
            return;
        };
        if let Some(instrument) = edited.setlist.instrument_mut(&self.instrument) {
            // The sound is the instrument's own, changed through its part's setter, which checked the value.
            let _ = instrument.set_sound(Some(sound));
        }
    }

    /// Stores a value through the part's setter, or shows why it refused it.
    fn write(&self, app: &mut App, setting: RowKey, value: Option<Data>) {
        match self.stored(app.document.setlist(), setting, value.as_ref()) {
            Some(Ok(sound)) => {
                InstrumentRef { name: self.instrument.clone() }.write_sound(app, Some(sound));
            }
            Some(Err(refusal)) => app.refuse(&refusal.into_message()),
            None => {}
        }
    }

    fn exists(&self, document: &Document) -> bool {
        document.setlist().instrument(&self.instrument).is_some()
    }

    fn described(&self, _setting: RowKey) -> Option<&'static Described> {
        None
    }

    fn row_facts(&self, document: &Document, setting: RowKey) -> Option<RowFacts> {
        self.facts(document, setting).map(RowFacts::from)
    }

    /// A field is labeled by its part, or by its item's number where it is one of several, and its column shows its
    /// short label.
    fn field_labels(&self, facts: &RowFacts) -> Option<FieldLabels> {
        let full = match facts.number {
            Some(number) => named(facts.label, &[(fill::NUMBER, number.into())]),
            None => part_label(self.part, facts.label),
        };
        let shown = facts.short_label.unwrap_or(facts.label).to_string();
        Some(FieldLabels { full, shown })
    }
}

impl InstrumentEditor {
    /// Whether the voice part in a slot is an object of its own, which its tab draws from its rows.
    pub(super) fn is_edited(sound: &Sound, part: &str) -> bool {
        sound::editor(part, &sound.part_type(part)).is_some()
    }

    /// The columns of a voice part's settings as its type's object describes them, each field putting the part back
    /// as its type starts with the reset key.
    pub(super) fn edited_columns(
        &self,
        app: &App,
        wiring: &mut Wiring,
        part: &'static str,
    ) -> Vec<TabColumn> {
        let target = VoicePartRef { instrument: self.name.clone(), part };
        let context = TargetContext { app, target: &target };
        let mut columns = Vec::new();
        for column in target.columns(&app.document) {
            let fields = Self::edited_fields(&column, &context, wiring);
            columns.push(TabColumn::new(column.heading.as_deref(), fields));
        }
        columns
    }

    /// Every field of a voice part's settings as its type's object describes them, its columns one after another, for
    /// a part shown in one column of a tab shared with others, as each envelope is.
    pub(super) fn edited_part_fields(
        &self,
        app: &App,
        wiring: &mut Wiring,
        part: &'static str,
    ) -> Vec<Field> {
        let target = VoicePartRef { instrument: self.name.clone(), part };
        let context = TargetContext { app, target: &target };
        let mut fields = Vec::new();
        for column in target.columns(&app.document) {
            fields.extend(Self::edited_fields(&column, &context, wiring));
        }
        fields
    }

    /// A column's fields, each putting the part back as its type starts with the reset key.
    fn edited_fields(
        column: &ShownColumn,
        context: &TargetContext<'_, VoicePartRef>,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let reset = Write::PartType(context.target.part);
        column
            .rows
            .iter()
            .map(|row| wiring.with_reset(reset, setting_field(row.key, context)))
            .collect()
    }
}
