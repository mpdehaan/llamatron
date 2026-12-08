// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Musician generator's settings: the player it is, the track whose tune it hears, how busy, loud and loose it plays,
//! its accents, its range, how it gives way and joins its notes, and whether and how it plays in each kind of section.
//! Each getter gives the setting's default where the generator leaves it out; the player's own defaults for giving way
//! and for its notes are the engine's, which knows the players.

use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{AccompanimentSetting, SetlistSetting, TrackSetting};
use llamatron_names::pairs::{lookup, put};
use llamatron_names::{generator_names, spec};

use crate::file::data::Data;
use crate::objects::generators::GeneratorSettings;

/// A Musician's settings, through its generator's settings.
pub trait MusicianSettings {
    fn own_player_name(&self) -> Option<String>;
    fn own_activity(&self) -> Option<String>;
    fn own_loudness(&self) -> Option<i64>;
    fn set_loudness(&mut self, loudness: Option<i64>) -> Result<(), Refusal>;
    fn own_looseness(&self) -> Option<i64>;
    fn set_gives_way(&mut self, gives_way: Option<String>) -> Result<(), Refusal>;
    fn own_accents(&self) -> Option<String>;
    fn set_accents(&mut self, accents: Option<String>) -> Result<(), Refusal>;
    fn set_notes(&mut self, notes: Option<String>) -> Result<(), Refusal>;
    fn own_range(&self) -> Option<String>;
    fn set_range(&mut self, range: Option<String>) -> Result<(), Refusal>;
    /// The player it is, a rhythm guitarist where it names none.
    fn player_name(&self) -> String;
    fn set_player_name(&mut self, player: Option<String>) -> Result<(), Refusal>;
    /// The track whose tune it hears; None where it names none.
    fn tune_from(&self) -> Option<String>;
    fn set_tune_from(&mut self, track: Option<String>) -> Result<(), Refusal>;
    /// How it gives way to the tune; None where the player's own way stands.
    fn own_gives_way(&self) -> Option<String>;
    /// How it joins its notes; None where the player's own way stands.
    fn own_notes(&self) -> Option<String>;
    /// How busy it plays, as written where it names nothing.
    fn activity(&self) -> String;
    fn set_activity(&mut self, activity: Option<String>) -> Result<(), Refusal>;
    /// How much louder or softer it plays; nothing where it names none.
    fn loudness(&self) -> i64;
    /// How loosely it plays against the beat; nothing where it names none.
    fn looseness(&self) -> i64;
    fn set_looseness(&mut self, looseness: Option<i64>) -> Result<(), Refusal>;
    /// The beats it accents, none where it names none.
    fn accents(&self) -> String;
    /// The range it plays in, as written where it names none.
    fn range(&self) -> String;
    /// Whether it plays in a kind of section: yes unless the section says it does not.
    fn plays_in_section(&self, section: &str) -> bool;
    /// How it plays in a kind of section, the whole of its part where the section says nothing.
    fn played_in_section(&self, section: &str) -> String;
    /// Whether it plays in a kind of section, as written; None where the section says nothing.
    fn own_plays_in_section(&self, section: &str) -> Option<bool>;
    fn set_plays_in_section(&mut self, section: &str, plays: Option<bool>) -> Result<(), Refusal>;
    /// How it plays in a kind of section, as written; None where the section says nothing.
    fn own_played_in_section(&self, section: &str) -> Option<String>;
    fn set_played_in_section(
        &mut self,
        section: &str,
        played: Option<String>,
    ) -> Result<(), Refusal>;
}

/// The Musician's By section with one setting of one kind of section stored, or taken out with None, at the end of
/// that kind's settings; a kind left with no settings is taken out, and None comes back once no kind is left.
fn with_section_setting(
    settings: &GeneratorSettings,
    section: &str,
    name: &str,
    value: Option<Data>,
) -> Option<Data> {
    let by_section = settings.stored_value(generator_names::BY_SECTION);
    let mut sections: Vec<(Data, Data)> = by_section
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    let section = Data::text(section);
    let name = Data::text(name);
    let mut kind: Vec<(Data, Data)> = lookup(&sections, &section)
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    kind.retain(|(found, _)| *found != name);
    kind.extend(value.map(|value| (name, value)));
    put(&mut sections, section, Data::Map(kind));
    sections.retain(|(_, kind)| kind.as_map().is_some_and(|pairs| !pairs.is_empty()));
    (!sections.is_empty()).then_some(Data::Map(sections))
}

/// A setting of one kind of section, where the Musician's By section names it.
fn by_section<'s>(settings: &'s GeneratorSettings, section: &str, name: &str) -> Option<&'s Data> {
    let sections = settings.stored_value(generator_names::BY_SECTION)?;
    sections.get(section)?.get(name)
}

impl MusicianSettings for GeneratorSettings {
    fn own_player_name(&self) -> Option<String> {
        self.written_text(TrackSetting::INSTRUMENT)
    }

    fn own_activity(&self) -> Option<String> {
        self.written_text(generator_names::ACTIVITY)
    }

    fn own_loudness(&self) -> Option<i64> {
        self.stored_value(generator_names::LOUDNESS)
            .and_then(Data::as_i64)
    }

    fn set_loudness(&mut self, loudness: Option<i64>) -> Result<(), Refusal> {
        self.put(generator_names::LOUDNESS, Data::optional_whole(loudness))
    }

    fn own_looseness(&self) -> Option<i64> {
        self.stored_value(generator_names::LOOSENESS)
            .and_then(Data::as_i64)
    }

    fn set_gives_way(&mut self, gives_way: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::GIVES_WAY, Data::optional_text(gives_way))
    }

    fn own_accents(&self) -> Option<String> {
        self.written_text(AccompanimentSetting::ACCENTS)
    }

    fn set_accents(&mut self, accents: Option<String>) -> Result<(), Refusal> {
        self.put(AccompanimentSetting::ACCENTS, Data::optional_text(accents))
    }

    fn set_notes(&mut self, notes: Option<String>) -> Result<(), Refusal> {
        self.put(SetlistSetting::NOTES, Data::optional_text(notes))
    }

    fn own_range(&self) -> Option<String> {
        self.written_text(spec::RANGE)
    }

    fn set_range(&mut self, range: Option<String>) -> Result<(), Refusal> {
        self.put(spec::RANGE, Data::optional_text(range))
    }

    fn player_name(&self) -> String {
        self.written_text(TrackSetting::INSTRUMENT)
            .unwrap_or_else(|| generator_names::RHYTHM_GUITARIST.to_string())
    }

    fn set_player_name(&mut self, player: Option<String>) -> Result<(), Refusal> {
        self.put(spec::INSTRUMENT, Data::optional_text(player))
    }

    fn tune_from(&self) -> Option<String> {
        self.written_text(generator_names::TUNE_FROM)
    }

    fn set_tune_from(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::TUNE_FROM, Data::optional_text(track))
    }

    fn own_gives_way(&self) -> Option<String> {
        self.written_text(generator_names::GIVES_WAY)
    }

    fn own_notes(&self) -> Option<String> {
        self.written_text(SetlistSetting::NOTES)
    }

    fn activity(&self) -> String {
        self.written_text(generator_names::ACTIVITY)
            .unwrap_or_else(|| generator_names::AS_WRITTEN.to_string())
    }

    fn set_activity(&mut self, activity: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::ACTIVITY, Data::optional_text(activity))
    }

    fn loudness(&self) -> i64 {
        self.stored_value(generator_names::LOUDNESS)
            .and_then(Data::as_i64)
            .unwrap_or(0)
    }

    fn looseness(&self) -> i64 {
        self.stored_value(generator_names::LOOSENESS)
            .and_then(Data::as_i64)
            .unwrap_or(0)
    }

    fn set_looseness(&mut self, looseness: Option<i64>) -> Result<(), Refusal> {
        self.put(generator_names::LOOSENESS, Data::optional_whole(looseness))
    }

    fn accents(&self) -> String {
        self.written_text(AccompanimentSetting::ACCENTS)
            .unwrap_or_else(|| generator_names::NONE.to_string())
    }

    fn range(&self) -> String {
        self.written_text(spec::RANGE)
            .unwrap_or_else(|| generator_names::AS_WRITTEN.to_string())
    }

    fn plays_in_section(&self, section: &str) -> bool {
        by_section(self, section, generator_names::PLAYS) != Some(&Data::Bool(false))
    }

    fn own_plays_in_section(&self, section: &str) -> Option<bool> {
        by_section(self, section, generator_names::PLAYS)
            .filter(|plays| !plays.is_null())
            .map(Data::is_true)
    }

    fn set_plays_in_section(&mut self, section: &str, plays: Option<bool>) -> Result<(), Refusal> {
        let name = generator_names::PLAYS;
        let changed = with_section_setting(self, section, name, plays.map(Data::Bool));
        self.put(generator_names::BY_SECTION, changed)
    }

    fn own_played_in_section(&self, section: &str) -> Option<String> {
        by_section(self, section, generator_names::PLAYED)
            .filter(|played| !played.is_null())
            .map(Data::as_written)
    }

    fn set_played_in_section(
        &mut self,
        section: &str,
        played: Option<String>,
    ) -> Result<(), Refusal> {
        let name = generator_names::PLAYED;
        let changed = with_section_setting(self, section, name, Data::optional_text(played));
        self.put(generator_names::BY_SECTION, changed)
    }

    fn played_in_section(&self, section: &str) -> String {
        by_section(self, section, generator_names::PLAYED)
            .filter(|played| !played.is_null())
            .map_or_else(|| generator_names::WHOLE.to_string(), Data::as_written)
    }
}
