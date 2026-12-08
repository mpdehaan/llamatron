// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds generators, songs, scales and grooves to the set.

use llamatron_description::refusal::Refusal;
use llamatron_importers::writing::{add_imported, ImportedSong};
use llamatron_model::objects::generators::arp::{ArpOrder, ArpSettings};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::named::{Chain, Groove, NamedScale};
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::song::{NewTrack, Song};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::DEFAULT_TEMPO;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format::{Quality, Section};
use llamatron_names::{fill, generator_names};
use llamatron_strings::{errors, named, names};

use crate::document::new_instrument::new_instrument;
use crate::document::Document;

const NEW_GROOVE_CELLS: usize = 16;
const NEW_SCALE_ROOT: &str = "C";
const FIRST_NUMBER: i64 = 1;

/// A new generator of a section's kind, at its defaults, a new Arp playing up; None for a section of no generator kind.
fn new_generator(section: &str) -> Option<GeneratorSettings> {
    let entry = GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)?;
    let mut settings = GeneratorSettings::of_kind(entry.name)?;
    if section == generator_names::ARPS {
        settings.set_order(Some(ArpOrder::Up)).ok()?;
    }
    Some(settings)
}

impl Document {
    /// Adds a new chain, or a new generator of a section's kind at its defaults, a new Arp playing up.
    pub fn add_generator(&mut self, section: &str, name: &str) -> Result<(), String> {
        let item = if section == Section::CHAINS {
            Item::Chain(Chain::default())
        } else {
            let Some(settings) = new_generator(section) else {
                let words = [(fill::KIND, section.into()), (fill::NAME, name.into())];
                return Err(named(errors::ERR_NO_SUCH_GENERATOR_OF_KIND, &words));
            };
            Item::Generator(settings)
        };
        self.add_item(section, name, item)
    }

    /// Adds an item to a section of the set, as one step of its history; refused where an item of the section has
    /// the name.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), String> {
        self.add_items(section, vec![(name.to_string(), item)])
    }

    /// Adds items to a section of the set, all as one step of its history; refused, adding none, where an item of
    /// the section has one of the names.
    pub fn add_items(&mut self, section: &str, items: Vec<(String, Item)>) -> Result<(), String> {
        let mut changed = self.setlist().clone();
        for (name, item) in items {
            changed
                .add_item(section, &name, item)
                .map_err(Refusal::into_message)?;
        }
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    /// Adds a new song at the default tempo, in the set's first scale where it has one, with a main track and a first
    /// scene, and turns to it.
    pub fn add_song(&mut self, name: &str) -> Result<(), String> {
        let scale = self.names_of(Section::SCALES).first().cloned();
        let instrument = Instrument::from_data(&new_instrument(TrackKind::Normal))
            .map_err(|problem| problem.message)?;
        let scene = named(
            names::MSG_NEW_SCENE_NAME,
            &[(fill::NUMBER, FIRST_NUMBER.into())],
        );
        let mut song = Song::blank(DEFAULT_TEMPO, &scene);
        song.set_scale(scale).map_err(Refusal::into_message)?;
        let main = numbered_name(names::MSG_NEW_MAIN_TRACK_WORD);
        let track = NewTrack {
            name: &main,
            place: None,
            kind: TrackKind::Normal,
        };
        song.add_track(&track, instrument);
        self.add_item(Section::SONGS, name, Item::Song(Box::new(song)))?;
        self.select_song(name);
        Ok(())
    }

    pub fn import_song(&mut self, imported: &ImportedSong) -> Result<(), String> {
        let setlist = add_imported(self.setlist(), imported)?;
        self.change_set(|held| *held = setlist);
        self.select_song(&imported.name);
        Ok(())
    }

    pub fn add_scale(&mut self, name: &str) -> Result<(), String> {
        let scale =
            NamedScale::of(NEW_SCALE_ROOT, Quality::MAJOR).map_err(|problem| problem.message)?;
        self.add_item(Section::SCALES, name, Item::Scale(scale))
    }

    pub fn add_groove(&mut self, name: &str) -> Result<(), String> {
        let groove = Groove::straight(NEW_GROOVE_CELLS);
        self.add_item(Section::GROOVES, name, Item::Groove(groove))
    }
}

/// A name made of a word and the first number, such as main-1.
fn numbered_name(word: &str) -> String {
    named(
        names::MSG_JOINED_NUMBERED_NAME,
        &[
            (fill::BASE, word.into()),
            (fill::NUMBER, FIRST_NUMBER.into()),
        ],
    )
}
