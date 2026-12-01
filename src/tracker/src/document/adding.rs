// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The document's new named things: a generator, a song, an imported song, a scale and a groove.

use llamatron_importers::writing::{add_imported, ImportedSong};
use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::unique_name;
use llamatron_model::schema::tables::defaults::DEFAULT_TEMPO;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::file_format::{ChipDirection, Quality};
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{named, names};

use crate::document::named::with_item;
use crate::document::Document;

/// The cells of a new groove: one bar of sixteenths.
const NEW_GROOVE_CELLS: usize = 16;
/// What a new scale is: C major.
const NEW_SCALE_ROOT: &str = "C";
const FIRST_NUMBER: i64 = 1;

impl Document {
    /// Add a generator of a section with the settings a new one starts with: a chain
    /// with no steps, an arpeggiator playing up, and any other kind with nothing set.
    pub fn add_generator(&mut self, section: &str, name: &str) -> Result<(), String> {
        let item = if section == Section::CHAINS {
            Data::List(Vec::new())
        } else if section == generator_names::ARPS {
            Data::Map(vec![(
                Data::text(generator_names::ORDER),
                Data::text(ChipDirection::UP),
            )])
        } else {
            Data::Map(Vec::new())
        };
        self.edit_data(|data| {
            let mut data = data.clone();
            let mut items = data.get(section).cloned().unwrap_or(Data::Map(Vec::new()));
            if let Data::Map(pairs) = &mut items {
                pairs.push((Data::text(name), item));
            }
            data.set(section, items);
            data
        })
    }

    /// Add a song with its first track and scene at the end of the set, in the set's first scale, and make it current.
    /// Add a song of a main track, main1, and a drum track, drum1, each with an instrument of its own named after it or
    /// counted up where taken, and one scene, and make it current, as one step to undo.
    pub fn add_song(
        &mut self,
        name: &str,
        main_instrument: Data,
        drum_instrument: Data,
    ) -> Result<(), String> {
        use llamatron_model::schema::tables::file_format::TrackSetting;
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
        let first_of = |word: &str| {
            named(
                names::MSG_JOINED_NUMBERED_NAME,
                &[
                    (fill::BASE, word.into()),
                    (fill::NUMBER, FIRST_NUMBER.into()),
                ],
            )
        };
        let (main, drum) = (
            first_of(names::MSG_NEW_MAIN_TRACK_WORD),
            first_of(names::MSG_NEW_DRUM_TRACK_WORD),
        );
        let mut taken = self.names_of(Section::INSTRUMENTS);
        let main_instrument_name = unique_name(&main, &taken);
        taken.push(main_instrument_name.clone());
        let drum_instrument_name = unique_name(&drum, &taken);
        let track = |instrument: &str, drum: bool| {
            let mut settings = vec![(Data::text(TrackSetting::INSTRUMENT), Data::text(instrument))];
            if drum {
                settings.insert(0, (Data::text(TrackSetting::DRUM), Data::Bool(true)));
            }
            Data::Map(settings)
        };
        let scene = named(
            names::MSG_NEW_SCENE_NAME,
            &[(fill::NUMBER, FIRST_NUMBER.into())],
        );
        song.push((Data::text(Section::DRAWS), Data::Map(Vec::new())));
        song.push((
            Data::text(Section::TRACKS),
            Data::Map(vec![
                (Data::text(&main), track(&main_instrument_name, false)),
                (Data::text(&drum), track(&drum_instrument_name, true)),
            ]),
        ));
        song.push((
            Data::text(Section::SCENES),
            Data::List(vec![Data::Map(vec![(
                Data::text(file_format::FileLayout::NAME),
                Data::text(&scene),
            )])]),
        ));
        let song = Data::Map(song);
        self.edit_data(|data| {
            let with_main = with_item(
                data,
                Section::INSTRUMENTS,
                &main_instrument_name,
                main_instrument,
            );
            let with_drum = with_item(
                &with_main,
                Section::INSTRUMENTS,
                &drum_instrument_name,
                drum_instrument,
            );
            with_item(&with_drum, Section::SONGS, name, song)
        })?;
        self.select_song(name);
        Ok(())
    }

    /// Add a song the MIDI import made, with its instruments, scales and patterns, as one change, and make it current.
    pub fn import_song(&mut self, imported: &ImportedSong) -> Result<(), String> {
        let setlist = add_imported(self.get_setlist(), imported)?;
        self.change_set(|held| *held = setlist);
        self.select_song(&imported.name);
        Ok(())
    }

    /// Add a C major scale under a name.
    pub fn add_scale(&mut self, name: &str) -> Result<(), String> {
        let scale = Data::Map(vec![
            (
                Data::text(file_format::ScaleSetting::ROOT),
                Data::text(NEW_SCALE_ROOT),
            ),
            (
                Data::text(file_format::ScaleSetting::TYPE),
                Data::text(Quality::MAJOR),
            ),
        ]);
        self.edit_data(|data| with_item(data, Section::SCALES, name, scale))
    }

    /// Add a straight groove of one bar of sixteenths under a name.
    pub fn add_groove(&mut self, name: &str) -> Result<(), String> {
        let groove = Data::Map(vec![(
            Data::text(file_format::GrooveSetting::CELLS),
            Data::List(vec![Data::Whole(0); NEW_GROOVE_CELLS]),
        )]);
        self.edit_data(|data| with_item(data, Section::GROOVES, name, groove))
    }
}
