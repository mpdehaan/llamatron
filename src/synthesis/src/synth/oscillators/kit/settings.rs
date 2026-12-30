// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit as an object, its voices, and one voice of it as an object: its name, its drum voice, and its Level, Pan and the
//! note that plays it.

use llamatron_core::data::Data;
use llamatron_core::editing::column::{ColumnHeading, PlacedColumn};
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::edited::{RowIndex, SavedObject, SavedObjectAccess};
use llamatron_core::editing::listing::{NamedObject, ObjectList};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::{fill, messages, named};

use super::text::{MSG_KIT_MIX_HEADING, MSG_KIT_VOICES_HEADING, MSG_KIT_VOICE_NAMES};
use super::{starting_voices, LEVEL, NAME, NOTE, PAN};
use crate::constants::spec::KIT_VOICES;
use crate::constants::tabs;
use crate::synth::oscillators::drum_voice::{self, CHOKE, OVERLAP};

#[derive(Clone, Debug, PartialEq)]
pub struct KitVoiceSettings {
    settings: Settings,
}

impl HasSettings for KitVoiceSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for KitVoiceSettings {
    fn of(settings: Settings) -> KitVoiceSettings {
        KitVoiceSettings { settings }
    }

    /// Its name first in its file, then its drum voice, its Level and Pan, and its note. Its tab shows two columns: its
    /// name and its drum voice's Machine and Model and knobs, under the voice's name; then its drum voice's Choke, its
    /// note, its Level, its Pan and its drum voice's Overlap, under the mix's heading.
    fn layout() -> ObjectLayout<KitVoiceSettings> {
        let voice = drum_voice::entries();
        let mix = [CHOKE.id(), NOTE.id(), LEVEL.id(), PAN.id(), OVERLAP.id()];
        let sound = voice.iter().map(ObjectSetting::id).filter(|id| !mix.contains(id));
        let sound = std::iter::once(NAME.id()).chain(sound).collect();
        let mut entries = vec![ObjectSetting::of(&NAME).titled_by(rename_title)];
        entries.extend(voice);
        entries.extend([
            ObjectSetting::of(&LEVEL),
            ObjectSetting::of(&PAN),
            ObjectSetting::of(&NOTE).not_cleared(),
        ]);
        let mix_heading = ColumnHeading::Own(MSG_KIT_MIX_HEADING.to_string());
        let mix = PlacedColumn::new(mix_heading, mix.to_vec());
        let column_groups = vec![vec![PlacedColumn::new(ColumnHeading::OfPlace, sound), mix]];
        let tab = SettingsTab::new(tabs::OSCILLATORS, Vec::new());
        ObjectLayout::filed(entries).with_tab(SettingsTab { column_groups, ..tab })
    }
}

/// The title of the box a voice is renamed in, by the name it has.
fn rename_title(voice: &KitVoiceSettings, _: &()) -> String {
    let name = voice.get(&NAME);
    named(messages::MSG_RENAME_VOICE_PROMPT, &[(fill::NAME, name.as_str().into())])
}

/// How the page edits a kit's oscillators: through no row of their own, since each voice has a tab, and how the sound
/// plays them: its voices.
pub(crate) const EDITOR: SavedObjectAccess = SavedObjectAccess {
    columns: |_, _| Vec::new(),
    most_lines: |_, _| 0,
    store: refused,
    names: Kit::names,
    tabs: Vec::new,
};

/// A kit's oscillators refuse every value, holding no row of their own.
fn refused(_: &Data, _: &Data, _: RowIndex, _: &PlainValue) -> Result<Data, ValueError> {
    Err(ValueError::wrong_kind())
}

/// A kit: its voices in their slots, as its data holds them, each slot's starting voice where the data lists fewer.
#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    voices: Vec<Data>,
}

impl Kit {
    /// The kit a part's data holds.
    pub fn of(oscillators: &Data) -> Kit {
        let starting = starting_voices();
        let starting = starting.as_list().unwrap_or(&[]);
        let listed = oscillators.get(KIT_VOICES).and_then(Data::as_list).unwrap_or(&[]);
        let voice = |slot: usize| listed.get(slot).or(starting.get(slot)).cloned();
        Kit { voices: (0..starting.len().max(listed.len())).filter_map(voice).collect() }
    }

    /// The words of its settings in its file: its list of voices.
    pub(crate) fn names() -> Vec<&'static str> {
        vec![KIT_VOICES]
    }

    /// Its voices, each by its own name, else the name its slot starts with.
    pub fn voices(&self) -> ObjectList<KitVoiceSettings> {
        let listed = |(slot, data): (usize, &Data)| {
            let object = KitVoiceSettings::from_data_over(data, &Kit::unnamed_voice(slot + 1));
            NamedObject { name: object.get(&NAME), object }
        };
        let items = self.voices.iter().enumerate().map(listed).collect();
        ObjectList { heading: MSG_KIT_VOICES_HEADING, items }
    }

    /// What the voice of a number, from 1, has where nothing gives it a name: its slot's name.
    pub fn unnamed_voice(number: usize) -> Data {
        let slot = number.checked_sub(1).and_then(|slot| MSG_KIT_VOICE_NAMES.get(slot));
        let mut voice = KitVoiceSettings::from_data(&Data::Null);
        voice.put(&NAME, slot.map(|name| name.to_string()));
        voice.to_data()
    }

    /// The voice of a number, from 1.
    pub fn voice(&self, number: usize) -> Option<KitVoiceSettings> {
        self.voices.get(number.checked_sub(1)?).map(KitVoiceSettings::from_data)
    }

    /// The kit with the voice of a number, from 1, replaced.
    pub fn with_voice(&mut self, number: usize, voice: &KitVoiceSettings) {
        if let Some(place) = number.checked_sub(1).and_then(|slot| self.voices.get_mut(slot)) {
            *place = voice.to_data();
        }
    }

    /// The kit with the voice of a number, from 1, put back as its slot starts.
    pub fn reset_voice(&mut self, number: usize) {
        let starting = Kit::of(&Data::Null);
        let Some(slot) = number.checked_sub(1) else { return };
        if let (Some(voice), Some(place)) = (starting.voices.get(slot), self.voices.get_mut(slot)) {
            place.clone_from(voice);
        }
    }

    /// Its voices as its part's data holds them.
    pub fn voices_data(&self) -> Data {
        Data::List(self.voices.clone())
    }
}

#[cfg(test)]
mod tests {
    use llamatron_midi::drums::GmDrum;

    use super::*;
    use crate::constants::file_format::KitVoiceWords;

    #[test]
    fn a_kit_voice_keeps_its_note_written_even_at_the_note_it_shows_while_left_out() {
        let snare = 3;
        let kick_note = GmDrum::KICK;
        let mut kit = Kit::of(&Data::Null);
        let mut voice = kit.voice(snare).expect("the snare");
        assert!(voice.set(&NOTE, Some(kick_note)).is_ok());
        kit.with_voice(snare, &voice);
        let written = kit.voices_data().as_list().and_then(|voices| voices.get(snare - 1).cloned());
        let note = written.and_then(|voice| voice.get(KitVoiceWords::NOTE).cloned());
        assert_eq!(note, Some(Data::whole(kick_note)));
    }

    /// The names a kit's listing shows, in order.
    fn names(kit: &Kit) -> Vec<String> {
        kit.voices().items.into_iter().map(|voice| voice.name).collect()
    }

    #[test]
    fn a_kit_with_no_voices_of_its_own_lists_every_starting_voice_by_its_starting_name() {
        let kit = Kit::of(&Data::Null);
        assert_eq!(names(&kit), MSG_KIT_VOICE_NAMES);
        assert_eq!(kit.voices().heading, MSG_KIT_VOICES_HEADING);
    }

    #[test]
    fn a_voice_given_a_name_lists_by_it_and_renamed_to_nothing_by_its_slots() {
        let (snare, made_up_name) = (3, "crack");
        let mut kit = Kit::of(&Data::Null);
        let mut voice = kit.voice(snare).expect("the snare");
        voice.put(&NAME, Some(made_up_name.to_string()));
        kit.with_voice(snare, &voice);
        assert_eq!(names(&kit)[snare - 1], made_up_name);
        voice.put(&NAME, None);
        kit.with_voice(snare, &voice);
        assert_eq!(names(&kit), MSG_KIT_VOICE_NAMES);
    }

    #[test]
    fn a_voice_reset_is_its_slots_starting_voice() {
        let (snare, left) = (3, -20);
        let starting = Kit::of(&Data::Null);
        let mut kit = starting.clone();
        let mut voice = kit.voice(snare).expect("the snare");
        assert!(voice.set(&PAN, Some(left)).is_ok());
        kit.with_voice(snare, &voice);
        assert_ne!(kit, starting);
        kit.reset_voice(snare);
        assert_eq!(kit, starting);
    }

    #[test]
    fn a_full_voice_list_comes_back_as_it_was_given() {
        let voices = Kit::of(&Data::Null).voices_data();
        let oscillators = Data::map_of(vec![(KIT_VOICES, voices.clone())]);
        assert_eq!(Kit::of(&oscillators).voices_data(), voices);
    }
}
