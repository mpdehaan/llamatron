// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole sound as an object: its own settings, reached through their declarations, each its own else its
//! part config's else its default; its parts, each its own else the part config's; and the lookups of a part type's description,
//! the words of its settings and the editor of its object.

pub mod block;
pub mod drawn_part;
pub mod glide;
mod kind;
pub mod list_item;
pub mod modulator_slot;
pub(crate) mod offers;
mod part_types;
pub mod picture_request;
mod played;
pub mod settings;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
#[cfg(test)]
mod tests;

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;

use self::block::EFFECT;
pub use self::kind::{SoundPartKind, SynthSoundKind};
use self::list_item::SoundListItem;
use self::part_types::{is_offered, offered_in, part_type_entries};
pub use self::part_types::{offered_types, part_type_setting, sorted_by_name, NOT_A_NAME};
pub(crate) use self::part_types::{order_by_name, PartType};
use self::settings::{
    sound_layout, DISCONNECT_AMP, DISCONNECT_FILTER, ENVELOPES, OSCILLATORS, PARTS, VOICES,
};
use crate::constants::file_format::{SoundWords, MECHADRUM_SOUNDS};
use crate::constants::spec::{self, KIT_VOICES, LFOS};
use crate::effects::plugin::PluginEffectSettings;
use crate::registry::Registered;
use crate::synth::matrix::settings::MatrixRoute;
use crate::synth::oscillators::kit::Kit;
use crate::synth::oscillators::{OscillatorEntry, Polyphony, Suitability};
use crate::synth::{amp, envelopes, filters, modulators, oscillators};
use crate::{effects, Part};

/// The parts of a voice whose types a person chooses, in the Instrument page's order.
pub const VOICE_PARTS: [&str; 6] =
    [spec::OSCILLATORS, spec::AMP, SoundWords::FILTER, spec::ENV1, spec::ENV2, spec::ENV3];

/// The envelopes' parts, in the order a sound's list of envelopes holds them.
pub const ENVELOPE_PARTS: [&str; 3] = [spec::ENV1, spec::ENV2, spec::ENV3];

/// Where a sound's rows stand: the oscillators its track takes, a kit's, one drum's, or any other.
pub struct SoundContext {
    pub track_takes: Suitability,
}

impl SoundContext {
    /// Whether the track takes a type of oscillators.
    fn takes(&self, oscillators: &str) -> bool {
        oscillators::is_taken(oscillators, self.track_takes)
    }
}

/// A built-in synth's sound: its settings and its parts as its data writes them, in the order they were written.
#[derive(Clone, Debug, PartialEq)]
pub struct SynthSound {
    settings: Settings,
}

impl SynthSound {
    /// The sound some data holds, a kit listing fewer voices than its slots filled with each missing slot's starting
    /// voice, a Mod Matrix route naming what it moves by an older word given the word stored now, one that names what no
    /// part of the sound has left out, and each plugin effect with an id of its own.
    pub fn from_data(data: &Data) -> SynthSound {
        let names = <SynthSound as HasLayout<SoundContext>>::names();
        let mut sound = SynthSound { settings: Settings::read(data, names.into_iter()) };
        if SynthSound::short_kit(data).is_some() {
            let voices = Kit::of(&sound.part(spec::OSCILLATORS)).voices_data();
            let mut oscillators =
                sound.own(&OSCILLATORS).unwrap_or_else(|| Data::map_of(Vec::new()));
            oscillators.set(KIT_VOICES, voices);
            sound.put(&OSCILLATORS, Some(oscillators));
        }
        sound.rename_moves();
        sound.drop_unoffered_routes();
        sound.prepare_plugin_effects();
        sound
    }

    /// The sound as its data writes it: what it holds, in the order it was written.
    pub fn to_data(&self) -> Data {
        self.settings.to_data()
    }

    /// How many voices the kit of a sound's data lists, where it lists fewer than its slots.
    pub(super) fn short_kit(data: &Data) -> Option<usize> {
        let oscillators = data.get(spec::OSCILLATORS)?;
        let listed = oscillators.get(KIT_VOICES)?.as_list()?.len();
        (listed < MECHADRUM_SOUNDS.len()).then_some(listed)
    }

    /// The sound it stands on where it leaves a setting out: the whole sound its oscillators' family starts as, read from
    /// the type it holds itself (since that sound is what gives the type where it holds none), playing the Voices the type
    /// plays on where those are the type's own. Built once a type.
    fn starts(&self) -> Option<&'static SynthSound> {
        static STARTS: OnceLock<Vec<(&'static str, SynthSound)>> = OnceLock::new();
        let every = STARTS.get_or_init(|| {
            let starting =
                |entry: &'static OscillatorEntry| (entry.name, SynthSound::starting(entry));
            oscillators::REGISTRY.iter().map(starting).collect()
        });
        let own = self.own(&OSCILLATORS);
        let kind = oscillators::OSCILLATORS_TYPE.value_in(&own.unwrap_or(Data::Null));
        let kind = kind.as_str();
        let of = |name: &str| every.iter().find(|(each, _)| *each == name).map(|(_, sound)| sound);
        of(kind).or_else(|| of(oscillators::first_taken(oscillators::range(kind))))
    }

    /// The sound a type of oscillators stands on: its starting config (the part config of the first type of its family,
    /// with the type's own over it) read as a sound, its envelopes, which the part config writes one by one, as the
    /// sound's list of them.
    fn starting(entry: &OscillatorEntry) -> SynthSound {
        let data = oscillators::starting_config(entry);
        let names = <SynthSound as HasLayout<SoundContext>>::names();
        let mut sound = SynthSound { settings: Settings::read(&data, names.into_iter()) };
        let empty = || Data::Map(Vec::new());
        let envelopes =
            ENVELOPE_PARTS.iter().map(|part| data.get(part).cloned().unwrap_or_else(empty));
        sound.put(&ENVELOPES, Some(Data::List(envelopes.collect())));
        sound
    }

    /// A part as the sound it stands on holds it; an empty one where that holds none.
    fn part_config_part(&self, part: &str) -> Data {
        let starting = self.starts().and_then(|starts| starts.own_part(part));
        starting.unwrap_or_else(|| Data::Map(Vec::new()))
    }

    /// The declaration of one of its parts or lists, by its word.
    fn part_setting(word: &str) -> Option<&'static Setting<SoundPartKind>> {
        PARTS.iter().copied().find(|part| part.name() == word)
    }

    /// A part as the sound holds it: its own, else its part config's.
    pub fn part(&self, part: &str) -> Data {
        self.own_part(part).unwrap_or_else(|| self.part_config_part(part))
    }

    /// A part as the sound itself holds it; None where it leaves the part out.
    fn own_part(&self, part: &str) -> Option<Data> {
        match ENVELOPE_PARTS.iter().position(|each| *each == part) {
            Some(place) => {
                self.own(&ENVELOPES).and_then(|list| list.as_list()?.get(place).cloned())
            }
            None => SynthSound::part_setting(part).and_then(|setting| self.own(setting)),
        }
    }

    /// The type of a part, nothing where it names none.
    pub fn part_type(&self, part: &str) -> String {
        self.part(part).get(spec::TYPE).and_then(Data::as_str).unwrap_or("").to_string()
    }

    /// What a part stands on: its part config's part, where that is of the part's type; nothing otherwise.
    pub fn part_starts(&self, part: &str) -> Data {
        let part_config = self.part_config_part(part);
        let kind = part_config.get(spec::TYPE).and_then(Data::as_str);
        if kind != Some(self.part_type(part).as_str()) {
            return Data::Null;
        }
        part_config
    }

    /// Replaces a part whole.
    pub fn set_part(&mut self, part: &str, value: Data) {
        if ENVELOPE_PARTS.contains(&part) {
            let envelopes = ENVELOPE_PARTS
                .iter()
                .map(|each| if *each == part { value.clone() } else { self.part(each) })
                .collect();
            self.put(&ENVELOPES, Some(Data::List(envelopes)));
        } else if let Some(setting) = SynthSound::part_setting(part) {
            self.put(setting, Some(value));
        }
    }

    /// A part as it starts on a type: its part config's part where that is the type, else the type alone.
    pub fn starting_part(&self, part: &str, kind: &str) -> Data {
        let part_config = self.part_config_part(part);
        if part_config.get(spec::TYPE).and_then(Data::as_str) == Some(kind) {
            return part_config;
        }
        Data::map_of(vec![(spec::TYPE, Data::text(kind))])
    }

    /// The type its part config starts a part on; where the part config starts it on none its picker offers, the first the
    /// picker offers.
    pub(super) fn starting_type(&self, part: &str) -> String {
        let part_config = self.part_config_part(part);
        let offered = part_config
            .get(spec::TYPE)
            .and_then(Data::as_str)
            .filter(|kind| is_offered(self, part, kind));
        let first = || offered_in(self, part).into_iter().next().map(|(kind, _)| kind);
        offered.or_else(first).unwrap_or_default().to_string()
    }

    /// Whether a part plays as it starts, so that starting it again leaves what it plays as it is.
    pub(super) fn is_part_as_it_starts(&self, part: &str) -> bool {
        let kind = self.starting_type(part);
        kind.is_empty() || self.part(part) == self.starting_part(part, &kind)
    }

    /// Starts a part again on the type its engine starts it on, leaving it out where it then plays as left out; the
    /// oscillators stay written, since their type gives the sound the part config it stands on, and a part its engine
    /// starts on no type stays as it is.
    pub(super) fn start_part_again(&mut self, part: &str) {
        let kind = self.starting_type(part);
        if kind.is_empty() {
            return;
        }
        self.set_part_type(part, &kind);
        if ENVELOPE_PARTS.contains(&part) {
            let as_part_config =
                ENVELOPE_PARTS.iter().all(|each| self.part(each) == self.part_config_part(each));
            if as_part_config {
                self.unset(&ENVELOPES);
            }
        } else if let Some(setting) =
            SynthSound::part_setting(part).filter(|_| part != spec::OSCILLATORS)
        {
            if self.part(part) == self.part_config_part(part) {
                self.unset(setting);
            }
        }
    }

    /// The parts of its voice whose types their pickers offer.
    fn parts_offered(&self) -> Vec<&'static str> {
        let offered = |part: &&str| is_offered(self, part, &self.part_type(part));
        VOICE_PARTS.into_iter().filter(offered).collect()
    }

    /// Swaps a part for a type, started again; a new type of oscillators plays its own Voices, a connection switched on
    /// by hand that the new type switches off is taken out, so that the type switches it off, and a part whose type the
    /// new one takes off its picker, as a synth's oscillators take Env 1's off, starts again on its own starting type;
    /// and the Mod Matrix routes that name what the sound no longer has leave it.
    pub fn set_part_type(&mut self, part: &str, kind: &str) {
        let offered = self.parts_offered();
        self.set_part(part, self.starting_part(part, kind));
        if part == spec::OSCILLATORS {
            self.unset(&VOICES);
        }
        for connection in [&DISCONNECT_FILTER, &DISCONNECT_AMP] {
            if self.own(connection) == Some(false) && self.part_unhooks(part, connection) {
                self.unset(connection);
            }
        }
        for other in offered.into_iter().filter(|other| *other != part) {
            if !is_offered(self, other, &self.part_type(other)) {
                self.set_part_type(other, &self.starting_type(other));
            }
        }
        self.drop_unoffered_routes();
    }

    /// Whether it plays one note at a time: a one-voice type of oscillators, or a type of voices set to one.
    pub(crate) fn plays_one_note(&self) -> bool {
        match oscillators::plays(&self.part_type(spec::OSCILLATORS)) {
            Polyphony::OneVoice => true,
            Polyphony::Voices(_) => self.get(&VOICES) <= 1,
            Polyphony::Keys | Polyphony::Lanes(_) | Polyphony::Hits | Polyphony::Kit => false,
        }
    }

    /// Whether it plays voices, more than one at a time, which share a filter or have one each.
    pub(crate) fn plays_chords(&self) -> bool {
        let plays = oscillators::plays(&self.part_type(spec::OSCILLATORS));
        plays.has_voices() && !self.plays_one_note()
    }

    /// Whether its notes have envelopes, whatever its data holds in their places: a kit's hits have none.
    pub fn has_envelopes(&self) -> bool {
        oscillators::plays(&self.part_type(spec::OSCILLATORS)).has_envelopes()
    }

    /// Whether its oscillators' type plays as many voices as its Voices says.
    pub(crate) fn has_voices(&self) -> bool {
        matches!(oscillators::plays(&self.part_type(spec::OSCILLATORS)), Polyphony::Voices(_))
    }

    /// The most voices its oscillators' type plays at once; one for a type with no Voices.
    pub(crate) fn most_voices(&self) -> i64 {
        match oscillators::plays(&self.part_type(spec::OSCILLATORS)) {
            Polyphony::Voices(most) => most,
            Polyphony::OneVoice
            | Polyphony::Keys
            | Polyphony::Lanes(_)
            | Polyphony::Hits
            | Polyphony::Kit => 1,
        }
    }

    /// Whether its notes may glide: its oscillators' type offers Glide, and it plays one note at a time, the only time
    /// a note slides.
    pub(crate) fn glides_offered(&self) -> bool {
        oscillators::offers_glide(&self.part_type(spec::OSCILLATORS)) && self.plays_one_note()
    }

    /// Whether its notes always slide its sounding voice to their pitch, at a glide time shown as Pitch glide.
    pub(crate) fn has_pitch_glide(&self) -> bool {
        oscillators::glide_support(&self.part_type(spec::OSCILLATORS))
            == oscillators::GlideSupport::PitchGlide
    }

    /// Whether Env 2 reaches a filter it may be switched off from: it is on, and the filter does not take it apart.
    pub(crate) fn reaches_filter(&self) -> bool {
        let filter_unhooks = self.part_unhooks(SoundWords::FILTER, &DISCONNECT_FILTER);
        self.part_type(spec::ENV2) != spec::NONE && !filter_unhooks
    }

    /// The row of one of its own settings or of a part's type, for its page.
    pub fn row(setting: SettingId) -> Option<ObjectSetting<SynthSound, SoundContext>> {
        let own = <SynthSound as HasLayout<SoundContext>>::layout().into_setting(setting);
        own.or_else(|| ObjectLayout::filed(part_type_entries()).into_setting(setting))
    }

    /// Whether one of the voice's connections, such as To Filter's, is off: as set by hand, else as a type standing in
    /// its place switches it off, as the Organ does To Amp.
    pub(crate) fn connection_off(&self, connection: &Setting<FlagKind>) -> bool {
        let unhooked = || VOICE_PARTS.iter().any(|part| self.part_unhooks(part, connection));
        self.own(connection).unwrap_or_else(unhooked)
    }

    /// Whether a part's type switches a connection off.
    pub(crate) fn part_unhooks(&self, part: &str, connection: &Setting<FlagKind>) -> bool {
        let unhooks = |described: &Part| described.unhooks.contains(&connection.id());
        component(part, &self.part_type(part))
            .and_then(|component| component.part())
            .is_some_and(unhooks)
    }

    /// The items of one of its lists, as it holds them or its part config gives them.
    pub fn items(&self, list: &str) -> Vec<Data> {
        let items = SynthSound::part_setting(list).map_or(Data::Null, |setting| self.get(setting));
        items.as_list().map(<[Data]>::to_vec).unwrap_or_default()
    }

    /// An item of one of its lists, by its number from 1, as the sound holds it: an empty mapping for one it does not
    /// hold.
    pub fn item(&self, list: &str, number: usize) -> Data {
        let held = number.checked_sub(1).and_then(|place| self.items(list).get(place).cloned());
        held.unwrap_or_else(|| Data::Map(Vec::new()))
    }

    /// Whether one of its effect blocks is a plugin effect, whose saved state a set read from a file stores in shared
    /// blocks once its sound is stored as read (3957 A).
    pub fn has_plugin_effect(&self) -> bool {
        let blocks = self.items(spec::EFFECTS);
        blocks.iter().any(|block| PluginEffectSettings::of_block(block).is_some())
    }

    /// Each plugin effect with an id of its own, and its saved state, as a file's base64 text gives it, read once into
    /// one block each, which every copy of the set then shares (3957 A); nothing where it has no plugin effect.
    fn prepare_plugin_effects(&mut self) {
        if !self.has_plugin_effect() {
            return;
        }
        let blocks = self.items(spec::EFFECTS);
        let shared = |block: &Data| match PluginEffectSettings::of_block(block) {
            Some(effect) => effect.into_shared_state().into_block(block),
            None => block.clone(),
        };
        let mut blocks: Vec<Data> = blocks.iter().map(shared).collect();
        PluginEffectSettings::give_ids(&mut blocks);
        self.set_items(spec::EFFECTS, blocks);
    }

    /// Replaces the items of one of its lists, those after the last that holds anything left out.
    fn set_items(&mut self, list: &str, mut items: Vec<Data>) {
        while items.last().is_some_and(|item| item.as_map().is_none_or(<[_]>::is_empty)) {
            items.pop();
        }
        self.set_part(list, Data::List(items));
    }

    /// The object of an item of one of its lists, such as its second effect block, by its number from 1: an empty one
    /// where it holds none.
    pub fn list_item<I: SoundListItem>(&self, number: usize) -> I {
        I::of_item(&self.item(I::LIST, number))
    }

    /// Two effect blocks swapped, by their numbers from 1, each with its effect and settings, every Mod Matrix route
    /// reading or moving either following its effect; the blocks after the last that holds anything left out.
    pub fn swap_effect_blocks(&mut self, one: usize, other: usize) {
        let mut blocks = self.items(spec::EFFECTS);
        blocks.resize(blocks.len().max(one).max(other), Data::Map(Vec::new()));
        blocks.swap(one - 1, other - 1);
        self.set_items(spec::EFFECTS, blocks);
        let routes = self.items(spec::MATRIX);
        if routes.is_empty() {
            return;
        }
        let swapped =
            |route: &Data| MatrixRoute::of_item(route).with_blocks_swapped(one, other).item_data();
        self.set_part(spec::MATRIX, Data::List(routes.iter().map(swapped).collect()));
    }
}

impl HasSettings for SynthSound {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// What plays: its own value, else that of the sound it stands on, else the key's default.
    fn get<K: ValueKind>(&self, setting: &Setting<K>) -> K::Value {
        let start = || self.starts()?.own(setting);
        self.own(setting).or_else(start).unwrap_or_else(|| setting.default_value())
    }
}

impl HasLayout<SoundContext> for SynthSound {
    fn of(settings: Settings) -> SynthSound {
        SynthSound { settings }
    }

    fn layout() -> ObjectLayout<SynthSound, SoundContext> {
        sound_layout()
    }
}

/// Every component a slot of the sound may hold, from the slot's kind's registry; none for a word that names no slot.
pub(crate) fn components(slot: &str) -> Box<dyn Iterator<Item = &'static dyn Registered>> {
    fn of<Kind: Registered>(
        entries: &'static [Kind],
    ) -> Box<dyn Iterator<Item = &'static dyn Registered>> {
        Box::new(entries.iter().map(|entry| -> &'static dyn Registered { entry }))
    }
    match slot {
        spec::OSCILLATORS => of(oscillators::REGISTRY),
        SoundWords::FILTER => of(filters::REGISTRY),
        spec::AMP => of(amp::REGISTRY),
        LFOS => of(modulators::REGISTRY),
        spec::EFFECTS => of(effects::REGISTRY),
        spec::ENV1 | spec::ENV2 | spec::ENV3 => of(envelopes::REGISTRY),
        _ => Box::new(std::iter::empty()),
    }
}

/// The component of a type a slot of the sound holds; None for a type the slot's registry does not hold.
pub(crate) fn component(slot: &str, kind: &str) -> Option<&'static dyn Registered> {
    components(slot).find(|component| component.name() == kind)
}

/// The component a slot of the sound holds, by its part's data: of the type the data names, else the one its kind plays
/// where it names none.
fn component_in(slot: &str, part: &Data) -> Option<&'static dyn Registered> {
    let kind = match slot {
        spec::OSCILLATORS => oscillators::OSCILLATORS_TYPE.value_in(part),
        SoundWords::FILTER => filters::FILTER_TYPE.value_in(part),
        spec::AMP => amp::AMP_TYPE.value_in(part),
        LFOS => modulators::MODULATOR_TYPE.value_in(part),
        spec::EFFECTS => EFFECT.value_in(part),
        _ => envelopes::ENVELOPE_TYPE.value_in(part),
    };
    component(slot, &kind)
}

/// The editor of the object of a type a slot of the sound holds, for the page and for how the sound plays it; None
/// where the type is no object of its own.
pub fn editor(slot: &str, kind: &str) -> Option<SavedObjectAccess> {
    component(slot, kind)?.editor()
}
