// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds generators, songs, scales and grooves to the set.

use llamatron_importers::writing::{add_imported, ImportedSong};
use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::arp::{ArpOrder, ArpSettings};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::named::{Chain, Groove, NamedScale};
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::DEFAULT_TEMPO;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format::{Quality, Section};
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{errors, named, names};

use crate::document::named::with_item;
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
        self.change_set(|setlist| setlist.add_item(section, name, item));
        Ok(())
    }

    pub fn add_song(&mut self, name: &str) -> Result<(), String> {
        use llamatron_names::file_format::TrackSetting;
        let scale = self.names_of(Section::SCALES).first().cloned();
        let mut song = vec![(
            Data::text(file_format::SongSetting::TEMPO),
            Data::whole(DEFAULT_TEMPO),
        )];
        if let Some(scale) = scale {
            song.push((
                Data::text(file_format::SongSetting::SCALE),
                Data::text(&scale),
            ));
        }
        let numbered_name = |word: &str| {
            named(
                names::MSG_JOINED_NUMBERED_NAME,
                &[
                    (fill::BASE, word.into()),
                    (fill::NUMBER, FIRST_NUMBER.into()),
                ],
            )
        };
        let main = numbered_name(names::MSG_NEW_MAIN_TRACK_WORD);
        let main_track = Data::map_of(vec![(
            TrackSetting::INSTRUMENT,
            new_instrument(TrackKind::Normal),
        )]);
        let scene = named(
            names::MSG_NEW_SCENE_NAME,
            &[(fill::NUMBER, FIRST_NUMBER.into())],
        );
        song.push((Data::text(Section::DRAWS), Data::Map(Vec::new())));
        song.push((
            Data::text(Section::TRACKS),
            Data::Map(vec![(Data::text(&main), main_track)]),
        ));
        song.push((
            Data::text(Section::SCENES),
            Data::List(vec![Data::Map(vec![(
                Data::text(file_format::FileLayout::NAME),
                Data::text(&scene),
            )])]),
        ));
        let song = Data::Map(song);
        self.edit_data(|data| with_item(data, Section::SONGS, name, song))?;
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
        self.change_set(|setlist| setlist.add_item(Section::SCALES, name, Item::Scale(scale)));
        Ok(())
    }

    pub fn add_groove(&mut self, name: &str) -> Result<(), String> {
        let groove = Groove::straight(NEW_GROOVE_CELLS);
        self.change_set(|setlist| setlist.add_item(Section::GROOVES, name, Item::Groove(groove)));
        Ok(())
    }
}
