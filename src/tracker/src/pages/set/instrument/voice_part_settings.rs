// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part of an instrument's voice (its oscillators, its filter) as the settings its type's object describes: the
//! columns its rows show in, each row's facts, and a value stored through the object's setter back into the
//! instrument's sound; and the columns of a voice part's tab drawn from them.

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::{
    RowIndex, SavedObject as _, SavedObjectAccess, ShownColumn, ShownRow,
};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::CellLine;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::instrument::SOUND;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::constants::spec::{self, EFFECTS, KIT_VOICES, LFOS, OSCILLATORS};
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::synth::oscillators::kit::{Kit, KitVoiceSettings};
use llamatron_synthesis::synth::oscillators::{self, Polyphony};
use llamatron_synthesis::synth::sound::block::{EffectBlock, EFFECT};
use llamatron_synthesis::synth::sound::list_item::SoundListItem;
use llamatron_synthesis::synth::sound::modulator_slot::{ModulatorSlot, MODULATOR};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_synthesis::synth::{amp, sound};

use super::reset::ResetTarget;
use super::values::part_label;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::document::Document;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditScope, FieldLabels, InstrumentRef, SettingsTarget};
use crate::fields::tab_box::TabColumn;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// A kit voice's gauges are narrow, so that its settings fit beside the list of voices at 80 columns.
const KIT_GAUGE_CELLS: usize = 8;

/// Where a part of the voice stands: in a slot of its own, such as the filter; as an item of one of the sound's
/// lists, such as the third Modulators slot, by its number from 1; or as a voice of a kit in the oscillators' place,
/// by its number from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VoicePlace {
    Part(&'static str),
    Item { list: &'static str, number: usize },
    KitVoice { number: usize },
}

/// The kit a sound plays in place of its oscillators, as the sound holds it or its engine starts it on.
pub(super) fn kit_of(sound: &Sound) -> Kit {
    Kit::of(&sound.part(OSCILLATORS))
}

/// Whether the sound plays a kit in place of its oscillators.
pub(super) fn plays_a_kit(sound: &Sound) -> bool {
    oscillators::plays_of(&sound.part(OSCILLATORS)) == Polyphony::Kit
}

impl VoicePlace {
    /// The type the sound holds in this place: a Modulators slot's, an LFO unless set; an effect block's, its Effect;
    /// another list's item has one kind.
    fn kind(self, sound: &Sound) -> String {
        match self {
            VoicePlace::Part(part) => sound.part_type(part),
            VoicePlace::Item { list: LFOS, number } => {
                sound.synth().list_item::<ModulatorSlot>(number).get(&MODULATOR)
            }
            VoicePlace::Item { list: EFFECTS, number } => {
                sound.synth().list_item::<EffectBlock>(number).get(&EFFECT)
            }
            VoicePlace::Item { list, .. } => list.to_string(),
            VoicePlace::KitVoice { .. } => KIT_VOICES.to_string(),
        }
    }

    /// The editor of the type the sound holds in this place; None where that type is edited by its description.
    fn editor(self, sound: &Sound) -> Option<SavedObjectAccess> {
        let slot = match self {
            VoicePlace::Part(part) => part,
            VoicePlace::Item { list, .. } => list,
            VoicePlace::KitVoice { .. } => {
                return plays_a_kit(sound).then(SavedObjectAccess::of::<KitVoiceSettings>);
            }
        };
        sound::editor(slot, &self.kind(sound))
    }

    /// The part's data as the sound holds it in this place.
    fn data(self, sound: &Sound) -> Data {
        match self {
            VoicePlace::Part(part) => sound.part(part),
            VoicePlace::Item { list, number } => sound.item(list, number),
            VoicePlace::KitVoice { number } => kit_of(sound)
                .voice(number)
                .map_or_else(|| Data::Map(Vec::new()), |voice| voice.to_data()),
        }
    }

    /// The sound with the part in this place replaced whole.
    fn with(self, sound: &Sound, part: Data) -> Data {
        match self {
            VoicePlace::Part(slot) => sound.with_part(slot, part),
            VoicePlace::Item { list: EFFECTS, number } => {
                let block = sound.synth().list_item::<EffectBlock>(number);
                sound.with_item(EFFECTS, number, block.with_effect_settings(&part).item_data())
            }
            VoicePlace::Item { list, number } => sound.with_item(list, number, part),
            VoicePlace::KitVoice { number } => {
                let mut kit = kit_of(sound);
                kit.with_voice(number, &KitVoiceSettings::from_data(&part));
                sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data())
            }
        }
    }

    /// What the reset key puts back as its type starts: the part in this place.
    fn reset(self) -> ResetTarget {
        match self {
            VoicePlace::Part(part) => ResetTarget::Part(part),
            VoicePlace::Item { list, number } => ResetTarget::Slot(list, number),
            VoicePlace::KitVoice { number } => ResetTarget::Voice(number),
        }
    }

    /// A setting's full label in this place: after its part's name, or filled with its item's number and, for a row in
    /// a line of cells, the line's place.
    fn label_in(self, label: &str, line: Option<CellLine>) -> String {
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
    Mixer(MixerPlace),
}

impl SoundOwner {
    /// The owner's sound in a set, a mixer's being of the song of a name.
    fn sound(&self, setlist: &Setlist, song: &str) -> Option<Sound> {
        match self {
            SoundOwner::Instrument(name) => Some(Sound::of(setlist.instrument(name)?)),
            SoundOwner::Mixer(place) => Some(Sound::of_mixer(&setlist.song(song)?.mixer(*place))),
        }
    }

    pub(in crate::pages::set) fn sound_in(&self, document: &Document) -> Option<Sound> {
        self.sound(document.setlist(), document.current_song_name())
    }

    /// Stores a sound changed through its parts' setters, which checked each value, as the owner's.
    fn store_in(&self, edited: &mut EditScope<'_>, sound: &Data) {
        match self {
            SoundOwner::Instrument(name) => {
                let _ = edited.setlist.change_instrument(name, |instrument| {
                    instrument.set(&SOUND, Some(SynthSound::from_data(sound)))
                });
            }
            SoundOwner::Mixer(place) => {
                if let Some(song) = edited.song() {
                    let mixer = song.mixer(*place).with_sound(&SynthSound::from_data(sound));
                    song.set_mixer(*place, &mixer);
                }
            }
        }
    }
}

/// An item of one of an instrument's or a mixer's sound's lists, such as an effect block or a Mod Matrix route, by its
/// number from 1, as its object's rows edit it.
pub(super) struct SoundItemRef<I: SoundListItem> {
    owner: SoundOwner,
    number: usize,
    /// Where the item's rows stand in the sound the page draws, worked out once for all its fields.
    context: Rc<I::Context>,
}

impl<I: SoundListItem> Clone for SoundItemRef<I> {
    fn clone(&self) -> SoundItemRef<I> {
        let context = Rc::clone(&self.context);
        SoundItemRef { owner: self.owner.clone(), number: self.number, context }
    }
}

impl<I: SoundListItem> SoundItemRef<I> {
    /// An item of a sound its owner holds.
    pub(super) fn new(owner: SoundOwner, number: usize, sound: &Sound) -> SoundItemRef<I> {
        SoundItemRef { owner, number, context: Rc::new(I::context(sound.synth())) }
    }

    /// The item's object, as its owner's sound holds it.
    fn item(&self, document: &Document) -> Option<I> {
        Some(self.owner.sound_in(document)?.synth().list_item(self.number))
    }
}

impl<I: SoundListItem + 'static> SettingsTarget for SoundItemRef<I> {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SoundItemRef<I>>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        I::row(setting)?.value.own(&self.item(document)?).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let (Some(row), Some(sound)) =
            (I::row(setting), self.owner.sound(edited.setlist, edited.song))
        else {
            return;
        };
        let held: I = sound.synth().list_item(self.number);
        let mut item = held.clone();
        let stored = row.value.store(&mut item, &PlainValue::of(value.as_ref()));
        // An item left as it was is not written, so that the sound gains no empty item before it.
        if stored.is_ok() && item != held {
            self.owner.store_in(edited, &sound.with_item(I::LIST, self.number, item.item_data()));
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.owner.sound_in(document).is_some()
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let item = self.item(document)?;
        Some(RowFacts::of(&I::row(setting)?, &item, &self.context, &item))
    }

    /// An item's field is labeled with the item's number, and shows its short label where it has one.
    fn field_labels(&self, facts: &RowFacts) -> Option<FieldLabels> {
        let label = named(facts.label, &[(fill::NUMBER, self.number.into())]);
        let shown = facts.short_label.map_or_else(|| label.clone(), str::to_string);
        Some(FieldLabels { full: label, shown })
    }
}

/// A part of the voice of an instrument's or a mixer's sound, by the place it stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::pages::set) struct VoicePartRef {
    pub owner: SoundOwner,
    pub place: VoicePlace,
}

/// A voice part as its type's editor edits it: the owner's sound, the editor, the part's data, and what the part stands
/// on, its engine's part config's part of its type.
struct EditedVoicePart {
    sound: Sound,
    editor: SavedObjectAccess,
    part: Data,
    starts: Data,
}

impl VoicePartRef {
    /// The part's editor and data, as its owner's sound holds them; None where its type is edited by its description.
    fn edited(&self, sound: Option<Sound>) -> Option<EditedVoicePart> {
        let sound = sound?;
        let editor = self.place.editor(&sound)?;
        let part = self.place.data(&sound);
        let starts = match self.place {
            VoicePlace::Part(slot) => sound.synth().part_starts(slot),
            VoicePlace::Item { .. } | VoicePlace::KitVoice { .. } => Data::Null,
        };
        Some(EditedVoicePart { sound, editor, part, starts })
    }

    /// The columns the part's rows show in, as the part stands.
    pub(super) fn columns(&self, document: &Document) -> Vec<ShownColumn> {
        let edited = self.edited(self.owner.sound_in(document));
        edited.map_or_else(Vec::new, |edited| (edited.editor.columns)(&edited.part, &edited.starts))
    }

    /// A line of cells as one field: its label filled with the item's number and the line's place, and the shorter
    /// label its column shows.
    fn line_field(&self, line: CellLine, cells: Vec<Field>) -> Field {
        let label = self.place.label_in(line.label, Some(line));
        let shown = named(line.short_label, &[(fill::TAP, line.place.into())]);
        Field::with_cells(&label, cells).with_label_override(&shown)
    }

    fn facts(&self, document: &Document, key: RowIndex) -> Option<ResolvedRow> {
        let rows = self.columns(document).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.key == key).map(|row| row.facts)
    }

    /// The owner's sound with a value stored through a row of its part, or why the part's object refused it; None
    /// where the owner has no such part.
    fn stored(
        &self,
        sound: Option<Sound>,
        key: RowIndex,
        value: Option<&Data>,
    ) -> Option<Result<Data, Refusal>> {
        let EditedVoicePart { sound, editor, part, starts } = self.edited(sound)?;
        let stored = (editor.store)(&part, &starts, key, &PlainValue::of(value));
        Some(stored.map(|part| self.place.with(&sound, part)))
    }
}

impl SettingsTarget for VoicePartRef {
    type SettingId = RowIndex;

    fn setting_specs(&self) -> &'static [SettingSpec<VoicePartRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: RowIndex) -> Option<Data> {
        self.facts(document, setting)?.own.into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: RowIndex, value: Option<Data>) {
        let owned = self.owner.sound(edited.setlist, edited.song);
        if let Some(Ok(sound)) = self.stored(owned, setting, value.as_ref()) {
            self.owner.store_in(edited, &sound);
        }
    }

    /// Stores a value through the part's setter, or shows why it refused it.
    fn write(&self, app: &mut App, setting: RowIndex, value: Option<Data>) {
        match self.stored(self.owner.sound_in(&app.document), setting, value.as_ref()) {
            Some(Ok(sound)) => match &self.owner {
                SoundOwner::Instrument(name) => {
                    InstrumentRef { name: name.clone() }.write_sound(app, &sound);
                }
                SoundOwner::Mixer(_) => self.write_all(app, vec![(setting, value)]),
            },
            Some(Err(refusal)) => app.refuse(&refusal.into_message()),
            None => {}
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.owner.sound_in(document).is_some()
    }

    fn row_facts(&self, document: &Document, setting: RowIndex) -> Option<RowFacts> {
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

    fn gauge_layout(&self, _facts: &RowFacts) -> Option<GaugeLayout> {
        let is_kit_voice = matches!(self.place, VoicePlace::KitVoice { .. });
        is_kit_voice.then_some(GaugeLayout::InARow(KIT_GAUGE_CELLS))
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

    /// The fields of the Amp a mixer's Character holds open, as its type's object describes them: those of its settings
    /// that act on a mixer, as its type's registry entry lists them.
    pub(in crate::pages::set) fn held_open_fields(app: &App, mixer: MixerPlace) -> Vec<Field> {
        let target =
            VoicePartRef { owner: SoundOwner::Mixer(mixer), place: VoicePlace::Part(spec::AMP) };
        let kind = app.document.song().mixer(mixer).sound().part_type(spec::AMP);
        let held_open = amp::held_open(&kind);
        let context = TargetContext { app, target: &target };
        let rows = target.columns(&app.document).into_iter().flat_map(|column| column.rows);
        let is_held_open = |name: &str| held_open.iter().any(|setting| setting.name() == name);
        let acting = rows.filter(|row| row.facts.setting.is_some_and(is_held_open));
        acting.map(|row| setting_field(row.key, &context)).collect()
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
            let field = wiring.with_reset(Some(reset), setting_field(row.key, context));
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
                    wiring
                        .with_reset(Some(reset), setting_field(next.key, context))
                        .pad_value(width),
                );
            }
            fields.push(context.target.line_field(line, cells));
        }
        fields
    }
}
