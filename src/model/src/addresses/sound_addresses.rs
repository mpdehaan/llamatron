// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a built-in sound, an instrument's or a mixer's, by where they stand: the sound's own settings, an item of
//! one of its lists (an effect block, a Modulators slot, a Mod Matrix route) and a part of its voice as the settings its
//! type's object describes; how each row is read and labeled, and a value stored through it back into its owner's
//! sound, a kit's voice renamed among them.

use std::fmt;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::{
    RowIndex, SavedObject as _, SavedObjectAccess, VisibleColumn,
};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::row::CellLine;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::{named, synths, TemplateValue};
use llamatron_synthesis::constants::spec::{EFFECTS, KIT_VOICES, LFOS, OSCILLATORS};
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::synth::oscillators::kit::{Kit, KitVoiceSettings};
use llamatron_synthesis::synth::oscillators::{self, Polyphony};
use llamatron_synthesis::synth::sound::block::{EffectBlock, EFFECT};
use llamatron_synthesis::synth::sound::list_item::SoundListItem;
use llamatron_synthesis::synth::sound::modulator_slot::{ModulatorSlot, MODULATOR};
use llamatron_synthesis::synth::sound::{self, SoundContext, SynthSound, VOICE_PARTS};
use llamatron_synthesis::synth::text::MSG_PART_NAMES;

use crate::addresses::addressed::{FieldLabels, SettingRows, SharedRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_resets::{ResetTarget, SoundReset};
use crate::commands::dialog::Answer;
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::objects::instrument::sound::Sound;
use crate::objects::instrument::SOUND;
use crate::objects::setlist::shown::named_in;
use crate::objects::setlist::Setlist;
use crate::objects::track_type::TrackType;

/// A part's setting labeled by its part.
pub fn part_label(part: &str, setting: &str) -> String {
    named(
        synths::MSG_PART_SETTING_LABEL,
        &[
            (fill::PART, named_in(MSG_PART_NAMES, part).as_str().into()),
            (fill::SETTING, setting.into()),
        ],
    )
}

/// The kit a sound plays in place of its oscillators, as the sound holds it or its engine starts it on.
pub fn kit_of(sound: &Sound) -> Kit {
    Kit::of(&sound.part(OSCILLATORS))
}

/// Whether the sound plays a kit in place of its oscillators.
pub fn plays_a_kit(sound: &Sound) -> bool {
    oscillators::plays_of(&sound.part(OSCILLATORS)) == Polyphony::Kit
}

/// What a kit's voice is called, by its number from 1: its own name, else its slot's; none where the sound plays no kit.
pub fn voice_name(sound: &Sound, number: usize) -> Option<String> {
    let voices = plays_a_kit(sound).then(|| kit_of(sound).voices())?;
    voices.item(number).map(|voice| voice.name.clone())
}

/// Where a part of the voice stands: in a slot of its own, such as the filter; as an item of one of the sound's
/// lists, such as the third Modulators slot, by its number from 1; or as a voice of a kit in the oscillators' place,
/// by its number from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePlace {
    Part(&'static str),
    Item { list: &'static str, number: usize },
    KitVoice { number: usize },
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
    pub fn editor(self, sound: &Sound) -> Option<SavedObjectAccess> {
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

    /// A setting's full label in this place: after its part's name, or filled with its item's number and, for a row in
    /// a line of cells, the line's place.
    pub fn label_in(self, label: &str, line: Option<CellLine>) -> String {
        let number = match self {
            VoicePlace::Part(part) => return part_label(part, label),
            VoicePlace::Item { number, .. } | VoicePlace::KitVoice { number } => number,
        };
        let mut fills = vec![(fill::NUMBER, number.into())];
        fills.extend(line_fill(line));
        named(label, &fills)
    }
}

/// What a label of a row in a line of cells is filled with: the line's place, such as a tap's number.
fn line_fill(line: Option<CellLine>) -> Option<(&'static str, TemplateValue)> {
    line.map(|line| (fill::TAP, line.place.into()))
}

/// Whose sound a voice part is of: an instrument, by its key, or one of the current song's mixers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoundOwner {
    Instrument(String),
    Mixer(MixerPlace),
}

impl SoundOwner {
    /// The owner's sound in a set, a mixer's being of the song of a name.
    fn sound(&self, setlist: &Setlist, song: &str) -> Option<Sound> {
        match self {
            SoundOwner::Instrument(name) => Some(Sound::of(setlist.instrument(name)?)),
            SoundOwner::Mixer(place) => {
                Some(Sound::of_synth(setlist.song(song)?.mixer(*place).sound()))
            }
        }
    }

    pub fn sound_in(&self, scope: ReadScope<'_>) -> Option<Sound> {
        self.sound(scope.setlist(), scope.song_name())
    }

    /// Stores a sound changed through its parts' setters as the owner's, or says why the owner refused it.
    pub fn store_in(&self, edited: &mut EditScope<'_>, sound: &Data) -> Result<(), String> {
        let sound = SynthSound::from_data(sound);
        match self {
            SoundOwner::Instrument(name) => edited
                .setlist
                .change_instrument(name, |instrument| instrument.set(&SOUND, Some(sound))),
            SoundOwner::Mixer(place) => {
                if let Some(song) = edited.song() {
                    song.set_mixer(*place, &song.mixer(*place).with_sound(&sound));
                }
                Ok(())
            }
        }
    }

    /// Stores the sound a change of the owner's makes in the set being edited; the change's or the owner's refusal is
    /// given back, and nothing changes.
    pub fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(Sound) -> Option<Result<Data, ValueError>>,
    ) -> Result<(), String> {
        let Some(sound) = self.sound(edited.setlist, &edited.song) else { return Ok(()) };
        match change(sound) {
            Some(Ok(changed)) => self.store_in(edited, &changed),
            Some(Err(refusal)) => Err(refusal.into_message()),
            None => Ok(()),
        }
    }
}

/// A kit's voice renamed from its name's field, the name typed given as the answer: as typed, or back to its slot's name
/// where nothing is typed; the cursor on its name following it.
pub static RENAME_VOICE: Operation = Operation::on_cell(rename_voice);

/// The owner's kit's voice, by its number from 1, renamed as typed, or given back its slot's name where nothing is
/// typed; refused, nothing changed, where the owner refuses it.
fn rename_voice(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Target::Voice { owner, number }, Some(Answer::Text(typed))) =
        (&request.target, request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    let name = Some(typed.trim()).filter(|name| !name.is_empty()).map(str::to_string);
    let renamed = owner.change_in(scope, |sound| {
        let mut kit = kit_of(&sound);
        kit.rename_voice(*number, name);
        Some(Ok(sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data())))
    });
    renamed.map_err(Refused::said)?;
    Ok(Outcome::at(FocusAfter::Voice(*number)))
}

/// An instrument's built-in sound, by the instrument's key, on a kind of track: the sound's own settings, such as each
/// part's type, Voices and Volume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundRef {
    instrument: String,
    track: TrackType,
}

impl SoundRef {
    /// The sound of an instrument by its key, on its track; None where the set holds no such instrument.
    pub fn of(scope: ReadScope<'_>, instrument: &str) -> Option<SoundRef> {
        let setlist = scope.setlist();
        setlist.instrument(instrument)?;
        let around = setlist.instrument_context(instrument);
        let track = around.map_or(TrackType::Normal, |around| around.song.track_type(around.track));
        Some(SoundRef { instrument: instrument.to_string(), track })
    }

    pub fn owner(&self) -> SoundOwner {
        SoundOwner::Instrument(self.instrument.clone())
    }

    /// The instrument's sound, its starting one where it holds none.
    fn sound(&self, setlist: &Setlist) -> Option<SynthSound> {
        setlist.instrument(&self.instrument).map(|instrument| Sound::of(instrument).synth().clone())
    }

    /// Where the sound's rows stand: the oscillators its track takes.
    fn context(&self) -> SoundContext {
        SoundContext { track_takes: self.track.takes() }
    }

    pub fn stored_value(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<Data> {
        let sound = self.sound(scope.setlist())?;
        SynthSound::row(setting)?.value().own(&sound).into_data()
    }

    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        scope.setlist().instrument(&self.instrument).is_some()
    }

    pub fn row_facts(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        let row = SynthSound::row(setting)?;
        let sound = self.sound(scope.setlist())?;
        Some(ResolvedRow::of(&row, &sound, &self.context(), &sound))
    }

    /// Stores a value through the sound's row in the set being edited, or says why it refused it.
    pub fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<&Data>,
    ) -> Result<(), String> {
        let Some(row) = SynthSound::row(setting) else { return Ok(()) };
        self.owner().change_in(edited, |sound| {
            let mut changed = sound.synth().clone();
            let stored = row.value().store(&mut changed, &PlainValue::of(value));
            Some(stored.map(|()| changed.to_data()))
        })
    }
}

impl SettingRows for SoundRef {
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.row_facts(scope, setting)
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        self.change_in(edited, setting, value.as_ref()).map_err(Refused::said)
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn address(&self) -> RowsAddress {
        RowsAddress::Sound(self.clone())
    }

    /// A part's type is labeled by its part, and its column shows its label; any other setting as every row is.
    fn labels(&self, facts: &ResolvedRow) -> FieldLabels {
        let part = facts.number.and_then(|number| VOICE_PARTS.get(number.checked_sub(1)?));
        let full =
            part.map_or_else(|| facts.label.to_string(), |part| part_label(part, facts.label));
        let shown = match part {
            Some(_) => facts.label,
            None => facts.short_label.unwrap_or(facts.label),
        };
        FieldLabels { full, shown: shown.to_string() }
    }

    fn sound_reset(&self, setting: SettingId) -> Option<SoundReset> {
        let target = ResetTarget::of_sound(setting)?;
        Some(SoundReset { owner: self.owner(), target })
    }
}

/// An item of one of an instrument's or a mixer's sound's lists, such as an effect block or a Mod Matrix route, by its
/// number from 1, as its object's rows edit it.
pub struct SoundItemRef<I: SoundListItem> {
    owner: SoundOwner,
    number: usize,
    /// Where the item's rows stand in the sound the page draws, worked out once for all its fields.
    context: Arc<I::Context>,
}

impl<I: SoundListItem> Clone for SoundItemRef<I> {
    fn clone(&self) -> SoundItemRef<I> {
        let context = Arc::clone(&self.context);
        SoundItemRef { owner: self.owner.clone(), number: self.number, context }
    }
}

impl<I: SoundListItem> SoundItemRef<I> {
    /// An item of a sound its owner holds.
    pub fn new(owner: SoundOwner, number: usize, sound: &Sound) -> SoundItemRef<I> {
        SoundItemRef::from_context(owner, number, Arc::new(I::context(sound.synth())))
    }

    /// An item of a sound its owner holds, where its rows stand already worked out, shared by the sound's other items.
    pub fn from_context(
        owner: SoundOwner,
        number: usize,
        context: Arc<I::Context>,
    ) -> SoundItemRef<I> {
        SoundItemRef { owner, number, context }
    }

    pub fn owner(&self) -> &SoundOwner {
        &self.owner
    }

    /// The item's object, as its owner's sound holds it.
    fn item(&self, scope: ReadScope<'_>) -> Option<I> {
        Some(self.owner.sound_in(scope)?.synth().list_item(self.number))
    }

    pub fn stored_value(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<Data> {
        I::row(setting)?.value().own(&self.item(scope)?).into_data()
    }

    pub fn row_facts(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.rows_facts(scope, &[setting]).pop().flatten()
    }

    /// The facts of several of the item's rows, in order, the item read once for them all.
    fn rows_facts(&self, scope: ReadScope<'_>, settings: &[SettingId]) -> Vec<Option<ResolvedRow>> {
        let item = self.item(scope);
        let facts = |setting: &SettingId| {
            let item = item.as_ref()?;
            Some(ResolvedRow::of(&I::row(*setting)?, item, &self.context, item))
        };
        settings.iter().map(facts).collect()
    }

    /// Stores a value through the item's row in the set being edited, or says why it refused it; an item left as it was
    /// is not written, so that the sound gains no empty item before it.
    pub fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<&Data>,
    ) -> Result<(), String> {
        let Some(row) = I::row(setting) else { return Ok(()) };
        self.owner.change_in(edited, |sound| {
            let held: I = sound.synth().list_item(self.number);
            let mut item = held.clone();
            let stored = row.value().store(&mut item, &PlainValue::of(value));
            let changed = stored.map(|()| sound.with_item(I::LIST, self.number, item.item_data()));
            (changed.is_err() || item != held).then_some(changed)
        })
    }
}

impl<I: SoundListItem> fmt::Debug for SoundItemRef<I> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&(I::LIST, self.number, &self.owner), out)
    }
}

impl<I> SettingRows for SoundItemRef<I>
where
    I: SoundListItem + Clone + Send + Sync + 'static,
    I::Context: Send + Sync,
{
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.row_facts(scope, setting)
    }

    fn rows(&self, scope: ReadScope<'_>, settings: &[SettingId]) -> Vec<Option<ResolvedRow>> {
        self.rows_facts(scope, settings)
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        self.change_in(edited, setting, value.as_ref()).map_err(Refused::said)
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn address(&self) -> RowsAddress {
        RowsAddress::SoundItem { owner: self.owner.clone(), list: I::LIST, number: self.number }
    }

    /// An item's field is labeled with the item's number and shows its short label where it has one.
    fn labels(&self, facts: &ResolvedRow) -> FieldLabels {
        let label = named(facts.label, &[(fill::NUMBER, self.number.into())]);
        let shown = facts.short_label.map_or_else(|| label.clone(), str::to_string);
        FieldLabels { full: label, shown }
    }

    fn sound_reset(&self, _setting: SettingId) -> Option<SoundReset> {
        let target = ResetTarget::Slot(I::LIST, self.number);
        Some(SoundReset { owner: self.owner.clone(), target })
    }
}

/// A part of the voice of an instrument's or a mixer's sound, by the place it stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoicePartRef {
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
    pub fn columns(&self, scope: ReadScope<'_>) -> Vec<VisibleColumn> {
        let edited = self.edited(self.owner.sound_in(scope));
        edited.map_or_else(Vec::new, |edited| (edited.editor.columns)(&edited.part, &edited.starts))
    }

    /// The most lines any column of the part takes, its heading counted, as the part stands and with each choice it
    /// shows changed alone to each of its values, so that a column whose rows come and go with a choice keeps the
    /// room of the most it shows and nothing on its tab moves as the choice changes (3513 A).
    pub fn most_lines(&self, scope: ReadScope<'_>) -> usize {
        let Some(edited) = self.edited(self.owner.sound_in(scope)) else { return 0 };
        let columns = |part: &Data| (edited.editor.columns)(part, &edited.starts);
        let shown = columns(&edited.part);
        let choices = shown.iter().flat_map(|column| &column.rows).flat_map(|row| {
            let values = row.facts.choices.iter().flatten();
            values.map(|choice| (row.key, choice.value.clone()))
        });
        let changed: Vec<Data> = choices
            .filter_map(|(key, value)| {
                (edited.editor.store)(&edited.part, &edited.starts, key, &value).ok()
            })
            .collect();
        let lines = |columns: Vec<VisibleColumn>| {
            let shown = columns.into_iter().filter(|column| !column.rows.is_empty());
            shown.map(|column| usize::from(column.heading.is_some()) + column.rows.len()).max()
        };
        let states = std::iter::once(shown).chain(changed.iter().map(columns));
        states.filter_map(lines).max().unwrap_or(0)
    }

    pub fn row_facts(&self, scope: ReadScope<'_>, key: RowIndex) -> Option<ResolvedRow> {
        let rows = self.columns(scope).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.key == key).map(|row| row.facts)
    }

    /// The place among the part's rows of the row of a setting, as the part stands.
    fn key(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<RowIndex> {
        let rows = self.columns(scope).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.id == setting).map(|row| row.key)
    }

    pub fn stored_value(&self, scope: ReadScope<'_>, key: RowIndex) -> Option<Data> {
        self.row_facts(scope, key)?.own.into_data()
    }

    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        self.owner.sound_in(scope).is_some()
    }

    /// Stores a value through a row of the part in the set being edited, or says why the part's object refused it.
    pub fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        key: RowIndex,
        value: Option<&Data>,
    ) -> Result<(), String> {
        self.owner.change_in(edited, |sound| {
            let EditedVoicePart { sound, editor, part, starts } = self.edited(Some(sound))?;
            let stored = (editor.store)(&part, &starts, key, &PlainValue::of(value));
            Some(stored.map(|part| self.place.with(&sound, part)))
        })
    }
}

impl SettingRows for VoicePartRef {
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.rows(scope, &[setting]).pop().flatten()
    }

    /// Every row of the part is worked out together, so the part's columns are worked out once for them all.
    fn rows(&self, scope: ReadScope<'_>, settings: &[SettingId]) -> Vec<Option<ResolvedRow>> {
        let columns = self.columns(scope);
        let every = columns.iter().flat_map(|column| &column.rows);
        let facts =
            |setting: &SettingId| Some(every.clone().find(|row| row.id == *setting)?.facts.clone());
        settings.iter().map(facts).collect()
    }

    /// A field is labeled by its part, or by its item's number where it is one of several, and its column shows its
    /// short label, filled with its line's place where it is in a line of cells.
    fn labels(&self, facts: &ResolvedRow) -> FieldLabels {
        let full = match facts.number {
            Some(number) => named(facts.label, &[(fill::NUMBER, number.into())]),
            None => self.place.label_in(facts.label, facts.line),
        };
        let shown = facts.short_label.unwrap_or(facts.label);
        let shown = match line_fill(facts.line) {
            Some(place) => named(shown, &[place]),
            None => shown.to_string(),
        };
        FieldLabels { full, shown }
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        let key = edited.read_scope().and_then(|scope| self.key(scope, setting));
        let Some(key) = key else { return Ok(()) };
        self.change_in(edited, key, value.as_ref()).map_err(Refused::said)
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn address(&self) -> RowsAddress {
        RowsAddress::VoicePart(self.clone())
    }

    fn sound_reset(&self, _setting: SettingId) -> Option<SoundReset> {
        let target = ResetTarget::of_place(self.place);
        Some(SoundReset { owner: self.owner.clone(), target })
    }
}
