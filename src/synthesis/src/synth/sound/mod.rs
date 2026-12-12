// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole sound as an object: its own settings, reached through their declarations, each its own else its
//! part config's else its default; its parts, each its own else the part config's; and the lookups of a part type's description,
//! the words of its settings and the editor of its object.

pub mod block;
mod kind;
pub mod list_item;
pub mod modulator_slot;
mod part_types;
mod played;
pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;

pub use self::kind::{SoundPartKind, SynthSoundKind};
use self::list_item::SoundListItem;
pub(crate) use self::part_types::order_by_name;
use self::part_types::{is_offered, offered_in, part_type_entries};
pub use self::part_types::{offered_types, part_type_setting, sorted_by_name, NOT_A_NAME};
use self::settings::{
    sound_layout, DISCONNECT_AMP, DISCONNECT_FILTER, ENVELOPES, OSCILLATORS, PARTS, VOICES,
};
use crate::constants::file_format::{SoundWords, MECHADRUM_SOUNDS};
use crate::constants::spec::{self, KIT_VOICES, LFOS};
use crate::synth::oscillators::kit::Kit;
use crate::synth::oscillators::{Polyphony, Suitability};
use crate::synth::{amp, envelopes, filters, modulators, oscillators};
use crate::{effects, registry, Part, PartConfig};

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
    /// voice.
    pub fn from_data(data: &Data) -> SynthSound {
        let names = <SynthSound as HasLayout<SoundContext>>::names();
        let mut sound = SynthSound { settings: Settings::read(data, names.into_iter()) };
        if SynthSound::short_kit(data).is_some() {
            let voices = Kit::of(&sound.part(spec::OSCILLATORS)).voices_data();
            // A kit's voices filled out to its slots are voices the oscillators take, as they took those listed.
            let _ = sound.change(&OSCILLATORS, |mut oscillators| {
                oscillators.set(KIT_VOICES, voices);
                oscillators
            });
        }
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

    /// The whole sound it starts as: the part config of the first type of its oscillators' family, read from the type it holds
    /// itself, since the part config is what gives the type where it holds none.
    fn part_config(&self) -> Option<PartConfig> {
        let own = self.own(&OSCILLATORS);
        let kind = own.as_ref().and_then(|oscillators| oscillators.get(spec::TYPE));
        let family = oscillators::range(kind.and_then(Data::as_str).unwrap_or(spec::BASIC));
        oscillators::part_config(oscillators::first_taken(family)).copied()
    }

    /// What its part config holds under a word.
    fn in_part_config(&self, name: &str) -> Option<Data> {
        self.part_config()?.get(name).map(PartConfig::to_data)
    }

    /// What plays where the sound leaves a setting out: its part config's, the Voices its oscillators' type plays on before
    /// it.
    fn start_of(&self, name: &str) -> Option<Data> {
        let voices = (name == VOICES.name()).then(|| self.oscillators_voices()).flatten();
        voices.or_else(|| self.in_part_config(name))
    }

    /// The Voices its oscillators' type plays on, its own or its own part config's.
    fn oscillators_voices(&self) -> Option<Data> {
        let kind = self.part_type(spec::OSCILLATORS);
        let own = oscillators::voices(&kind).map(Data::whole);
        own.or_else(|| {
            oscillators::part_config(&kind)
                .and_then(|part_config| part_config.get(spec::VOICES))
                .map(PartConfig::to_data)
        })
    }

    /// A part as its part config holds it; an empty one where the part config holds none.
    fn part_config_part(&self, part: &str) -> Data {
        self.in_part_config(part).unwrap_or_else(|| Data::Map(Vec::new()))
    }

    /// The declaration of one of its parts or lists, by its word.
    fn part_setting(word: &str) -> Option<&'static SettingDeclaration<SoundPartKind>> {
        PARTS.iter().copied().find(|part| part.name() == word)
    }

    /// A part as the sound holds it: its own, else its part config's.
    pub fn part(&self, part: &str) -> Data {
        let own = match ENVELOPE_PARTS.iter().position(|each| *each == part) {
            Some(place) => {
                self.own(&ENVELOPES).and_then(|list| list.as_list()?.get(place).cloned())
            }
            None => SynthSound::part_setting(part).and_then(|setting| self.own(setting)),
        };
        own.unwrap_or_else(|| self.part_config_part(part))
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

    /// One of a part's settings: its own, else its part config's where the type is the part config's; nothing where both leave it
    /// out, for its type's object to play its default.
    pub fn part_value(&self, part: &str, name: &str) -> Data {
        let held = self.part(part).get(name).cloned();
        held.or_else(|| self.part_starts(part).get(name).cloned()).unwrap_or(Data::Null)
    }

    /// Replaces a part whole.
    pub fn set_part(&mut self, part: &str, value: Data) {
        if ENVELOPE_PARTS.contains(&part) {
            let envelopes = ENVELOPE_PARTS
                .iter()
                .map(|each| if *each == part { value.clone() } else { self.part(each) })
                .collect();
            // A list of envelopes is taken whole.
            let _ = self.set(&ENVELOPES, Some(Data::List(envelopes)));
        } else if let Some(setting) = SynthSound::part_setting(part) {
            // A part is taken as its data.
            let _ = self.set(setting, Some(value));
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
    fn starting_type(&self, part: &str) -> String {
        let part_config = self.part_config_part(part);
        let offered = part_config
            .get(spec::TYPE)
            .and_then(Data::as_str)
            .filter(|kind| is_offered(self, part, kind));
        let first = || offered_in(self, part).into_iter().next().map(|(kind, _)| kind);
        offered.or_else(first).unwrap_or_default().to_string()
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
        // Taking a part out is never refused.
        if ENVELOPE_PARTS.contains(&part) {
            let as_part_config =
                ENVELOPE_PARTS.iter().all(|each| self.part(each) == self.part_config_part(each));
            if as_part_config {
                let _ = self.set(&ENVELOPES, None);
            }
        } else if let Some(setting) =
            SynthSound::part_setting(part).filter(|_| part != spec::OSCILLATORS)
        {
            if self.part(part) == self.part_config_part(part) {
                let _ = self.set(setting, None);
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
    /// new one takes off its picker, as a synth's oscillators take Env 1's off, starts again on its own starting type.
    pub fn set_part_type(&mut self, part: &str, kind: &str) {
        let offered = self.parts_offered();
        self.set_part(part, self.starting_part(part, kind));
        // Taking a setting out is never refused.
        if part == spec::OSCILLATORS {
            let _ = self.set(&VOICES, None);
        }
        for connection in [&DISCONNECT_FILTER, &DISCONNECT_AMP] {
            if self.own(connection) == Some(false) && self.part_unhooks(part, connection.name()) {
                let _ = self.set(connection, None);
            }
        }
        for other in offered.into_iter().filter(|other| *other != part) {
            if !is_offered(self, other, &self.part_type(other)) {
                self.set_part_type(other, &self.starting_type(other));
            }
        }
    }

    /// Whether it plays one note at a time: a one-voice type of oscillators, or a type of voices set to one.
    pub(crate) fn plays_one_note(&self) -> bool {
        match oscillators::plays(&self.part_type(spec::OSCILLATORS)) {
            Polyphony::OneVoice => true,
            Polyphony::Voices => self.get(&VOICES) <= 1,
            Polyphony::Hits | Polyphony::Kit => false,
        }
    }

    /// Whether it plays voices, more than one at a time, which share a filter or have one each.
    pub(crate) fn plays_chords(&self) -> bool {
        let plays = oscillators::plays(&self.part_type(spec::OSCILLATORS));
        plays.has_voices() && !self.plays_one_note()
    }

    /// Whether its oscillators' type plays as many voices as its Voices says.
    pub(crate) fn has_voices(&self) -> bool {
        oscillators::plays(&self.part_type(spec::OSCILLATORS)) == Polyphony::Voices
    }

    /// Whether its notes may glide: its oscillators' type offers Glide, and it plays one note at a time, the only time
    /// a note slides.
    pub(crate) fn glides_offered(&self) -> bool {
        oscillators::offers_glide(&self.part_type(spec::OSCILLATORS)) && self.plays_one_note()
    }

    /// Whether Env 2 reaches a filter it may be switched off from: it is on, and the filter does not take it apart.
    pub(crate) fn reaches_filter(&self) -> bool {
        let filter_unhooks = self.part_unhooks(SoundWords::FILTER, DISCONNECT_FILTER.name());
        self.part_type(spec::ENV2) != spec::NONE && !filter_unhooks
    }

    /// The row of one of its own settings or of a part's type, for its page.
    pub fn row(setting: SettingId) -> Option<SettingRow<SynthSound, SoundContext>> {
        let own = <SynthSound as HasLayout<SoundContext>>::layout().row(setting);
        own.or_else(|| ObjectLayout::filed(part_type_entries()).row(setting))
    }

    /// Whether one of the voice's connections, such as To Filter's, is off: as set by hand, else as a type standing in
    /// its place switches it off, as the low-pass gate does.
    pub(crate) fn connection_off(&self, connection: &str) -> bool {
        if let Some(own) = self.settings.held(connection) {
            return own.is_true();
        }
        VOICE_PARTS.iter().any(|part| self.part_unhooks(part, connection))
    }

    /// Whether a part's type switches a connection off.
    pub(crate) fn part_unhooks(&self, part: &str, connection: &str) -> bool {
        description(part, &self.part_type(part))
            .is_some_and(|described| described.unhooks.contains(&connection))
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

    /// The object of an item of one of its lists, such as its second effect block, by its number from 1: an empty one
    /// where it holds none.
    pub fn list_item<I: SoundListItem>(&self, number: usize) -> I {
        I::of_item(&self.item(I::LIST, number))
    }
}

impl HasSettings for SynthSound {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// What plays: its own value, else its part config's, else the key's default.
    fn get<K: ValueKind>(&self, setting: &SettingDeclaration<K>) -> K::Value {
        let start = || self.start_of(setting.name()).and_then(|data| setting.taken(&data).ok());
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

/// The description of the type a part of the voice holds, by its slot, from its kind's registry.
fn description(part: &str, kind: &str) -> Option<&'static Part> {
    match part {
        spec::OSCILLATORS => registry::part(oscillators::REGISTRY, kind),
        SoundWords::FILTER => registry::part(filters::REGISTRY, kind),
        spec::AMP => registry::part(amp::REGISTRY, kind),
        spec::ENV1 | spec::ENV2 | spec::ENV3 => registry::part(envelopes::REGISTRY, kind),
        _ => None,
    }
}

/// The words of the settings a type of a part holds, in its file's order, as its object lists them; none for a type no
/// registry of the part holds.
pub fn setting_names(part: &str, kind: &str) -> Vec<&'static str> {
    let listed = match part {
        SoundWords::FILTER => filters::names(kind),
        spec::ENV1 | spec::ENV2 | spec::ENV3 => envelopes::names(kind),
        spec::AMP => amp::names(kind),
        spec::OSCILLATORS => oscillators::names(kind),
        _ => None,
    };
    listed.unwrap_or_default()
}

/// The editor of the object a part of the voice is, by its slot and its type, for the page; None where that type is
/// not yet an object of its own and is edited by its description.
pub fn editor(part: &str, kind: &str) -> Option<SavedObjectAccess> {
    match part {
        spec::OSCILLATORS => oscillators::editor(kind),
        SoundWords::FILTER => filters::editor(kind),
        spec::AMP => amp::editor(kind),
        LFOS => modulators::editor(kind),
        spec::EFFECTS => effects::editor(kind),
        spec::ENV1 | spec::ENV2 | spec::ENV3 => envelopes::editor(kind),
        _ => None,
    }
}
