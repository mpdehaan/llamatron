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
use llamatron_synthesis::constants::spec::{
    self, EFFECT, EFFECTS, KIT_VOICES, LFOS, MATRIX, OSCILLATORS,
};
use llamatron_synthesis::synth::oscillators::kit::KitVoiceSettings;
use llamatron_synthesis::synth::oscillators::{self, Plays};
use llamatron_synthesis::synth::{matrix, modulators, sound};
use llamatron_synthesis::{effects, Layout, LayoutItem, Setting};

use super::values::{part_label, text};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::constants::spec::BYPASS;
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

/// Where a part of the voice stands: in a slot of its own, such as the filter; as an item of one of the sound's
/// lists, such as the third Modulators slot, by its number from 1; or as a voice of a kit in the oscillators' place,
/// by its number from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VoicePlace {
    Part(&'static str),
    Item { list: &'static str, number: usize },
    KitVoice { number: usize },
}

/// A kit's voices as the sound holds them, or its engine starts it on.
fn kit_voices(sound: &Sound) -> Vec<Data> {
    sound.part_value(OSCILLATORS, KIT_VOICES).as_list().map(<[Data]>::to_vec).unwrap_or_default()
}

/// An effect block with its effect's settings replaced by an effect's data: the block keeps its own Effect choice and
/// Bypass, which are the block's and not the effect's, and takes every setting of the effect's data but its type.
fn effect_block(sound: &Sound, number: usize, effect: &Data) -> Data {
    let block = sound.item(EFFECTS, number);
    let own =
        [EFFECT, BYPASS].into_iter().filter_map(|name| Some((name, block.get(name)?.clone())));
    let mut pairs: Vec<(&str, Data)> = own.collect();
    if let Data::Map(settings) = effect {
        let named =
            settings.iter().filter_map(|(name, value)| Some((name.as_str()?, value.clone())));
        pairs.extend(named.filter(|(name, _)| *name != spec::TYPE));
    }
    Data::map_of(pairs)
}

/// Whether the sound plays a kit in place of its oscillators.
pub(super) fn plays_a_kit(sound: &Sound) -> bool {
    oscillators::plays_of(&sound.part(OSCILLATORS)) == Plays::Kit
}

/// The setting of a key that a kit's voice has, as the kit's layout of a voice names it.
fn kit_voice_setting(sound: &Sound, key: &str) -> Option<&'static Setting> {
    let Layout::OneOfList(list) = sound::described(&sound.part_type(OSCILLATORS))?.layout else {
        return None;
    };
    let items = list.columns.iter().flat_map(|column| column.items);
    items.filter_map(LayoutItem::setting).find(|setting| setting.key == key)
}

impl VoicePlace {
    /// The type the sound holds in this place: a Modulators slot's, an LFO unless set; an effect block's, its Effect;
    /// another list's item has one kind.
    fn kind(self, sound: &Sound) -> String {
        match self {
            VoicePlace::Part(part) => sound.part_type(part),
            VoicePlace::Item { list: LFOS, number } => text(&sound.lfo_setting(number, spec::TYPE)),
            VoicePlace::Item { list: EFFECTS, number } => {
                text(&sound.item(EFFECTS, number).get(EFFECT).cloned().unwrap_or(Data::Null))
            }
            VoicePlace::Item { list, .. } => list.to_string(),
            VoicePlace::KitVoice { .. } => KIT_VOICES.to_string(),
        }
    }

    /// The setting of a key the part in this place has, as its type's description names it.
    fn setting(self, sound: &Sound, key: &str) -> Option<&'static Setting> {
        let described = match self {
            VoicePlace::Part(_) => sound::described(&self.kind(sound)),
            VoicePlace::Item { list: LFOS, .. } => modulators::modulator(&self.kind(sound)),
            VoicePlace::Item { list: MATRIX, .. } => Some(&matrix::slot::SLOT),
            VoicePlace::Item { list: EFFECTS, .. } => effects::effect(&self.kind(sound)),
            VoicePlace::Item { .. } => None,
            VoicePlace::KitVoice { .. } => return kit_voice_setting(sound, key),
        };
        described?.setting(key)
    }

    /// The editor of the type the sound holds in this place; None where that type is edited by its description.
    fn editor(self, sound: &Sound) -> Option<Editor> {
        let slot = match self {
            VoicePlace::Part(part) => part,
            VoicePlace::Item { list, .. } => list,
            VoicePlace::KitVoice { .. } => {
                return plays_a_kit(sound).then(Editor::of::<KitVoiceSettings>);
            }
        };
        sound::editor(slot, &self.kind(sound))
    }

    /// The part's data as the sound holds it in this place.
    fn data(self, sound: &Sound) -> Data {
        match self {
            VoicePlace::Part(part) => sound.part(part),
            VoicePlace::Item { list, number } => sound.item(list, number),
            VoicePlace::KitVoice { number } => {
                let voice = kit_voices(sound).get(number.saturating_sub(1)).cloned();
                voice.unwrap_or_else(|| Data::Map(Vec::new()))
            }
        }
    }

    /// The sound with the part in this place replaced whole.
    fn with(self, sound: &Sound, part: Data) -> Data {
        match self {
            VoicePlace::Part(slot) => sound.with_part(slot, part),
            VoicePlace::Item { list: EFFECTS, number } => {
                sound.with_item(EFFECTS, number, effect_block(sound, number, &part))
            }
            VoicePlace::Item { list, number } => sound.with_item(list, number, part),
            VoicePlace::KitVoice { number } => {
                let mut voices = kit_voices(sound);
                while voices.len() < number {
                    voices.push(Data::Map(Vec::new()));
                }
                if let Some(place) = number.checked_sub(1) {
                    voices[place] = part;
                }
                sound.with_part_value(OSCILLATORS, KIT_VOICES, Data::List(voices))
            }
        }
    }

    /// The write whose reset puts the part in this place back as its type starts.
    fn reset(self) -> Write {
        match self {
            VoicePlace::Part(part) => Write::PartType(part),
            VoicePlace::Item { list, number } => Write::Item(list, number, spec::TYPE),
            VoicePlace::KitVoice { number } => Write::ListItem(OSCILLATORS, number, spec::MACHINE),
        }
    }

    /// A setting's full label in this place: after its part's name, or filled with its item's number.
    fn label(self, label: &str) -> String {
        match self {
            VoicePlace::Part(part) => part_label(part, label),
            VoicePlace::Item { number, .. } | VoicePlace::KitVoice { number } => {
                named(label, &[(fill::NUMBER, number.into())])
            }
        }
    }
}

/// A part of the voice of the instrument of a name, by the place it stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VoicePartRef {
    pub instrument: String,
    pub place: VoicePlace,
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
        let editor = self.place.editor(&sound)?;
        let part = self.place.data(&sound);
        Some(Edited { sound, editor, part })
    }

    /// The columns the part's rows show in, as the part stands.
    pub(super) fn columns(&self, document: &Document) -> Vec<ShownColumn> {
        let edited = self.edited(document.setlist());
        edited.map_or_else(Vec::new, |edited| (edited.editor.columns)(&edited.part))
    }

    /// The key of the row that shows the part's setting of a file key, where its type's object shows one.
    pub(super) fn row_key(&self, document: &Document, key: &str) -> Option<RowKey> {
        let sound = Sound::of(document.setlist().instrument(&self.instrument)?);
        let setting = self.place.setting(&sound, key)?;
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.facts.setting == Some(setting.key)).map(|row| row.key)
    }

    /// The key of the row of a label, such as one knob of a drum voice's.
    pub(super) fn row_key_labeled(&self, document: &Document, label: &str) -> Option<RowKey> {
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.facts.label == label).map(|row| row.key)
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
        Some(stored.map(|part| self.place.with(&sound, part)))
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
            None => self.place.label(facts.label),
        };
        let shown = facts.short_label.unwrap_or(facts.label).to_string();
        Some(FieldLabels { full, shown })
    }
}

impl InstrumentEditor {
    /// Whether the voice part in a place is an object of its own, which its tab draws from its rows.
    pub(super) fn is_edited(sound: &Sound, place: VoicePlace) -> bool {
        place.editor(sound).is_some()
    }

    /// The columns of a voice part's settings as its type's object describes them, each field putting the part back
    /// as its type starts with the reset key.
    pub(super) fn edited_columns(
        &self,
        app: &App,
        wiring: &mut Wiring,
        place: VoicePlace,
    ) -> Vec<TabColumn> {
        let target = VoicePartRef { instrument: self.name.clone(), place };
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
        place: VoicePlace,
    ) -> Vec<Field> {
        let target = VoicePartRef { instrument: self.name.clone(), place };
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
        let reset = context.target.place.reset();
        column
            .rows
            .iter()
            .map(|row| wiring.with_reset(reset, setting_field(row.key, context)))
            .collect()
    }
}
