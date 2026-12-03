// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renames, copies, deletes, moves and sorts anything that has a name. The section says what kind
//! of thing it is, and the current song's tracks count as one.

use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::naming::{copy_name, new_name};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format;
use llamatron_names::file_format::{PatternSetting, Section};
use llamatron_strings::errors;

use crate::document::Document;

const SIXTEENTHS: (i128, i128) = (1, 16);

pub fn is_factory_groove(name: &str) -> bool {
    FACTORY_GROOVES.iter().any(|(found, _, _)| *found == name)
}

impl Document {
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
            .setlist()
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

    /// Generators and chains share their names.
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

    pub fn new_name(&self, section: &str, word: &str) -> String {
        new_name(word, &self.names_taken(section))
    }

    pub(super) fn edit_data(&mut self, change: impl FnOnce(&Data) -> Data) -> Result<(), String> {
        let changed = change(&self.setlist().to_data());
        let setlist = Setlist::from_data(&changed).map_err(|error| error.message)?;
        self.change_set(|held| *held = setlist);
        Ok(())
    }

    pub fn rename_named(&mut self, section: &str, old: &str, new: &str) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        if section == Section::TRACKS {
            self.edit_data(|data| edits::renamed_track(data, &song, old, new))?;
            let groups = pattern_groups(&self.setlist().to_data());
            if groups.iter().any(|group| group == old) && !groups.iter().any(|group| group == new) {
                self.edit_data(|data| rename_group(data, old, new))?;
            }
            return Ok(());
        }
        self.edit_data(|data| edits::renamed_in_set(data, section, old, new))?;
        if section == Section::SONGS && song == old {
            self.select_song(new);
        }
        Ok(())
    }

    pub fn copy_named(&mut self, section: &str, name: &str) -> Result<String, String> {
        let new = copy_name(name, &self.names_taken(section));
        let song = self.current_song_name().to_string();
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

    /// The caller has checked that nothing uses the item. Refuses to delete the last song.
    pub fn delete_named(&mut self, section: &str, name: &str) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        if section == Section::TRACKS {
            return self.edit_data(|data| edits::removed_track(data, &song, name));
        }
        let before = self.names_of(section);
        if section == Section::SONGS && before.len() <= 1 {
            return Err(errors::ERR_LAST_SONG.to_string());
        }
        self.edit_data(|data| edits::removed_from_set(data, section, name))?;
        if section == Section::SONGS && song == name {
            let index = before
                .iter()
                .position(|each| each == name)
                .unwrap_or(0)
                .saturating_sub(1);
            let names = self.names_of(Section::SONGS);
            if let Some(chosen) = names.get(index.min(names.len().saturating_sub(1))) {
                let chosen = chosen.clone();
                self.select_song(&chosen);
            }
        }
        Ok(())
    }

    pub fn move_named(&mut self, section: &str, index: usize, offset: i64) -> bool {
        let song = self.current_song_name().to_string();
        let data = self.setlist().to_data();
        let items = section_items(&data, section, &song);
        let Some(moved) = edits::moved_in_section(&items, index, offset) else {
            return false;
        };
        self.edit_data(|data| replace_section(data, section, &song, moved))
            .is_ok()
    }

    pub fn sort_named(&mut self, section: &str) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let data = self.setlist().to_data();
        let sorted = edits::sorted_section(&section_items(&data, section, &song));
        self.edit_data(|data| replace_section(data, section, &song, sorted))
    }
}

fn is_generator_section(section: &str) -> bool {
    section == Section::CHAINS
        || GENERATOR_REGISTRY
            .iter()
            .any(|entry| entry.section == section)
}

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

fn section_items(data: &Data, section: &str, song: &str) -> Data {
    let held = if section == Section::TRACKS {
        data.get(Section::SONGS)
            .and_then(|songs| songs.get(song))
            .and_then(|song| song.get(Section::TRACKS))
    } else {
        data.get(section)
    };
    held.cloned().unwrap_or(Data::Map(Vec::new()))
}

fn replace_section(data: &Data, section: &str, song: &str, items: Data) -> Data {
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

fn rename_group(data: &Data, old: &str, new: &str) -> Data {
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
