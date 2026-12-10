// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part of an instrument's voice (its oscillators, its filter) as the settings its type's object describes: the
//! columns its rows show in, each row's facts, and a value stored through the object's setter back into the
//! instrument's sound; and the columns of a voice part's tab drawn from them.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{Editor, RowKey, ShownColumn, ShownRow};
use llamatron_core::editing::facts::Facts;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Line;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::settings::Described;
use llamatron_synthesis::constants::spec::{
    self, EFFECT, EFFECTS, KIT_VOICES, LFOS, MATRIX, OSCILLATORS,
};
use llamatron_synthesis::synth::oscillators::kit::KitVoiceSettings;
use llamatron_synthesis::synth::oscillators::{self, Plays};
use llamatron_synthesis::synth::{matrix, modulators, sound};
use llamatron_synthesis::{effects, Layout, LayoutItem, Part, Setting};

use super::mixer_ref::MixerRef;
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

    /// The description of the type the sound holds in this place; None for a kit's voice, described by its machine.
    fn described(self, sound: &Sound) -> Option<&'static Part> {
        match self {
            VoicePlace::Part(_) => sound::described(&self.kind(sound)),
            VoicePlace::Item { list: LFOS, .. } => modulators::modulator(&self.kind(sound)),
            VoicePlace::Item { list: MATRIX, .. } => Some(&matrix::slot::SLOT),
            VoicePlace::Item { list: EFFECTS, .. } => effects::effect(&self.kind(sound)),
            VoicePlace::Item { .. } | VoicePlace::KitVoice { .. } => None,
        }
    }

    /// The setting of a key the part in this place has, as its type's description names it.
    fn setting(self, sound: &Sound, key: &str) -> Option<&'static Setting> {
        match self {
            VoicePlace::KitVoice { .. } => kit_voice_setting(sound, key),
            _ => self.described(sound)?.setting(key),
        }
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

    /// A setting's full label in this place: after its part's name, or filled with its item's number and, for a row in
    /// a line of cells, the line's place.
    fn label_in(self, label: &str, line: Option<Line>) -> String {
        let number = match self {
            VoicePlace::Part(part) => return part_label(part, label),
            VoicePlace::Item { number, .. } | VoicePlace::KitVoice { number } => number,
        };
        let mut fills = vec![(fill::NUMBER, number.into())];
        fills.extend(line.map(|line| (fill::TAP, line.place.into())));
        named(label, &fills)
    }
}

/// Whose sound a voice part is of: an instrument, by its name, or one of the current song's mixers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::pages::set) enum SoundOwner {
    Instrument(String),
    Mixer(MixerRef),
}

impl SoundOwner {
    /// The owner's sound in a set, a mixer's being of the song of a name.
    fn sound(&self, setlist: &Setlist, song: &str) -> Option<Sound> {
        match self {
            SoundOwner::Instrument(name) => Some(Sound::of(setlist.instrument(name)?)),
            SoundOwner::Mixer(mixer) => Some(mixer.sound_in(setlist.song(song)?)),
        }
    }

    fn sound_in(&self, document: &Document) -> Option<Sound> {
        self.sound(document.setlist(), document.current_song_name())
    }
}

/// A part of the voice of an instrument's or a mixer's sound, by the place it stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::pages::set) struct VoicePartRef {
    pub owner: SoundOwner,
    pub place: VoicePlace,
}

/// A voice part as its type's editor edits it: the owner's sound, the editor, and the part's data.
struct Edited {
    sound: Sound,
    editor: Editor,
    part: Data,
}

impl VoicePartRef {
    /// The part's editor and data, as its owner's sound holds them; None where its type is edited by its description.
    fn edited(&self, sound: Option<Sound>) -> Option<Edited> {
        let sound = sound?;
        let editor = self.place.editor(&sound)?;
        let part = self.place.data(&sound);
        Some(Edited { sound, editor, part })
    }

    /// The columns the part's rows show in, as the part stands.
    pub(super) fn columns(&self, document: &Document) -> Vec<ShownColumn> {
        let edited = self.edited(self.owner.sound_in(document));
        edited.map_or_else(Vec::new, |edited| (edited.editor.columns)(&edited.part))
    }

    /// The key of the row that shows the part's setting of a file key, where its type's object shows one.
    pub(super) fn row_key(&self, document: &Document, key: &str) -> Option<RowKey> {
        let sound = self.owner.sound_in(document)?;
        let setting = self.place.setting(&sound, key)?;
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.facts.setting == Some(setting.key)).map(|row| row.key)
    }

    /// The key of the row of a label, such as one knob of a drum voice's.
    pub(super) fn row_key_labeled(&self, document: &Document, label: &str) -> Option<RowKey> {
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.facts.label == label).map(|row| row.key)
    }

    /// A line of cells as one field: its label filled with the item's number and the line's place, and the shorter
    /// label its column shows.
    fn line_field(&self, line: Line, cells: Vec<Field>) -> Field {
        let label = self.place.label_in(line.label, Some(line));
        let shown = named(line.short_label, &[(fill::TAP, line.place.into())]);
        Field::with_cells(&label, cells).with_label_override(&shown)
    }

    fn facts(&self, document: &Document, key: RowKey) -> Option<Facts> {
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.key == key).map(|row| row.facts)
    }

    /// The owner's sound with a value stored through a row of its part, the part moved to where it starts on that value,
    /// or why the part's object refused it; None where the owner has no such part.
    fn stored(
        &self,
        sound: Option<Sound>,
        key: RowKey,
        value: Option<&Data>,
    ) -> Option<Result<Data, Refusal>> {
        let Edited { sound, editor, part } = self.edited(sound)?;
        let setting = (editor.columns)(&part)
            .into_iter()
            .flat_map(|column| column.rows)
            .find(|row| row.key == key)
            .and_then(|row| row.facts.setting);
        let described = self.place.described(&sound);
        let started = move |part: Data| match (described, setting) {
            (Some(described), Some(setting)) => described.started(setting, value, part),
            _ => part,
        };
        let stored = (editor.store)(&part, key, &plain_of(value));
        Some(stored.map(|part| self.place.with(&sound, started(part))))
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
        let owned = self.owner.sound(edited.setlist, edited.song);
        let Some(Ok(sound)) = self.stored(owned, setting, value.as_ref()) else {
            return;
        };
        // The sound is the owner's own, changed through its part's setter, which checked the value.
        match &self.owner {
            SoundOwner::Instrument(name) => {
                if let Some(instrument) = edited.setlist.instrument_mut(name) {
                    let _ = instrument.set_sound(Some(sound));
                }
            }
            SoundOwner::Mixer(mixer) => {
                if let Some(song) = edited.song() {
                    mixer.store_sound_in(song, &sound);
                }
            }
        }
    }

    /// Stores a value through the part's setter, or shows why it refused it.
    fn write(&self, app: &mut App, setting: RowKey, value: Option<Data>) {
        match self.stored(self.owner.sound_in(&app.document), setting, value.as_ref()) {
            Some(Ok(sound)) => match &self.owner {
                SoundOwner::Instrument(name) => {
                    InstrumentRef { name: name.clone() }.write_sound(app, Some(sound));
                }
                SoundOwner::Mixer(mixer) => mixer.store_sound(app, &sound),
            },
            Some(Err(refusal)) => app.refuse(&refusal.into_message()),
            None => {}
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.owner.sound_in(document).is_some()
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
            None => self.place.label_in(facts.label, facts.line),
        };
        let shown = facts.short_label.unwrap_or(facts.label).to_string();
        Some(FieldLabels { full, shown })
    }
}

impl InstrumentEditor {
    /// The part of this instrument's voice in a place.
    pub(super) fn part_ref(&self, place: VoicePlace) -> VoicePartRef {
        VoicePartRef { owner: SoundOwner::Instrument(self.name.clone()), place }
    }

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
        Self::object_columns(app, wiring, &self.part_ref(place))
    }

    /// The columns of the settings of a part of any owner's sound, as its type's object describes them.
    pub(super) fn object_columns(
        app: &App,
        wiring: &mut Wiring,
        target: &VoicePartRef,
    ) -> Vec<TabColumn> {
        let context = TargetContext { app, target };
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
        let target = self.part_ref(place);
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
        let mut fields = Vec::new();
        let mut rows = column.rows.iter().peekable();
        while let Some(row) = rows.next() {
            let field = wiring.with_reset(reset, setting_field(row.key, context));
            let Some(line) = row.facts.line else {
                fields.push(field);
                continue;
            };
            let mut cells = vec![field.pad_value(line.width)];
            let in_line =
                |next: &&ShownRow| next.facts.line.is_some_and(|next| next.place == line.place);
            while let Some(next) = rows.next_if(in_line) {
                let width = next.facts.line.map_or(0, |next| next.width);
                cells.push(
                    wiring.with_reset(reset, setting_field(next.key, context)).pad_value(width),
                );
            }
            fields.push(context.target.line_field(line, cells));
        }
        fields
    }
}
