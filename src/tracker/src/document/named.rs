// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The document's edits to anything that has a name: renaming, copying, deleting, moving and sorting take the section
//! the thing is in, the current song's tracks among them, each worked on the set's data through the model's edits.

use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::naming::{copy_name, new_name};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format;
use llamatron_names::file_format::PatternSetting;
use llamatron_strings::errors;

use crate::document::Document;

/// The cell length a factory groove's copy leaves out, its sixteenths.
const SIXTEENTHS: (i128, i128) = (1, 16);

/// Whether a groove is one of the factory grooves, which every set has and none holds.
pub fn is_factory_groove(name: &str) -> bool {
    FACTORY_GROOVES.iter().any(|(found, _, _)| *found == name)
}

impl Document {
    /// The names in a section, in order: the current song's for its tracks, the set's otherwise, the factory grooves before
    /// the set's own.
    pub fn names_of(&self, section: &str) -> Vec<String> {
        if section == Section::TRACKS {
            return self
                .song()
                .track_names()
                .into_iter()
                .map(str::to_string)
                .collect();
        }
        let own: Vec<String> = self
            .get_setlist()
            .items(section)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        if section != Section::GROOVES {
            return own;
        }
        let mut names: Vec<String> = FACTORY_GROOVES
            .iter()
            .map(|(name, ..)| name.to_string())
            .collect();
        names.extend(own);
        names
    }

    /// The names a new or copied item of a section may not take: every generator's and chain's for a generator or a chain,
    /// since they share one list in a set file, and the section's own otherwise.
    pub fn names_taken(&self, section: &str) -> Vec<String> {
        if !is_generator_section(section) {
            return self.names_of(section);
        }
        let mut names: Vec<String> = Vec::new();
        for each in GENERATOR_REGISTRY
            .iter()
            .map(|entry| entry.section)
            .chain([Section::CHAINS])
        {
            names.extend(self.names_of(each));
        }
        names
    }

    /// The name a new item of a section is given: the word, a dash and one more than the highest number in use.
    pub fn new_name(&self, section: &str, word: &str) -> String {
        new_name(word, &self.names_taken(section))
    }

    /// Change the set by its data, the change read back into the set, refused with why where the set would not read.
    pub(super) fn edit_data(&mut self, change: impl FnOnce(&Data) -> Data) -> Result<(), String> {
        let changed = change(&self.get_setlist().to_data());
        let setlist = Setlist::from_data(&changed).map_err(|error| error.message)?;
        self.change_set(|held| *held = setlist);
        Ok(())
    }

    /// Rename an item of a section, which changes every reference to it by name. A renamed song stays current, and a renamed
    /// track renames the pattern group of its name, where there is one and no group has the new name.
    pub fn rename_named(&mut self, section: &str, old: &str, new: &str) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        if section == Section::TRACKS {
            self.edit_data(|data| edits::renamed_track(data, &song, old, new))?;
            let groups = pattern_groups(&self.get_setlist().to_data());
            if groups.iter().any(|group| group == old) && !groups.iter().any(|group| group == new) {
                self.edit_data(|data| renamed_group(data, old, new))?;
            }
            return Ok(());
        }
        self.edit_data(|data| edits::renamed_in_set(data, section, old, new))?;
        if section == Section::SONGS && song == old {
            self.select_song(new);
        }
        Ok(())
    }

    /// Add a copy of an item of a section and return the copy's name: at the end of its section, except a track's, which
    /// stands right after the track with a copy of each of its clips; a factory groove's copy is one of the set's own.
    pub fn copy_named(&mut self, section: &str, name: &str) -> Result<String, String> {
        let new = copy_name(name, &self.names_taken(section));
        let song = self.get_current_song_name().to_string();
        if section == Section::TRACKS {
            self.edit_data(|data| edits::copied_track(data, &song, name, &new))?;
        } else if let (Section::GROOVES, Some((_, cells, length))) = (
            section,
            FACTORY_GROOVES.iter().find(|(each, ..)| *each == name),
        ) {
            let mut groove = vec![(
                Data::text(file_format::GrooveSetting::CELLS),
                Data::List(cells.iter().map(|cell| Data::whole(*cell)).collect()),
            )];
            if *length != SIXTEENTHS {
                groove.push((
                    Data::text(file_format::GrooveSetting::CELL_LENGTH),
                    Data::text(&format!("{}/{}", length.0, length.1)),
                ));
            }
            let groove = Data::Map(groove);
            self.edit_data(|data| with_item(data, Section::GROOVES, &new, groove))?;
        } else {
            self.edit_data(|data| edits::copied_in_set(data, section, name, &new))?;
        }
        Ok(new)
    }

    /// Delete an item of a section; whoever asks has checked that nothing uses it. A deleted track takes its clips with it,
    /// the last song cannot be deleted, deleting the current song makes the one before it current, and deleting the last
    /// instrument turns real-time playback off.
    pub fn delete_named(&mut self, section: &str, name: &str) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        if section == Section::TRACKS {
            return self.edit_data(|data| edits::removed_track(data, &song, name));
        }
        let before = self.names_of(section);
        if section == Section::SONGS && before.len() <= 1 {
            return Err(errors::ERR_LAST_SONG.to_string());
        }
        self.edit_data(|data| edits::removed_from_set(data, section, name))?;
        if section == Section::SONGS && song == name {
            let place = before
                .iter()
                .position(|each| each == name)
                .unwrap_or(0)
                .saturating_sub(1);
            let names = self.names_of(Section::SONGS);
            if let Some(chosen) = names.get(place.min(names.len().saturating_sub(1))) {
                let chosen = chosen.clone();
                self.select_song(&chosen);
            }
        }
        Ok(())
    }

    /// Move an item up or down its section, and return whether it moved, which it cannot past either end.
    pub fn move_named(&mut self, section: &str, place: usize, offset: i64) -> bool {
        let song = self.get_current_song_name().to_string();
        let data = self.get_setlist().to_data();
        let items = section_of(&data, section, &song);
        let Some(moved) = edits::moved_in_section(&items, place, offset) else {
            return false;
        };
        self.edit_data(|data| with_section(data, section, &song, moved))
            .is_ok()
    }

    /// Put a section's items in order of name, for good.
    pub fn sort_named(&mut self, section: &str) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        let data = self.get_setlist().to_data();
        let sorted = edits::sorted_section(&section_of(&data, section, &song));
        self.edit_data(|data| with_section(data, section, &song, sorted))
    }
}

/// Whether a section's items are generators or chains.
fn is_generator_section(section: &str) -> bool {
    section == Section::CHAINS
        || GENERATOR_REGISTRY
            .iter()
            .any(|entry| entry.section == section)
}

/// A set's data with an item added at the end of a section, the section made where it has none.
pub(super) fn with_item(data: &Data, section: &str, name: &str, item: Data) -> Data {
    let mut data = data.clone();
    if let Data::Map(pairs) = &mut data {
        match pairs
            .iter_mut()
            .find(|(key, _)| key.as_str() == Some(section))
        {
            Some((_, Data::Map(items))) => items.push((Data::text(name), item)),
            Some(pair) => pair.1 = Data::Map(vec![(Data::text(name), item)]),
            None => pairs.push((
                Data::text(section),
                Data::Map(vec![(Data::text(name), item)]),
            )),
        }
    }
    data
}

/// A section's items: the set's, or the current song's tracks.
fn section_of(data: &Data, section: &str, song: &str) -> Data {
    let held = if section == Section::TRACKS {
        data.get(Section::SONGS)
            .and_then(|songs| songs.get(song))
            .and_then(|song| song.get(Section::TRACKS))
    } else {
        data.get(section)
    };
    held.cloned().unwrap_or(Data::Map(Vec::new()))
}

/// A set's data with a section's items replaced: the set's, or the current song's tracks.
fn with_section(data: &Data, section: &str, song: &str, items: Data) -> Data {
    let mut data = data.clone();
    let replace = |pairs: &mut Vec<(Data, Data)>, name: &str, items: Data| {
        if let Some(pair) = pairs.iter_mut().find(|(key, _)| key.as_str() == Some(name)) {
            pair.1 = items;
        }
    };
    let Data::Map(pairs) = &mut data else {
        return data;
    };
    if section != Section::TRACKS {
        replace(pairs, section, items);
        return data;
    }
    if let Some((_, Data::Map(songs))) = pairs
        .iter_mut()
        .find(|(key, _)| key.as_str() == Some(Section::SONGS))
    {
        if let Some((_, Data::Map(settings))) =
            songs.iter_mut().find(|(key, _)| key.as_str() == Some(song))
        {
            replace(settings, Section::TRACKS, items);
        }
    }
    data
}

/// The groups the set's patterns are in.
fn pattern_groups(data: &Data) -> Vec<String> {
    data.get(Section::PATTERNS)
        .and_then(Data::as_map)
        .map_or(Vec::new(), |patterns| {
            patterns
                .iter()
                .filter_map(|(_, pattern)| {
                    pattern
                        .get(PatternSetting::GROUP)
                        .and_then(Data::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
}

/// A set's data with every pattern of a group given the group's new name.
fn renamed_group(data: &Data, old: &str, new: &str) -> Data {
    let mut data = data.clone();
    let Data::Map(pairs) = &mut data else {
        return data;
    };
    let found = pairs
        .iter_mut()
        .find(|(key, _)| key.as_str() == Some(Section::PATTERNS));
    let Some((_, Data::Map(patterns))) = found else {
        return data;
    };
    let settings = patterns
        .iter_mut()
        .filter_map(|(_, pattern)| match pattern {
            Data::Map(settings) => Some(settings),
            _ => None,
        });
    for (key, value) in settings.flatten() {
        if key.as_str() == Some(PatternSetting::GROUP) && value.as_str() == Some(old) {
            *value = Data::text(new);
        }
    }
    data
}
