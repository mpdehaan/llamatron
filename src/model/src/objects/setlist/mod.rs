// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole set as it is stored: its settings, then its sections in the
//! order a file writes them, each a list of named items or left out: scales, patterns, every generator kind's section in
//! the order of the generator kinds' names, the chains, grooves, instruments, and the songs last. Each section is read in that
//! order, so that each can name what the ones before it hold.

pub mod rows;

use llamatron_description::refusal::Refusal;
use llamatron_description::value::Value;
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
use crate::objects::fracturing::Fracturing;
use crate::objects::generators::{generator_setting_table, GeneratorSettings};
use crate::objects::holder::{in_table, passed_over, Holder, SongFileError};
use crate::objects::instrument::Instrument;
use crate::objects::instrument_keys::HoldingTrack;
use crate::objects::instrument_previews::preview_scale_instrument;
use crate::objects::named::{Chain, Groove, NamedScale};
use crate::objects::named_list::{copy_named, move_named, sort_named};
use crate::objects::naming::{is_taken, unique_name};
use crate::objects::pattern::Pattern;
use crate::objects::rename::{rename_named, step_kind, Rename};
use crate::objects::song::{sensible_visualizer, Song};
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::defaults;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::tables::limits::MAX_STEP_SIZE;
use crate::schema::tables::settings::{Described, SETLIST, TEXT_DESCRIBED};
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
    sections.extend([Section::CHAINS, Section::GROOVES, Section::SONGS]);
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

    /// A set that holds nothing: no settings, no songs and no items.
    pub fn empty() -> Result<Setlist, SongFileError> {
        Setlist::from_data(&Data::Null)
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

    fn stored_value(&self, name: &str) -> Option<&Data> {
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

    /// A track's instrument, by its key, to change.
    pub fn instrument_mut(&mut self, key: &str) -> Option<&mut Instrument> {
        let held = HoldingTrack::of_key(key)?;
        self.song_mut(held.song)?.own_instrument_mut(held.track)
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

    /// Add an item at the end of its section, which the set then holds even where its file left the section out;
    /// refused where an item of the section has the name.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), Refusal> {
        if is_taken(name, &self.names_in(section)) {
            let words = [(fill::NAME, name.into())];
            return Err(Refusal::new(named(errors::ERR_NAMED_TWICE, &words)));
        }
        if let Some(held) = self
            .sections
            .iter_mut()
            .find(|held| held.section == section)
        {
            held.items
                .get_or_insert_with(Vec::new)
                .push((name.to_string(), item));
        }
        Ok(())
    }

    /// A name free in a section of the set: the name wanted where no item has it, else counted up from it.
    pub fn free_name(&self, section: &str, wanted: &str) -> String {
        unique_name(wanted, &self.names_in(section))
    }

    /// The names of a section's items.
    fn names_in(&self, section: &str) -> Vec<&str> {
        self.items(section)
            .iter()
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// Adds a new song of no tracks and no scenes after the others, at a tempo; refused where a song has the name.
    pub fn add_song(&mut self, name: &str, tempo: i64) -> Result<(), Refusal> {
        let song = Song::at_tempo(tempo);
        self.add_item(Section::SONGS, name, Item::Song(Box::new(song)))
    }

    /// Checks every setting that names another item, as reading the set does, after a change that may name one the set
    /// no longer holds; the refusal's text where one does.
    pub fn check_references(&self) -> Result<(), String> {
        Setlist::from_data(&self.to_data())
            .map(|_| ())
            .map_err(|problem| problem.message)
    }

    /// Gives every clip of a song a pattern of its own, and names the copies made: the first clip to play a pattern,
    /// reading the scenes from the top and each scene's tracks in the file's order, keeps it, and every later clip that
    /// plays it plays a copy, named as a duplicate is and kept in the pattern's group. A pattern a clip names twice in its
    /// own list stays one pattern there.
    pub fn fracture(&mut self, song: &str) -> Vec<String> {
        let taken = self
            .items(Section::PATTERNS)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        let mut fracturing = Fracturing::of(taken);
        if let Some(held) = self.song_mut(song) {
            held.fracture_clips(&mut fracturing);
        }
        let copies = fracturing.copies();
        for (old, new) in &copies {
            self.copy_item(Section::PATTERNS, old, new);
        }
        copies.into_iter().map(|(_, new)| new).collect()
    }

    /// Renames an item of one of the set's sections, keeping its place, and everything that names it follows: the
    /// Generators page's order and every chain for a generator or a chain, and every song.
    pub fn rename_item(&mut self, section: &str, old: &str, new: &str) {
        if let Some(items) = self.section_items_mut(section) {
            rename_named(items, old, new);
        }
        let rename = Rename { section, old, new };
        if let Some(kind) = rename.step_kind() {
            self.follow_in_steps(kind, &rename);
        }
        for item in self.items_mut(Section::SONGS) {
            if let Item::Song(song) = item {
                song.follow_rename(&rename);
            }
        }
    }

    /// Adds a copy of an item of a section at its end under a new name; a generator's copy comes straight after what it
    /// copies in the Generators page's order, where the set keeps one.
    pub fn copy_item(&mut self, section: &str, name: &str, new: &str) {
        if let Some(items) = self.section_items_mut(section) {
            copy_named(items, name, new);
        }
        let Some(kind) = step_kind(section) else {
            return;
        };
        if let Some(Data::List(order)) = self.settings.value_mut(SetlistSetting::GENERATOR_ORDER) {
            let step = |named: &str| Data::Map(vec![(Data::text(kind), Data::text(named))]);
            order.retain(|each| *each != step(new));
            if let Some(place) = order.iter().position(|each| *each == step(name)) {
                order.insert(place + 1, step(new));
            }
        }
    }

    /// Takes an item out of a section; a generator or a chain goes out of every chain's steps and every song's lists of
    /// generators as well.
    pub fn remove_item(&mut self, section: &str, name: &str) {
        if let Some(items) = self.section_items_mut(section) {
            items.retain(|(each, _)| each != name);
        }
        let Some(kind) = step_kind(section) else {
            return;
        };
        for item in self.items_mut(Section::CHAINS) {
            if let Item::Chain(chain) = item {
                chain.forget_step(kind, name);
            }
        }
        for item in self.items_mut(Section::SONGS) {
            if let Item::Song(song) = item {
                song.forget_generator(name);
            }
        }
    }

    /// Renames a track of a song, and every generator of the set that names it follows.
    pub fn rename_track(&mut self, song: &str, old: &str, new: &str) {
        if let Some(held) = self.song_mut(song) {
            held.rename_track(old, new);
        }
        let rename = Rename {
            section: Section::TRACKS,
            old,
            new,
        };
        for entry in GENERATOR_REGISTRY {
            for item in self.items_mut(entry.section) {
                if let Item::Generator(settings) = item {
                    settings.follow_track_rename(entry.name, &rename);
                }
            }
        }
    }

    /// The groups the patterns stand in, by name, as many times as patterns name them.
    pub fn pattern_groups(&self) -> Vec<String> {
        self.items(Section::PATTERNS)
            .iter()
            .filter_map(|(_, item)| match item {
                Item::Pattern(pattern) => pattern.group(),
                _ => None,
            })
            .collect()
    }

    /// Moves every pattern of a group into the group under its new name.
    pub fn rename_pattern_group(&mut self, old: &str, new: &str) {
        for item in self.items_mut(Section::PATTERNS) {
            if let Item::Pattern(pattern) = item {
                if pattern.group().as_deref() == Some(old) {
                    pattern.set_group(Some(new));
                }
            }
        }
    }

    /// Follows the rename of a generator or a chain, named by a kind, through the Generators page's order and every
    /// chain's steps.
    fn follow_in_steps(&mut self, kind: &str, rename: &Rename<'_>) {
        if let Some(Data::List(order)) = self.settings.value_mut(SetlistSetting::GENERATOR_ORDER) {
            for step in order.iter_mut() {
                rename.follow_in_step(step, kind);
            }
        }
        for item in self.items_mut(Section::CHAINS) {
            if let Item::Chain(chain) = item {
                chain.follow_rename(kind, rename);
            }
        }
    }

    /// A section's items, to change; none for a section the file left out.
    fn items_mut(&mut self, section: &str) -> impl Iterator<Item = &mut Item> {
        self.section_items_mut(section)
            .into_iter()
            .flatten()
            .map(|(_, item)| item)
    }

    /// A section's list of items by name, to change; None for a section the file left out.
    fn section_items_mut(&mut self, section: &str) -> Option<&mut Vec<(String, Item)>> {
        let held = self
            .sections
            .iter_mut()
            .find(|held| held.section == section)?;
        held.items.as_mut()
    }

    /// Moves an item of a section up or down the section, as Move mode carries it; false where it would pass either end.
    pub fn move_item(&mut self, section: &str, place: usize, offset: i64) -> bool {
        let Some(items) = self.section_items_mut(section) else {
            return false;
        };
        move_named(items, place, offset)
    }

    /// Sorts a section's items by name for good.
    pub fn sort_section(&mut self, section: &str) {
        if let Some(items) = self.section_items_mut(section) {
            sort_named(items);
        }
    }

    /// The set's data as the objects write it: its settings, then each section the file had.
    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written_without(&self.names_at_default());
        for section in &self.sections {
            if let Some(items) = section.items.as_ref().filter(|items| !items.is_empty()) {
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
    fn pattern_kind(&self, name: &str) -> Option<TrackKind> {
        match self.item(Section::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern.kind()),
            _ => None,
        }
    }
    fn has_track(&self, _: &str) -> bool {
        false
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
        if let Some(instrument) = preview_scale_instrument(name) {
            return self.instrument(instrument)?.preview_scale();
        }
        match self.item(Section::SCALES, name)? {
            Item::Scale(scale) => Some(scale),
            _ => None,
        }
    }

    /// Every instrument that has a sound, by its track, song by song.
    pub fn sounding_instruments(&self) -> Vec<(&str, &Instrument)> {
        let mut found = Vec::new();
        for song in self
            .song_names()
            .into_iter()
            .filter_map(|name| self.song(name))
        {
            found.extend(song.sounding_instruments());
        }
        found
    }

    /// A track's instrument, by its key.
    pub fn instrument(&self, key: &str) -> Option<&Instrument> {
        let held = HoldingTrack::of_key(key)?;
        let track = self.song(held.song)?.track(held.track)?;
        Some(track.own_instrument())
    }

    /// How long each step of a pattern is, as the set writes it; None where the file leaves it out.
    pub fn own_step_size(&self) -> Option<String> {
        self.text(SetlistSetting::STEP_SIZE)
    }

    /// How long each step of a pattern is, as the File page shows it: the set's own, else the default.
    pub fn step_size_name(&self) -> String {
        self.own_step_size()
            .unwrap_or_else(|| defaults::DEFAULT_STEP_SIZE.to_string())
    }

    pub fn set_step_size(&mut self, size: Option<String>) -> Result<(), Refusal> {
        self.put(SetlistSetting::STEP_SIZE, Data::optional_text(size))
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

    /// The octave a melodic note is entered in; None where the file leaves it out.
    pub fn own_default_octave(&self) -> Option<i64> {
        self.whole(SetlistSetting::DEFAULT_OCTAVE)
    }

    pub fn default_octave(&self) -> i64 {
        self.own_default_octave()
            .unwrap_or(defaults::DEFAULT_OCTAVE)
    }

    pub fn set_default_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal> {
        self.put(SetlistSetting::DEFAULT_OCTAVE, Data::optional_whole(octave))
    }

    /// The octave a drum note is entered in; None where the file leaves it out.
    pub fn own_default_drum_octave(&self) -> Option<i64> {
        self.whole(SetlistSetting::DEFAULT_DRUM_OCTAVE)
    }

    pub fn default_drum_octave(&self) -> i64 {
        self.own_default_drum_octave()
            .unwrap_or(defaults::DEFAULT_DRUM_OCTAVE)
    }

    pub fn set_default_drum_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal> {
        self.put(
            SetlistSetting::DEFAULT_DRUM_OCTAVE,
            Data::optional_whole(octave),
        )
    }

    pub fn title(&self) -> Option<String> {
        self.text(SetlistSetting::TITLE)
    }

    pub fn set_title(&mut self, title: Option<String>) -> Result<(), Refusal> {
        self.put(SetlistSetting::TITLE, Data::optional_text(title))
    }

    pub fn author(&self) -> Option<String> {
        self.text(SetlistSetting::AUTHOR)
    }

    pub fn set_author(&mut self, author: Option<String>) -> Result<(), Refusal> {
        self.put(SetlistSetting::AUTHOR, Data::optional_text(author))
    }

    pub fn description(&self) -> Option<String> {
        self.text(SetlistSetting::DESCRIPTION)
    }

    pub fn set_description(&mut self, description: Option<String>) -> Result<(), Refusal> {
        self.put(
            SetlistSetting::DESCRIPTION,
            Data::optional_text(description),
        )
    }

    /// The set's Notes, as one text of lines.
    pub fn notes(&self) -> Option<String> {
        self.text(SetlistSetting::NOTES)
    }

    pub fn set_notes(&mut self, notes: Option<String>) -> Result<(), Refusal> {
        self.put(SetlistSetting::NOTES, Data::optional_text(notes))
    }

    /// Whether a save under another name is kept from the set's own file; None where the file leaves it out.
    pub fn own_protected(&self) -> Option<bool> {
        match self.stored_value(SetlistSetting::PROTECTED)? {
            Data::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    pub fn is_protected(&self) -> bool {
        self.own_protected() == Some(true)
    }

    pub fn set_protected(&mut self, protected: Option<bool>) -> Result<(), Refusal> {
        self.put(SetlistSetting::PROTECTED, protected.map(Data::Bool))
    }

    /// How octaves are numbered on the pages; None where the file leaves it out.
    pub fn own_octave_labels(&self) -> Option<String> {
        self.text(SetlistSetting::OCTAVE_LABELS)
    }

    pub fn octave_labels(&self) -> String {
        self.own_octave_labels()
            .unwrap_or_else(|| defaults::DEFAULT_OCTAVE_LABELS.to_string())
    }

    pub fn set_octave_labels(&mut self, labels: Option<String>) -> Result<(), Refusal> {
        self.put(SetlistSetting::OCTAVE_LABELS, Data::optional_text(labels))
    }

    /// The visualizer Arrange shows where a song chooses none.
    pub fn visualizer(&self) -> Option<String> {
        self.text(SetlistSetting::VISUALIZER)
    }

    /// Stores a visualizer by its name, or nothing where the name is not a visualizer's.
    pub fn set_visualizer(&mut self, visualizer: Option<String>) -> Result<(), Refusal> {
        let known = sensible_visualizer(Data::optional_text(visualizer));
        self.put(SetlistSetting::VISUALIZER, known)
    }

    /// The visualizers Arrange leaves out, in the visualizers' own order; None where it leaves out none.
    pub fn hidden_visualizers(&self) -> Option<Vec<String>> {
        self.stored_value(SetlistSetting::HIDDEN_VISUALIZERS)
            .and_then(Data::as_list)
            .map(|names| names.iter().filter_map(Data::as_text).collect())
    }

    /// Stores the visualizers to leave out, each a visualizer's name, in the visualizers' own order.
    pub fn set_hidden_visualizers(&mut self, names: Option<Vec<String>>) -> Result<(), Refusal> {
        let listed = Data::listed(names);
        self.put(
            SetlistSetting::HIDDEN_VISUALIZERS,
            sensible_hidden_visualizers(listed.as_ref()),
        )
    }

    /// What a clip does when it ends where it says nothing; None where the file leaves it out.
    pub fn own_default_follow_action(&self) -> Option<String> {
        self.text(SetlistSetting::DEFAULT_FOLLOW_ACTION)
    }

    pub fn default_follow_action(&self) -> String {
        self.own_default_follow_action()
            .unwrap_or_else(|| defaults::DEFAULT_FOLLOW_ACTION.to_string())
    }

    pub fn set_default_follow_action(&mut self, action: Option<String>) -> Result<(), Refusal> {
        self.put(
            SetlistSetting::DEFAULT_FOLLOW_ACTION,
            Data::optional_text(action),
        )
    }

    fn text(&self, name: &str) -> Option<String> {
        self.stored_value(name).and_then(Data::as_text)
    }

    fn whole(&self, name: &str) -> Option<i64> {
        self.stored_value(name).and_then(Data::as_i64)
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings
            .put_checked(name, value)
            .map_err(Refusal::from)
    }
}

/// The step size a set falls back on where its own cannot be read, a sixteenth.
const FALLBACK_STEP_DENOMINATOR: i128 = 16;

/// Every field of the setlist, in the order the enum lists them.
const EVERY_FIELD: [SetField; 12] = [
    SetField::Author,
    SetField::DefaultDrumOctave,
    SetField::DefaultFollowAction,
    SetField::DefaultOctave,
    SetField::Description,
    SetField::HiddenVisualizers,
    SetField::Notes,
    SetField::OctaveLabels,
    SetField::Protected,
    SetField::StepSize,
    SetField::Title,
    SetField::Visualizer,
];

/// A typed key for each of the set's settings that the File page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetField {
    Author,
    DefaultDrumOctave,
    DefaultFollowAction,
    DefaultOctave,
    Description,
    HiddenVisualizers,
    Notes,
    OctaveLabels,
    Protected,
    StepSize,
    Title,
    Visualizer,
}

impl SetField {
    /// The setting's value through the set's own getters and setter.
    pub fn value(self) -> Value<Setlist> {
        match self {
            SetField::Author => Value::held(Setlist::author, Setlist::set_author),
            SetField::DefaultDrumOctave => Value::of(
                Setlist::own_default_drum_octave,
                Setlist::set_default_drum_octave,
                Setlist::default_drum_octave,
            ),
            SetField::DefaultFollowAction => Value::of(
                Setlist::own_default_follow_action,
                Setlist::set_default_follow_action,
                Setlist::default_follow_action,
            ),
            SetField::DefaultOctave => Value::of(
                Setlist::own_default_octave,
                Setlist::set_default_octave,
                Setlist::default_octave,
            ),
            SetField::Description => Value::held(Setlist::description, Setlist::set_description),
            SetField::HiddenVisualizers => {
                Value::held(Setlist::hidden_visualizers, Setlist::set_hidden_visualizers)
            }
            SetField::Notes => Value::held(Setlist::notes, Setlist::set_notes),
            SetField::OctaveLabels => Value::of(
                Setlist::own_octave_labels,
                Setlist::set_octave_labels,
                Setlist::octave_labels,
            ),
            SetField::Protected => Value::of(
                Setlist::own_protected,
                Setlist::set_protected,
                Setlist::is_protected,
            ),
            SetField::StepSize => Value::of(
                Setlist::own_step_size,
                Setlist::set_step_size,
                Setlist::step_size_name,
            ),
            SetField::Title => Value::held(Setlist::title, Setlist::set_title),
            SetField::Visualizer => Value::held(Setlist::visualizer, Setlist::set_visualizer),
        }
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = self.file_name();
        let found = SETLIST.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }

    fn file_name(self) -> &'static str {
        match self {
            SetField::Author => SetlistSetting::AUTHOR,
            SetField::DefaultDrumOctave => SetlistSetting::DEFAULT_DRUM_OCTAVE,
            SetField::DefaultFollowAction => SetlistSetting::DEFAULT_FOLLOW_ACTION,
            SetField::DefaultOctave => SetlistSetting::DEFAULT_OCTAVE,
            SetField::Description => SetlistSetting::DESCRIPTION,
            SetField::HiddenVisualizers => SetlistSetting::HIDDEN_VISUALIZERS,
            SetField::Notes => SetlistSetting::NOTES,
            SetField::OctaveLabels => SetlistSetting::OCTAVE_LABELS,
            SetField::Protected => SetlistSetting::PROTECTED,
            SetField::StepSize => SetlistSetting::STEP_SIZE,
            SetField::Title => SetlistSetting::TITLE,
            SetField::Visualizer => SetlistSetting::VISUALIZER,
        }
    }
}

impl Setlist {
    /// A copy holding only the set's own settings, none of what it holds under it, for working out what
    /// its settings play: no setting's default depends on what it holds.
    pub fn with_settings_only(&self) -> Setlist {
        Setlist {
            settings: self.settings.clone(),
            sections: Vec::new(),
        }
    }

    /// The names in the file of the settings held at the value the object plays with them left out, judged on a copy of
    /// its settings alone, whose defaults its children do not change.
    fn names_at_default(&self) -> Vec<&'static str> {
        let settings_only = self.with_settings_only();
        EVERY_FIELD
            .iter()
            .filter(|field| field.value().is_at_default(&settings_only))
            .map(|field| field.file_name())
            .collect()
    }
}
