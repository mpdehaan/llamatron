// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds generators, songs, scales and grooves to the set.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::{ChordQualityWords, SetSectionWords};
use llamatron_model::objects::generators::arp::{self, ArpOrder};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::groove::Groove;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::song::{self, NewTrack, Song};
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::{errors, names};

use crate::document::Document;
use crate::prelude::*;

const NEW_SCALE_ROOT: &str = "C";
const FIRST_NUMBER: i64 = 1;
const NEW_GROOVE_CELL_COUNT: usize = 16;

/// A new generator of a section's kind, at its defaults, a new Arp playing up; None for a section of no generator kind.
fn new_generator(section: &str) -> Option<GeneratorSettings> {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section)?;
    let mut settings = GeneratorSettings::of_kind(entry.name)?;
    if section == generators::ARPS {
        settings.set(&arp::ORDER, Some(ArpOrder::Up)).ok()?;
    }
    Some(settings)
}

/// A new generator's name's word, from its kind's label: lower case, words joined by underscores.
fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(' ', "_")
}

impl Document {
    /// Adds a new generator of a kind, named from its label; its name.
    pub fn add_listed_generator(&mut self, kind: &GeneratorEntry) -> Result<String, String> {
        let name = self.setlist().new_name(kind.section, &suggested_word(kind.label));
        self.add_generator(kind.section, &name)?;
        Ok(name)
    }

    /// Adds a new generator of a section's kind at its defaults, a new Arp playing up.
    pub fn add_generator(&mut self, section: &str, name: &str) -> Result<(), String> {
        let Some(settings) = new_generator(section) else {
            let words = [(fill::KIND, section.into()), (fill::NAME, name.into())];
            return Err(named(errors::ERR_NO_SUCH_GENERATOR_OF_KIND, &words));
        };
        self.add_item(section, name, Item::Generator(settings))
    }

    /// Adds an item to a section of the set, as one step of its history; refused where an item of the section has
    /// the name.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), String> {
        self.add_items(section, vec![(name.to_string(), item)])
    }

    /// Adds items to a section of the set, all as one step of its history; refused, adding none, where an item of
    /// the section has one of the names.
    pub(crate) fn add_items(
        &mut self,
        section: &str,
        items: Vec<(String, Item)>,
    ) -> Result<(), String> {
        let mut changed = self.setlist().clone();
        for (name, item) in items {
            changed.add_item(section, &name, item).map_err(ValueError::into_message)?;
        }
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    /// Adds a new song at the default tempo, in the set's first scale where it has one, with a main track and a first
    /// scene, and turns to it.
    pub fn add_song(&mut self, name: &str) -> Result<(), String> {
        let scale = self.setlist().names_of(SetSectionWords::SCALES).first().cloned();
        let instrument = Instrument::starting(TrackType::Normal);
        let scene = named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, FIRST_NUMBER.into())]);
        let mut song = Song::blank(&scene);
        song.set(&song::SCALE, scale).map_err(ValueError::into_message)?;
        let main = numbered_name(names::MSG_NEW_MAIN_TRACK_WORD);
        let track = NewTrack { name: &main, place: None, kind: TrackType::Normal };
        song.add_track(&track, instrument);
        self.add_item(SetSectionWords::SONGS, name, Item::Song(Box::new(song)))?;
        self.select_song(name);
        Ok(())
    }

    pub fn add_scale(&mut self, name: &str) -> Result<(), String> {
        let scale = NamedScale::of(NEW_SCALE_ROOT, ChordQualityWords::MAJOR)
            .map_err(|problem| problem.error.into_message())?;
        self.add_item(SetSectionWords::SCALES, name, Item::Scale(scale))
    }

    /// Adds a new groove of straight cells.
    pub fn add_groove(&mut self, name: &str) -> Result<(), String> {
        let groove = Groove::straight(NEW_GROOVE_CELL_COUNT).map_err(ValueError::into_message)?;
        self.add_item(SetSectionWords::GROOVES, name, Item::Groove(groove))
    }
}

/// A name made of a word and the first number, such as main-1.
fn numbered_name(word: &str) -> String {
    named(
        names::MSG_JOINED_NUMBERED_NAME,
        &[(fill::BASE, word.into()), (fill::NUMBER, FIRST_NUMBER.into())],
    )
}
