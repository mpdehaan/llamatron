// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's oscillators as the settings their type's object describes: the columns its rows show in, each row's
//! facts, and a value stored through the object's setter back into the instrument's sound.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{Editor, RowKey, ShownColumn};
use llamatron_core::editing::facts::Facts;
use llamatron_core::editing::refusal::Refusal;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::settings::Described;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators;

use super::values::part_label;
use crate::document::Document;
use crate::fields::plain_data::{data_of, plain_of};
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditedSet, FieldLabels, InstrumentRef, SettingsTarget};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// The oscillators of the instrument of a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OscillatorsRef {
    pub instrument: String,
}

/// An instrument's oscillators as their type's editor edits them: the instrument's sound, the editor, and the
/// oscillators' data.
struct Edited {
    sound: Sound,
    editor: Editor,
    part: Data,
}

impl OscillatorsRef {
    /// The oscillators' editor and data, as the instrument's sound holds them; None where their type is edited by its
    /// description.
    fn edited(&self, setlist: &Setlist) -> Option<Edited> {
        let sound = Sound::of(setlist.instrument(&self.instrument)?);
        let editor = oscillators::editor(&sound.part_type(OSCILLATORS))?;
        let part = sound.part(OSCILLATORS);
        Some(Edited { sound, editor, part })
    }

    /// The columns the oscillators' rows show in, as the oscillators stand.
    pub(super) fn columns(&self, document: &Document) -> Vec<ShownColumn> {
        let edited = self.edited(document.setlist());
        edited.map_or_else(Vec::new, |edited| (edited.editor.columns)(&edited.part))
    }

    fn facts(&self, document: &Document, key: RowKey) -> Option<Facts> {
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.key == key).map(|row| row.facts)
    }

    /// The instrument's sound with a value stored through a row of its oscillators, or why their object refused it;
    /// None where the instrument has no such oscillators.
    fn stored(
        &self,
        setlist: &Setlist,
        key: RowKey,
        value: Option<&Data>,
    ) -> Option<Result<Data, Refusal>> {
        let Edited { sound, editor, part } = self.edited(setlist)?;
        let stored = (editor.store)(&part, key, &plain_of(value));
        Some(stored.map(|part| sound.with_part(OSCILLATORS, part)))
    }
}

impl SettingsTarget for OscillatorsRef {
    type Key = RowKey;

    fn setting_specs(&self) -> &'static [SettingSpec<OscillatorsRef>] {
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
            // The sound is the instrument's own, changed through its oscillators' setter, which checked the value.
            let _ = instrument.set_sound(Some(sound));
        }
    }

    /// Stores a value through the oscillators' setter, or shows why it refused it.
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

    /// An oscillator's field is labeled by the part, or by its item's number where it is one of several, and its column
    /// shows its short label.
    fn field_labels(&self, facts: &RowFacts) -> Option<FieldLabels> {
        let full = match facts.number {
            Some(number) => named(facts.label, &[(fill::NUMBER, number.into())]),
            None => part_label(OSCILLATORS, facts.label),
        };
        let shown = facts.short_label.unwrap_or(facts.label).to_string();
        Some(FieldLabels { full, shown })
    }
}
