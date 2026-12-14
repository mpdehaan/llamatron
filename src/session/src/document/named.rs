// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renames, copies, deletes, moves and sorts anything that has a name. The section says what kind
//! of thing it is, and the current song's tracks count as one.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::{ListActionKind, ListActionRequest};
use llamatron_core::editing::value_error::ValueError;
use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_math::rational::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::named::{Groove, CELLS, CELL_LENGTH};
use llamatron_model::objects::naming::{copy_name, name_refusal, new_name, MAX_NAME_LENGTH};
use llamatron_model::objects::setlist::{generator_sections, Item, Setlist};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;

use crate::document::Document;

pub fn is_factory_groove(name: &str) -> bool {
    FACTORY_GROOVES.iter().any(|(found, _, _)| *found == name)
}

/// A groove's cells, a factory one's or the set's, and how long each is, as written; none and the default length for a
/// name the set has no groove by.
pub fn groove_cells(setlist: &Setlist, name: &str) -> (Vec<Option<i64>>, String) {
    if let Some((_, cells, (numerator, denominator))) =
        FACTORY_GROOVES.iter().find(|(found, _, _)| *found == name)
    {
        return (
            cells.iter().map(|cell| Some(*cell)).collect(),
            format!("{numerator}/{denominator}"),
        );
    }
    let Some(groove) = setlist.groove(name) else {
        return (Vec::new(), CELL_LENGTH.default_value().to_string());
    };
    (groove.get(&CELLS).into_iter().map(Some).collect(), groove.get(&CELL_LENGTH).to_string())
}

impl Document {
    pub fn names_of(&self, section: &str) -> Vec<String> {
        if section == SetSectionWords::TRACKS {
            return self.song().track_names().into_iter().map(str::to_string).collect();
        }
        let own: Vec<String> =
            self.setlist().items(section).iter().map(|(name, _)| name.clone()).collect();
        if section != SetSectionWords::GROOVES {
            return own;
        }
        let mut names: Vec<String> =
            FACTORY_GROOVES.iter().map(|(name, ..)| name.to_string()).collect();
        names.extend(own);
        names
    }

    /// Generators and chains share their names.
    pub fn names_taken(&self, section: &str) -> Vec<String> {
        if !is_generator_section(section) {
            return self.names_of(section);
        }
        let mut names: Vec<String> = Vec::new();
        for each in generator_sections() {
            names.extend(self.names_of(each));
        }
        names
    }

    pub fn new_name(&self, section: &str, word: &str) -> String {
        new_name(word, &self.names_taken(section))
    }

    /// Renames an item of a section, refused where the new name is empty or another item's.
    pub fn rename_named(&mut self, section: &str, old: &str, new: &str) -> Result<(), String> {
        let mut taken = self.names_taken(section);
        taken.retain(|each| each != old);
        let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
        if let Some(refusal) = name_refusal(new, most, &taken) {
            return Err(refusal);
        }
        let song = self.current_song_name().to_string();
        if section == SetSectionWords::TRACKS {
            let mut changed = self.setlist().clone();
            changed.rename_track(&song, old, new).map_err(ValueError::into_message)?;
            self.change_set(|setlist| *setlist = changed);
            let groups = self.setlist().pattern_groups();
            if groups.iter().any(|group| group == old) && !groups.iter().any(|group| group == new) {
                self.change_set(|setlist| setlist.rename_pattern_group(old, new));
            }
            return Ok(());
        }
        self.perform(section, ListActionRequest::Rename { name: old, new })?;
        if section == SetSectionWords::SONGS && song == old {
            self.select_song(new);
        }
        Ok(())
    }

    pub fn copy_named(&mut self, section: &str, name: &str) -> Result<String, String> {
        let new = copy_name(name, &self.names_taken(section));
        let song = self.current_song_name().to_string();
        if section == SetSectionWords::TRACKS {
            self.change_set(|setlist| {
                if let Some(held) = setlist.song_mut(&song) {
                    held.copy_track(name, &new);
                }
            });
        } else if let (SetSectionWords::GROOVES, Some((_, cells, length))) =
            (section, FACTORY_GROOVES.iter().find(|(each, ..)| *each == name))
        {
            let cell_length = Rational::new(length.0, length.1);
            let groove = Groove::of_cells(cells, cell_length).map_err(ValueError::into_message)?;
            self.add_item(SetSectionWords::GROOVES, &new, Item::Groove(groove))?;
        } else {
            self.perform(section, ListActionRequest::Copy { name, new: &new })?;
        }
        Ok(new)
    }

    /// The caller has checked that nothing uses the item. Refuses what the set refuses, such as deleting the last song.
    pub fn delete_named(&mut self, section: &str, name: &str) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        if section == SetSectionWords::TRACKS {
            self.change_set(|setlist| {
                if let Some(held) = setlist.song_mut(&song) {
                    held.remove_track(name);
                }
            });
            return Ok(());
        }
        let before = self.names_of(section);
        self.perform(section, ListActionRequest::Delete { name })?;
        if section == SetSectionWords::SONGS && song == name {
            let index = before.iter().position(|each| each == name).unwrap_or(0).saturating_sub(1);
            let names = self.names_of(SetSectionWords::SONGS);
            if let Some(chosen) = names.get(index.min(names.len().saturating_sub(1))) {
                let chosen = chosen.clone();
                self.select_song(&chosen);
            }
        }
        Ok(())
    }

    pub fn move_named(&mut self, section: &str, index: usize, offset: i64) -> bool {
        if section != SetSectionWords::TRACKS {
            let request = ListActionRequest::Move { place: index, offset };
            return self.perform(section, request) == Ok(true);
        }
        let song = self.current_song_name().to_string();
        self.change_set_where(|setlist| {
            setlist.song_mut(&song).is_some_and(|song| song.move_track(index, offset))
        })
    }

    pub fn sort_named(&mut self, section: &str) -> Result<(), String> {
        if section != SetSectionWords::TRACKS {
            return self.perform(section, ListActionRequest::Sort).map(|_| ());
        }
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(song) = setlist.song_mut(&song) {
                song.sort_tracks();
            }
        });
        Ok(())
    }

    /// What a list of a section offers to do to an item: a copy of anything the section shows, such as a factory
    /// groove, and the rest only to an item the set holds.
    pub fn actions_on(&self, section: &str, name: &str) -> Vec<ListActionKind> {
        let is_held = self.setlist().item(section, name).is_some();
        let is_shown = is_held || self.names_of(section).iter().any(|each| each == name);
        let offered = |kind: &ListActionKind| match kind {
            ListActionKind::Add => false,
            ListActionKind::Copy => is_shown,
            _ => is_held,
        };
        Setlist::actions(section).iter().map(|action| action.kind).filter(offered).collect()
    }

    /// Does an action on a section of the set, which is marked changed only where it changed; the set's refusal's text
    /// where it refuses.
    fn perform(&mut self, section: &str, request: ListActionRequest<'_>) -> Result<bool, String> {
        let mut outcome = Ok(false);
        self.change_set_where(|setlist| {
            outcome = setlist.perform(section, request);
            outcome == Ok(true)
        });
        outcome.map_err(ValueError::into_message)
    }
}

fn is_generator_section(section: &str) -> bool {
    section == SetSectionWords::CHAINS
        || GENERATOR_REGISTRY.iter().any(|entry| entry.section == section)
}
