// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole set as it is stored: its settings, then its sections in the
//! order a file writes them, each a list of named items or left out: scales, patterns, every generator kind's section in
//! the order of the generator kinds' names, the chains, grooves, instruments, and the songs last. Each section is read in that
//! order, so that each can name what the ones before it hold.

use llamatron_math::Rational;
use llamatron_names::file_format::{
    FileLayout, Section, SetlistSetting, OPEN_GENERATOR_TYPES, VISUALIZER_NAMES,
};
use llamatron_names::fill;
use llamatron_strings::{errors, named};

use crate::file::corrections::{corrected, Correction};
use crate::file::data::Data;
use crate::file::layout::{as_object_layout, GENERATORS_OF_UNKNOWN_KIND};
use crate::file::migrations::migrated;
use crate::file::unknown_kinds::without_unknown_kinds;
use crate::objects::holder::{in_table, passed_over, Holder, SongFileError};
use crate::objects::instrument::Instrument;
use crate::objects::instrument_keys::HoldingTrack;
use crate::objects::named::{
    generator_setting_table, Chain, GeneratorSettings, Groove, NamedScale,
};
use crate::objects::pattern::Pattern;
use crate::objects::song::{sensible_visualizer, Song};
use crate::schema::tables::defaults;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::tables::limits::MAX_STEP_SIZE;
use crate::schema::tables::settings::SETLIST;
use crate::schema::validation::{written_length, Context, InvalidValue};
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// An item of one of the set's sections.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Scale(NamedScale),
    Pattern(Pattern),
    Generator(GeneratorSettings),
    Chain(Chain),
    Groove(Groove),
    Instrument(Instrument),
    Song(Box<Song>),
}

impl Item {
    fn to_data(&self) -> Data {
        match self {
            Item::Scale(scale) => scale.to_data(),
            Item::Pattern(pattern) => pattern.to_data(),
            Item::Generator(settings) => settings.to_data(),
            Item::Chain(chain) => chain.to_data(),
            Item::Groove(groove) => groove.to_data(),
            Item::Instrument(instrument) => instrument.to_data(),
            Item::Song(song) => song.to_data(),
        }
    }
}

/// A section: its name, and its items by name in order, or None where the file leaves it out.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedItems {
    pub section: &'static str,
    pub items: Option<Vec<(String, Item)>>,
}

impl NamedItems {
    fn has(&self, name: &str) -> bool {
        self.items
            .as_ref()
            .is_some_and(|items| items.iter().any(|(found, _)| found == name))
    }

    fn get(&self, name: &str) -> Option<&Item> {
        self.items
            .as_ref()?
            .iter()
            .find(|(found, _)| found == name)
            .map(|(_, item)| item)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Setlist {
    settings: Holder,
    sections: Vec<NamedItems>,
}

/// The set's sections, in the order a file writes them.
pub fn setlist_sections() -> Vec<&'static str> {
    let mut sections = vec![Section::SCALES, Section::PATTERNS];
    sections.extend(GENERATOR_REGISTRY.iter().map(|entry| entry.section));
    sections.extend([
        Section::CHAINS,
        Section::GROOVES,
        Section::INSTRUMENTS,
        Section::SONGS,
    ]);
    sections
}

fn kind_of_section(section: &str) -> Option<&'static str> {
    GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)
        .map(|entry| entry.name)
}

/// Hidden visualizers made sensible: the modes named, in the modes' order, or nothing for none.
fn sensible_hidden_visualizers(value: Option<&Data>) -> Option<Data> {
    let names = value.and_then(Data::as_list).unwrap_or(&[]).to_vec();
    let kept: Vec<Data> = VISUALIZER_NAMES
        .iter()
        .map(|name| Data::text(name))
        .filter(|name| names.contains(name))
        .collect();
    (!kept.is_empty()).then_some(Data::List(kept))
}

/// A generator order made sensible: each entry a one-key map of a generator's kind to its name, anything else left out.
fn sensible_generator_order(value: Option<&Data>) -> Option<Data> {
    let entries = value.and_then(Data::as_list).unwrap_or(&[]).to_vec();
    let kept: Vec<Data> = entries
        .into_iter()
        .filter(|entry| match entry.as_map() {
            Some([(Data::Text(kind), Data::Text(_))]) => {
                kind == FileLayout::CHAIN
                    || GENERATOR_REGISTRY.iter().any(|entry| entry.name == kind)
            }
            _ => false,
        })
        .collect();
    (!kept.is_empty()).then_some(Data::List(kept))
}

impl Setlist {
    /// The set a file's text holds, read: loaded, migrated, laid out as the objects read it, and every
    /// part checked in the order the file is read.
    pub fn read_text(text: &str) -> Result<Setlist, SongFileError> {
        let data = crate::file::data::loading::load(text)
            .map_err(|problem| SongFileError::plain(problem.0))?;
        Setlist::read_data(data)
    }

    /// A set from data laid out as a set file is, as a file's text reads to: migrated, then laid out as the objects are.
    pub fn read_data(data: Data) -> Result<Setlist, SongFileError> {
        let (moved, _) = migrated(data);
        let laid_out = as_object_layout(&moved)
            .map_err(|problem| SongFileError::at(&problem.section, problem.problem))?;
        Setlist::from_data(&laid_out)
    }

    /// A set from a file's text, with each value that cannot be used changed to the allowed value nearest it, or to its
    /// setting's default, each generator of an unknown kind left out with its uses, and the corrections made: none where
    /// the file reads as it is. Any other problem still refuses the file. The file itself is not changed.
    pub fn read_text_corrected(text: &str) -> Result<ReadSet, SongFileError> {
        let data = crate::file::data::loading::load(text)
            .map_err(|problem| SongFileError::plain(problem.0))?;
        let (moved, conversion) = migrated(data);
        let (known, mut corrections) = without_unknown_kinds(&moved);
        let laid_out = as_object_layout(&known)
            .map_err(|problem| SongFileError::at(&problem.section, problem.problem))?;
        let refusal = match Setlist::from_data(&laid_out) {
            Ok(setlist) => {
                return Ok(ReadSet {
                    setlist,
                    corrections,
                    conversion,
                })
            }
            Err(refusal) => refusal,
        };
        let (fixed, values) = corrected(&laid_out);
        if values.is_empty() {
            return Err(refusal);
        }
        corrections.extend(values.into_iter().map(Correction::Value));
        let setlist = Setlist::from_data(&fixed)?;
        Ok(ReadSet {
            setlist,
            corrections,
            conversion,
        })
    }

    pub fn from_data(data: &Data) -> Result<Setlist, SongFileError> {
        let data = if data.is_null() {
            Data::Map(Vec::new())
        } else {
            data.clone()
        };
        if !matches!(data, Data::Map(_)) {
            return Err(SongFileError::plain(errors::ERR_NOT_A_SETLIST.to_string()));
        }
        let sections = setlist_sections();
        let data = passed_over(&data, &|name| {
            in_table(SETLIST, name)
                || sections.contains(&name)
                || name == OPEN_GENERATOR_TYPES
                || name == GENERATORS_OF_UNKNOWN_KIND
        });
        let mut settings = Holder::read(SETLIST, &data, None, &[])
            .map_err(|problem| SongFileError::plain(problem.message))?;
        settings.put(
            SetlistSetting::VISUALIZER,
            sensible_visualizer(settings.get(SetlistSetting::VISUALIZER).cloned()),
        );
        settings.put(
            SetlistSetting::HIDDEN_VISUALIZERS,
            sensible_hidden_visualizers(settings.get(SetlistSetting::HIDDEN_VISUALIZERS)),
        );
        settings.put(
            SetlistSetting::GENERATOR_ORDER,
            sensible_generator_order(settings.get(SetlistSetting::GENERATOR_ORDER)),
        );
        let mut setlist = Setlist {
            settings,
            sections: sections
                .iter()
                .map(|section| NamedItems {
                    section,
                    items: None,
                })
                .collect(),
        };
        for place in 0..sections.len() {
            let section = sections[place];
            let Some(held) = data.get(section) else {
                continue;
            };
            if section == Section::GROOVES {
                checked_groove_names(held).map_err(|(name, problem)| {
                    SongFileError::at(&setlist.place(section, &name), problem)
                })?;
            }
            let mut items = Vec::new();
            for (name, item) in held.as_map().unwrap_or(&[]) {
                let name = name.as_written();
                let read = setlist.read_item(section, item).map_err(|problem| {
                    SongFileError::at(&setlist.place(section, &name), problem)
                })?;
                items.push((name, read));
            }
            setlist.sections[place].items = Some(items);
        }
        Ok(setlist)
    }

    fn place(&self, section: &str, name: &str) -> String {
        format!("{section} ({name})")
    }

    fn read_item(&self, section: &str, data: &Data) -> Result<Item, InvalidValue> {
        Ok(match section {
            Section::SCALES => Item::Scale(NamedScale::from_data(data)?),
            Section::PATTERNS => Item::Pattern(Pattern::from_data(data)?),
            Section::CHAINS => Item::Chain(Chain::from_data(data)?),
            Section::GROOVES => Item::Groove(Groove::from_data(data)?),
            Section::INSTRUMENTS => Item::Instrument(Instrument::from_data(data)?),
            Section::SONGS => Item::Song(Box::new(Song::from_data(data, self)?)),
            other => {
                let table = kind_of_section(other)
                    .and_then(generator_setting_table)
                    .unwrap_or(&[]);
                Item::Generator(GeneratorSettings::from_data(table, data)?)
            }
        })
    }

    fn section(&self, section: &str) -> Option<&NamedItems> {
        self.sections.iter().find(|items| items.section == section)
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// A section's items by name, in order; none for a section the file left out.
    pub fn items(&self, section: &str) -> &[(String, Item)] {
        self.section(section)
            .and_then(|items| items.items.as_deref())
            .unwrap_or(&[])
    }

    pub fn item(&self, section: &str, name: &str) -> Option<&Item> {
        self.section(section)?.get(name)
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, to change.
    pub fn pattern_mut(&mut self, name: &str) -> Option<&mut Pattern> {
        if let Some(instrument) = crate::objects::instrument_previews::preview_instrument(name) {
            return self.instrument_mut(instrument)?.preview_mut();
        }
        match self.item_mut(Section::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }

    /// A generator of its kind's section, by its name.
    pub fn generator(&self, section: &str, name: &str) -> Option<&GeneratorSettings> {
        match self.item(section, name)? {
            Item::Generator(settings) => Some(settings),
            _ => None,
        }
    }

    /// A chain, by its name.
    pub fn chain(&self, name: &str) -> Option<&Chain> {
        match self.item(Section::CHAINS, name)? {
            Item::Chain(chain) => Some(chain),
            _ => None,
        }
    }

    /// A groove of the set's own, by its name; a factory groove is not one.
    pub fn groove(&self, name: &str) -> Option<&Groove> {
        match self.item(Section::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    /// A song, by its name, to change.
    pub fn song_mut(&mut self, name: &str) -> Option<&mut Song> {
        match self.item_mut(Section::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// An instrument, by its name or by the key of one a track holds, to change.
    pub fn instrument_mut(&mut self, name: &str) -> Option<&mut Instrument> {
        if let Some(held) = HoldingTrack::of_key(name) {
            return self.song_mut(held.song)?.own_instrument_mut(held.track);
        }
        match self.item_mut(Section::INSTRUMENTS, name)? {
            Item::Instrument(instrument) => Some(instrument),
            _ => None,
        }
    }

    /// A scale of the set's own, by its name, to change.
    pub fn named_scale_mut(&mut self, name: &str) -> Option<&mut NamedScale> {
        match self.item_mut(Section::SCALES, name)? {
            Item::Scale(scale) => Some(scale),
            _ => None,
        }
    }

    /// A generator of its kind's section, by its name, to change.
    pub fn generator_mut(&mut self, section: &str, name: &str) -> Option<&mut GeneratorSettings> {
        match self.item_mut(section, name)? {
            Item::Generator(settings) => Some(settings),
            _ => None,
        }
    }

    /// A chain, by its name, to change.
    pub fn chain_mut(&mut self, name: &str) -> Option<&mut Chain> {
        match self.item_mut(Section::CHAINS, name)? {
            Item::Chain(chain) => Some(chain),
            _ => None,
        }
    }

    /// A groove of the set's own, by its name, to change.
    pub fn groove_mut(&mut self, name: &str) -> Option<&mut Groove> {
        match self.item_mut(Section::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    pub fn item_mut(&mut self, section: &str, name: &str) -> Option<&mut Item> {
        let held = self
            .sections
            .iter_mut()
            .find(|held| held.section == section)?;
        held.items
            .as_mut()?
            .iter_mut()
            .find(|(found, _)| found == name)
            .map(|(_, item)| item)
    }

    /// Add an item at the end of its section, which the set then holds even where its file left the section out.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) {
        if let Some(held) = self
            .sections
            .iter_mut()
            .find(|held| held.section == section)
        {
            held.items
                .get_or_insert_with(Vec::new)
                .push((name.to_string(), item));
        }
    }

    /// Set one of the set's own settings, or leave it out with None.
    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        self.settings.put(name, value);
    }

    /// The set's data as the objects write it: its settings, then each section the file had.
    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written();
        for section in &self.sections {
            if let Some(items) = &section.items {
                pairs.push((
                    Data::text(section.section),
                    Data::Map(
                        items
                            .iter()
                            .map(|(name, item)| (Data::text(name), item.to_data()))
                            .collect(),
                    ),
                ));
            }
        }
        Data::Map(pairs)
    }
}

/// Refuse a groove of the set's own named as a factory groove is, before any groove is read, with the name refused.
fn checked_groove_names(grooves: &Data) -> Result<(), (String, InvalidValue)> {
    for (name, _) in grooves.as_map().unwrap_or(&[]) {
        let name = name.as_written();
        if FACTORY_GROOVE_NAMES.contains(&name.as_str()) {
            let names = crate::schema::validation::listed(FACTORY_GROOVE_NAMES);
            let problem = named(
                errors::ERR_FACTORY_GROOVE_NAME,
                &[
                    (fill::NAME, name.as_str().into()),
                    (fill::NAMES, names.into()),
                ],
            );
            return Err((name, InvalidValue::new(problem)));
        }
    }
    Ok(())
}

/// A set read from a file's text, with the corrections its values took and what converting an older file changed.
pub struct ReadSet {
    pub setlist: Setlist,
    pub corrections: Vec<Correction>,
    pub conversion: crate::file::migrations::Conversion,
}

impl Context for Setlist {
    fn has_scale(&self, name: &str) -> bool {
        self.section(Section::SCALES)
            .is_some_and(|items| items.has(name))
    }
    fn has_pattern(&self, name: &str) -> bool {
        self.section(Section::PATTERNS)
            .is_some_and(|items| items.has(name))
    }
    fn is_drum_pattern(&self, name: &str) -> bool {
        matches!(self.item(Section::PATTERNS, name), Some(Item::Pattern(pattern)) if pattern.is_drum())
    }
    fn has_track(&self, _: &str) -> bool {
        false
    }
    fn has_instrument(&self, name: &str) -> bool {
        self.section(Section::INSTRUMENTS)
            .is_some_and(|items| items.has(name))
    }
    fn has_groove(&self, name: &str) -> bool {
        FACTORY_GROOVE_NAMES.contains(&name)
            || self
                .section(Section::GROOVES)
                .is_some_and(|items| items.has(name))
    }
    fn has_generator_named(&self, name: &str) -> bool {
        GENERATOR_REGISTRY
            .iter()
            .map(|entry| entry.section)
            .chain([Section::CHAINS])
            .any(|section| self.section(section).is_some_and(|items| items.has(name)))
    }
}

impl Setlist {
    pub fn song_names(&self) -> Vec<&str> {
        self.items(Section::SONGS)
            .iter()
            .map(|(name, _)| name.as_str())
            .collect()
    }

    pub fn song(&self, name: &str) -> Option<&Song> {
        match self.item(Section::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, None until one is made.
    pub fn pattern(&self, name: &str) -> Option<&Pattern> {
        if let Some(instrument) = crate::objects::instrument_previews::preview_instrument(name) {
            return self.instrument(instrument)?.preview();
        }
        match self.item(Section::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }

    /// The scale of a name, or the hidden chromatic scale on C a tonal preview pattern plays under, by its key.
    pub fn named_scale(&self, name: &str) -> Option<&NamedScale> {
        if name == crate::objects::instrument_previews::PREVIEW_SCALE_KEY {
            return crate::objects::instrument_previews::preview_scale();
        }
        match self.item(Section::SCALES, name)? {
            Item::Scale(scale) => Some(scale),
            _ => None,
        }
    }

    /// Every instrument that holds a sound, the set's by their names and then each song's by the tracks that hold them.
    pub fn sounding_instruments(&self) -> Vec<(&str, &Instrument)> {
        let mut found = Vec::new();
        for (name, item) in self.items(Section::INSTRUMENTS) {
            if let Item::Instrument(instrument) = item {
                found.push((name.as_str(), instrument));
            }
        }
        for song in self
            .song_names()
            .into_iter()
            .filter_map(|name| self.song(name))
        {
            found.extend(song.sounding_instruments());
        }
        found
    }

    /// An instrument, by its name or by the key of one a track holds.
    pub fn instrument(&self, name: &str) -> Option<&Instrument> {
        if let Some(held) = HoldingTrack::of_key(name) {
            return self.song(held.song)?.track(held.track)?.own_instrument();
        }
        match self.item(Section::INSTRUMENTS, name)? {
            Item::Instrument(instrument) => Some(instrument),
            _ => None,
        }
    }

    pub fn step_size(&self) -> Rational {
        let written = self
            .stored_value(SetlistSetting::STEP_SIZE)
            .cloned()
            .unwrap_or(Data::text(defaults::DEFAULT_STEP_SIZE));
        written_length(&written, Rational::whole(MAX_STEP_SIZE as i128))
            .unwrap_or(Rational::new(1, FALLBACK_STEP_DENOMINATOR))
    }

    /// How long each step of a pattern is: its own step size, or else the set's.
    pub fn pattern_step_size(&self, pattern: &Pattern) -> Rational {
        pattern.step_size().unwrap_or_else(|| self.step_size())
    }

    /// How long one pass through a pattern lasts: its steps times its step size, whatever the steps hold.
    pub fn pattern_length(&self, pattern: &Pattern) -> Rational {
        Rational::whole(pattern.step_count()) * self.pattern_step_size(pattern)
    }

    pub fn default_octave(&self) -> i64 {
        self.settings
            .whole_or(SetlistSetting::DEFAULT_OCTAVE, defaults::DEFAULT_OCTAVE)
    }

    pub fn default_drum_octave(&self) -> i64 {
        self.settings.whole_or(
            SetlistSetting::DEFAULT_DRUM_OCTAVE,
            defaults::DEFAULT_DRUM_OCTAVE,
        )
    }
}

/// The step size a set falls back on where its own cannot be read, a sixteenth.
const FALLBACK_STEP_DENOMINATOR: i128 = 16;
