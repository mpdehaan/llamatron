// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole set as it is stored: its settings, then its sections in the
//! order a file writes them, each a list of named items or left out: scales, patterns, every generator kind's section in
//! the order of the generator kinds' names, the chains, grooves, instruments, and the songs last. Each section is read in that
//! order, so that each can name what the ones before it hold.

mod generator_order;
mod list_actions;
pub(crate) mod settings;
#[cfg(test)]
mod tests;
pub mod uses;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::listing::move_in_list;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use self::generator_order::order_step;
pub use self::list_actions::UsedItemDeletion;
pub use self::settings::{
    AUTHOR, DEFAULT_DRUM_OCTAVE, DEFAULT_FOLLOW_ACTION, DEFAULT_OCTAVE, DEFAULT_STEP_SIZE,
    DESCRIPTION, GENERATOR_ORDER, HIDDEN_VISUALIZERS, NOTES, OCTAVE_LABELS, PROTECTED, REAL_TIME,
    STEP_SIZE, TITLE, VERSION, VISUALIZER,
};
use crate::constants::problem_keys;
use crate::file::constants::file_format::{FileLayout, SetSectionWords};
use crate::file::layout::as_object_layout;
use crate::file::migrations::migrated;
use crate::file::unknown_kinds::without_unknown_kinds;
use crate::objects::choices::visualizer::Visualizer;
use crate::objects::fracturing::PatternCopies;
use crate::objects::generators::GeneratorSettings;
use crate::objects::instrument::{Instrument, InstrumentContext};
use crate::objects::instrument_owner::InstrumentOwner;
use crate::objects::instrument_previews::preview_scale_instrument;
use crate::objects::named::{Chain, Groove, NamedScale};
use crate::objects::named_list::{copy_named, sort_named};
use crate::objects::naming::{is_taken, unique_name};
use crate::objects::pattern::{self, Pattern, GROUP};
use crate::objects::rename::{rename_named, step_kind, Rename};
use crate::objects::song::Song;
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::validation::KnownNames;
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
pub(crate) struct NamedItems {
    pub(crate) section: &'static str,
    pub(crate) items: Option<Vec<(String, Item)>>,
}

impl NamedItems {
    fn has(&self, name: &str) -> bool {
        self.items.as_ref().is_some_and(|items| items.iter().any(|(found, _)| found == name))
    }

    fn get(&self, name: &str) -> Option<&Item> {
        self.items.as_ref()?.iter().find(|(found, _)| found == name).map(|(_, item)| item)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Setlist {
    settings: Settings,
    sections: Vec<NamedItems>,
}

/// A refusal of a set file's data, with where in the file it was.
#[derive(Clone, Debug, PartialEq)]
pub struct SongFileError {
    pub message: String,
}

impl SongFileError {
    /// A value refused at a place in the file.
    pub(crate) fn at(place: &str, problem: NearestValueError) -> SongFileError {
        let problem = problem.error.into_message();
        let fields = [(problem_keys::WHERE, place.into()), (problem_keys::PROBLEM, problem.into())];
        SongFileError { message: named(errors::ERR_AT, &fields) }
    }

    pub(crate) fn plain(message: String) -> SongFileError {
        SongFileError { message }
    }
}

/// The set's sections, in the order a file writes them.
pub(crate) fn setlist_sections() -> Vec<&'static str> {
    let mut sections = vec![SetSectionWords::SCALES, SetSectionWords::PATTERNS];
    sections.extend(GENERATOR_REGISTRY.iter().map(|entry| entry.section));
    sections.extend([SetSectionWords::CHAINS, SetSectionWords::GROOVES, SetSectionWords::SONGS]);
    sections
}

/// The sections of the set's generators and chains, in the order a file writes them.
pub fn generator_sections() -> impl Iterator<Item = &'static str> {
    GENERATOR_REGISTRY.iter().map(|entry| entry.section).chain([SetSectionWords::CHAINS])
}

fn kind_of_section(section: &str) -> Option<&'static str> {
    GENERATOR_REGISTRY.iter().find(|entry| entry.section == section).map(|entry| entry.name)
}

/// The set's settings read from a file's data, its hidden visualizers put in the visualizers' order and its Generators
/// page's order keeping only the steps it can name.
fn settings_read(data: &Data) -> Result<Settings, ValueError> {
    let mut set = Setlist::of(Setlist::layout().settings_of(data));
    let order = sensible_generator_order(set.own(&GENERATOR_ORDER).as_ref());
    set.set(&GENERATOR_ORDER, order)?;
    set.set_hidden_visualizers(set.own(&HIDDEN_VISUALIZERS))?;
    Ok(set.settings)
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
    /// The set a file's text holds, read.
    pub fn read_text(text: &str) -> Result<Setlist, SongFileError> {
        Ok(Setlist::read_text_with_conversion(text)?.setlist)
    }

    /// A set from data laid out as a set file is, as a file's text reads to.
    pub fn read_data(data: Data) -> Result<Setlist, SongFileError> {
        let (moved, _) = migrated(data);
        Setlist::read_migrated(&moved)
    }

    /// A set from a file's text, and what converting an older file changed: loaded, migrated, each generator of an
    /// unknown kind left out with its uses, then each value read as its setting takes it, one that cannot be used taking
    /// the nearest value its setting allows or playing its default. The file itself is not changed.
    pub fn read_text_with_conversion(text: &str) -> Result<ReadSet, SongFileError> {
        let data = crate::file::data::loading::load(text)
            .map_err(|problem| SongFileError::plain(problem.0))?;
        let (moved, conversion) = migrated(data);
        Ok(ReadSet { setlist: Setlist::read_migrated(&moved)?, conversion })
    }

    /// A set from data a migration has brought up to date: its generators of unknown kinds left out, laid out as the
    /// objects are, then read.
    fn read_migrated(moved: &Data) -> Result<Setlist, SongFileError> {
        let laid_out = as_object_layout(&without_unknown_kinds(moved))
            .map_err(|problem| SongFileError::at(&problem.section, problem.problem))?;
        Setlist::from_data(&laid_out)
    }

    /// A set that holds nothing: no settings, no songs and no items.
    pub fn empty() -> Result<Setlist, SongFileError> {
        Setlist::from_data(&Data::Null)
    }

    pub fn from_data(data: &Data) -> Result<Setlist, SongFileError> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(SongFileError::plain(errors::ERR_NOT_A_SETLIST.to_string()));
        }
        let sections = setlist_sections();
        let mut setlist = Setlist {
            settings: settings_read(&data)
                .map_err(|refusal| SongFileError::plain(refusal.into_message()))?,
            sections: sections.iter().map(|section| NamedItems { section, items: None }).collect(),
        };
        for place in 0..sections.len() {
            let section = sections[place];
            let Some(held) = data.get(section) else {
                continue;
            };
            if section == SetSectionWords::GROOVES {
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

    fn read_item(&self, section: &str, data: &Data) -> Result<Item, NearestValueError> {
        Ok(match section {
            SetSectionWords::SCALES => Item::Scale(NamedScale::from_data(data)?),
            SetSectionWords::PATTERNS => Item::Pattern(Pattern::from_data(data)?),
            SetSectionWords::CHAINS => Item::Chain(Chain::from_data(data)?),
            SetSectionWords::GROOVES => Item::Groove(Groove::from_data(data)?),
            SetSectionWords::SONGS => Item::Song(Box::new(Song::from_data(data, self)?)),
            other => {
                let kind = kind_of_section(other).unwrap_or_default();
                Item::Generator(GeneratorSettings::from_data(kind, data)?)
            }
        })
    }

    fn section(&self, section: &str) -> Option<&NamedItems> {
        self.sections.iter().find(|items| items.section == section)
    }

    /// A section's items by name, in order; none for a section the file left out.
    pub fn items(&self, section: &str) -> &[(String, Item)] {
        self.section(section).and_then(|items| items.items.as_deref()).unwrap_or(&[])
    }

    pub fn item(&self, section: &str, name: &str) -> Option<&Item> {
        self.section(section)?.get(name)
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, to change.
    pub fn pattern_mut(&mut self, name: &str) -> Option<&mut Pattern> {
        if let Some(instrument) = crate::objects::instrument_previews::preview_instrument(name) {
            let held = InstrumentOwner::of_key(instrument)?;
            let track = self.song_mut(held.song)?.track_mut(held.track)?;
            return track.instrument_mut().preview_mut();
        }
        match self.item_mut(SetSectionWords::PATTERNS, name)? {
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
        match self.item(SetSectionWords::CHAINS, name)? {
            Item::Chain(chain) => Some(chain),
            _ => None,
        }
    }

    /// A groove of the set's own, by its name; a factory groove is not one.
    pub fn groove(&self, name: &str) -> Option<&Groove> {
        match self.item(SetSectionWords::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    /// A song, by its name, to change.
    pub fn song_mut(&mut self, name: &str) -> Option<&mut Song> {
        match self.item_mut(SetSectionWords::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// Changes a track's instrument, by its key, through its song's `change_instrument`; nothing where the set has no
    /// such instrument.
    pub fn change_instrument(
        &mut self,
        key: &str,
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        let Some(held) = InstrumentOwner::of_key(key) else {
            return Ok(());
        };
        match self.song_mut(held.song) {
            Some(song) => song.change_instrument(held.track, change),
            None => Ok(()),
        }
    }

    /// A scale of the set's own, by its name, to change.
    pub fn named_scale_mut(&mut self, name: &str) -> Option<&mut NamedScale> {
        match self.item_mut(SetSectionWords::SCALES, name)? {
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
        match self.item_mut(SetSectionWords::CHAINS, name)? {
            Item::Chain(chain) => Some(chain),
            _ => None,
        }
    }

    /// A groove of the set's own, by its name, to change.
    pub fn groove_mut(&mut self, name: &str) -> Option<&mut Groove> {
        match self.item_mut(SetSectionWords::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    pub(crate) fn item_mut(&mut self, section: &str, name: &str) -> Option<&mut Item> {
        let held = self.sections.iter_mut().find(|held| held.section == section)?;
        held.items.as_mut()?.iter_mut().find(|(found, _)| found == name).map(|(_, item)| item)
    }

    /// Add an item at the end of its section, which the set then holds even where its file left the section out;
    /// refused where an item of the section has the name.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), ValueError> {
        if is_taken(name, &self.names_in(section)) {
            let words = [(fill::NAME, name.into())];
            return Err(ValueError::new(named(errors::ERR_NAMED_TWICE, &words)));
        }
        if let Some(held) = self.sections.iter_mut().find(|held| held.section == section) {
            held.items.get_or_insert_with(Vec::new).push((name.to_string(), item));
        }
        Ok(())
    }

    /// A name free in a section of the set: the name wanted where no item has it, else counted up from it.
    pub fn free_name(&self, section: &str, wanted: &str) -> String {
        unique_name(wanted, &self.names_in(section))
    }

    /// The names of a section's items.
    fn names_in(&self, section: &str) -> Vec<&str> {
        self.items(section).iter().map(|(name, _)| name.as_str()).collect()
    }

    /// Adds a new song of no tracks and no scenes after the others, at a tempo; refused where a song has the name.
    pub fn add_song(&mut self, name: &str, tempo: i64) -> Result<(), ValueError> {
        let song = Song::at_tempo(tempo)?;
        self.add_item(SetSectionWords::SONGS, name, Item::Song(Box::new(song)))
    }

    /// Checks every setting that names another item, as reading the set does, after a change that may name one the set
    /// no longer holds; the refusal's text where one does.
    pub fn check_references(&self) -> Result<(), String> {
        Setlist::from_data(&self.to_data()).map(|_| ()).map_err(|problem| problem.message)
    }

    /// Gives every clip of a song a pattern of its own, and names the copies made: the first clip to play a pattern,
    /// reading the scenes from the top and each scene's tracks in the file's order, keeps it, and every later clip that
    /// plays it plays a copy, named as a duplicate is and kept in the pattern's group. A pattern a clip names twice in its
    /// own list stays one pattern there.
    pub fn fracture(&mut self, song: &str) -> Result<Vec<String>, ValueError> {
        let taken =
            self.items(SetSectionWords::PATTERNS).iter().map(|(name, _)| name.clone()).collect();
        let mut fracturing = PatternCopies::of(taken);
        if let Some(held) = self.song_mut(song) {
            held.fracture_clips(&mut fracturing)?;
        }
        let copies = fracturing.copies();
        for (old, new) in &copies {
            self.copy_item(SetSectionWords::PATTERNS, old, new)?;
        }
        Ok(copies.into_iter().map(|(_, new)| new).collect())
    }

    /// Renames an item of one of the set's sections, keeping its place, and everything that names it follows: the
    /// Generators page's order and every chain for a generator or a chain, and every song.
    pub fn rename_item(&mut self, section: &str, old: &str, new: &str) -> Result<(), ValueError> {
        if let Some(items) = self.section_items_mut(section) {
            rename_named(items, old, new);
        }
        let rename = Rename { section, old, new };
        if let Some(kind) = rename.step_kind() {
            self.follow_in_steps(kind, &rename)?;
        }
        for item in self.items_mut(SetSectionWords::SONGS) {
            if let Item::Song(song) = item {
                song.follow_rename(&rename)?;
            }
        }
        Ok(())
    }

    /// Adds a copy of an item of a section at its end under a new name; a generator's copy comes straight after what it
    /// copies in the Generators page's order, where the set keeps one.
    pub fn copy_item(&mut self, section: &str, name: &str, new: &str) -> Result<(), ValueError> {
        if let Some(items) = self.section_items_mut(section) {
            copy_named(items, name, new);
        }
        let Some(kind) = step_kind(section) else {
            return Ok(());
        };
        self.change_order(|order| {
            let step = |named: &str| order_step(kind, named);
            order.retain(|each| *each != step(new));
            if let Some(place) = order.iter().position(|each| *each == step(name)) {
                order.insert(place + 1, step(new));
            }
        })
    }

    /// Takes an item out of a section; a generator or a chain goes out of the Generators page's order, every chain's
    /// steps and every song's lists of generators as well.
    pub fn remove_item(&mut self, section: &str, name: &str) -> Result<(), ValueError> {
        if let Some(items) = self.section_items_mut(section) {
            items.retain(|(each, _)| each != name);
        }
        let Some(kind) = step_kind(section) else {
            return Ok(());
        };
        self.change_order(|order| order.retain(|each| *each != order_step(kind, name)))?;
        for item in self.items_mut(SetSectionWords::CHAINS) {
            if let Item::Chain(chain) = item {
                chain.forget_step(kind, name);
            }
        }
        for item in self.items_mut(SetSectionWords::SONGS) {
            if let Item::Song(song) = item {
                song.forget_generator(name)?;
            }
        }
        Ok(())
    }

    /// Renames a track of a song, and every generator of the set that names it follows.
    pub fn rename_track(&mut self, song: &str, old: &str, new: &str) -> Result<(), ValueError> {
        if let Some(held) = self.song_mut(song) {
            held.rename_track(old, new)?;
        }
        let rename = Rename { section: SetSectionWords::TRACKS, old, new };
        for entry in GENERATOR_REGISTRY {
            for item in self.items_mut(entry.section) {
                if let Item::Generator(settings) = item {
                    settings.follow_track_rename(entry.name, &rename)?;
                }
            }
        }
        Ok(())
    }

    /// The groups the patterns stand in, by name, as many times as patterns name them.
    pub fn pattern_groups(&self) -> Vec<String> {
        self.items(SetSectionWords::PATTERNS)
            .iter()
            .filter_map(|(_, item)| match item {
                Item::Pattern(pattern) => pattern.own(&GROUP),
                _ => None,
            })
            .collect()
    }

    /// Moves every pattern of a group into the group under its new name.
    pub fn rename_pattern_group(&mut self, old: &str, new: &str) {
        for item in self.items_mut(SetSectionWords::PATTERNS) {
            if let Item::Pattern(pattern) = item {
                if pattern.own(&GROUP).as_deref() == Some(old) {
                    pattern.put(&GROUP, Some(new.to_string()));
                }
            }
        }
    }

    /// Follows the rename of a generator or a chain, named by a kind, through the Generators page's order and every
    /// chain's steps.
    /// Changes the steps of the Generators page's order, where the set keeps one.
    fn change_order(&mut self, change: impl FnOnce(&mut Vec<Data>)) -> Result<(), ValueError> {
        self.change(&GENERATOR_ORDER, |mut order| {
            if let Data::List(steps) = &mut order {
                change(steps);
            }
            order
        })
    }

    fn follow_in_steps(&mut self, kind: &str, rename: &Rename<'_>) -> Result<(), ValueError> {
        self.change_order(|order| {
            for step in order.iter_mut() {
                rename.follow_in_step(step, kind);
            }
        })?;
        for item in self.items_mut(SetSectionWords::CHAINS) {
            if let Item::Chain(chain) = item {
                chain.follow_rename(kind, rename);
            }
        }
        Ok(())
    }

    /// A section's items, to change; none for a section the file left out.
    fn items_mut(&mut self, section: &str) -> impl Iterator<Item = &mut Item> {
        self.section_items_mut(section).into_iter().flatten().map(|(_, item)| item)
    }

    /// A section's list of items by name, to change; None for a section the file left out.
    fn section_items_mut(&mut self, section: &str) -> Option<&mut Vec<(String, Item)>> {
        let held = self.sections.iter_mut().find(|held| held.section == section)?;
        held.items.as_mut()
    }

    /// Moves an item of a section up or down the section, as Move mode carries it; false where it would pass either end.
    pub fn move_item(&mut self, section: &str, place: usize, offset: i64) -> bool {
        let Some(items) = self.section_items_mut(section) else {
            return false;
        };
        move_in_list(items, place, offset)
    }

    /// Sorts a section's items by name for good.
    pub fn sort_section(&mut self, section: &str) {
        if let Some(items) = self.section_items_mut(section) {
            sort_named(items);
        }
    }

    /// The set's data as the objects write it: its settings, then each section the file had.
    pub fn to_data(&self) -> Data {
        let named = |(name, value): (&str, Data)| (Data::text(name), value);
        let mut pairs: Vec<(Data, Data)> =
            Setlist::layout().written(&self.settings).into_iter().map(named).collect();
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
fn checked_groove_names(grooves: &Data) -> Result<(), (String, NearestValueError)> {
    for (name, _) in grooves.as_map().unwrap_or(&[]) {
        let name = name.as_written();
        if FACTORY_GROOVE_NAMES.contains(&name.as_str()) {
            let names = llamatron_strings::shown::listed(FACTORY_GROOVE_NAMES);
            let problem = named(
                errors::ERR_FACTORY_GROOVE_NAME,
                &[(fill::NAME, name.as_str().into()), (fill::NAMES, names.into())],
            );
            return Err((name, NearestValueError::new(problem)));
        }
    }
    Ok(())
}

/// A set read from a file's text, and what converting an older file changed.
pub struct ReadSet {
    pub setlist: Setlist,
    pub conversion: crate::file::migrations::Conversion,
}

impl KnownNames for Setlist {
    fn has_scale(&self, name: &str) -> bool {
        self.section(SetSectionWords::SCALES).is_some_and(|items| items.has(name))
    }
    fn has_pattern(&self, name: &str) -> bool {
        self.section(SetSectionWords::PATTERNS).is_some_and(|items| items.has(name))
    }
    fn pattern_kind(&self, name: &str) -> Option<TrackType> {
        match self.item(SetSectionWords::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern.get(&TRACK_TYPE)),
            _ => None,
        }
    }
    fn has_track(&self, _: &str) -> bool {
        false
    }
    fn has_groove(&self, name: &str) -> bool {
        FACTORY_GROOVE_NAMES.contains(&name)
            || self.section(SetSectionWords::GROOVES).is_some_and(|items| items.has(name))
    }
    fn has_generator_named(&self, name: &str) -> bool {
        generator_sections()
            .any(|section| self.section(section).is_some_and(|items| items.has(name)))
    }
}

impl Setlist {
    pub fn song_names(&self) -> Vec<&str> {
        self.items(SetSectionWords::SONGS).iter().map(|(name, _)| name.as_str()).collect()
    }

    pub fn song(&self, name: &str) -> Option<&Song> {
        match self.item(SetSectionWords::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, None until one is made.
    pub fn pattern(&self, name: &str) -> Option<&Pattern> {
        if let Some(instrument) = crate::objects::instrument_previews::preview_instrument(name) {
            return self.instrument(instrument)?.preview();
        }
        match self.item(SetSectionWords::PATTERNS, name)? {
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
        match self.item(SetSectionWords::SCALES, name)? {
            Item::Scale(scale) => Some(scale),
            _ => None,
        }
    }

    /// Every instrument that has a sound, by its track, song by song.
    pub fn sounding_instruments(&self) -> Vec<(&str, &Instrument)> {
        let mut found = Vec::new();
        for song in self.song_names().into_iter().filter_map(|name| self.song(name)) {
            found.extend(song.sounding_instruments());
        }
        found
    }

    /// A track's instrument, by its key.
    pub fn instrument(&self, key: &str) -> Option<&Instrument> {
        let held = InstrumentOwner::of_key(key)?;
        let track = self.song(held.song)?.track(held.track)?;
        Some(track.own_instrument())
    }

    /// Where a track's instrument stands, by its key: its song and its track.
    pub fn instrument_context<'a>(&'a self, key: &'a str) -> Option<InstrumentContext<'a>> {
        let held = InstrumentOwner::of_key(key)?;
        Some(InstrumentContext { song: self.song(held.song)?, track: held.track })
    }

    /// How long each step of a pattern is: its own step size, or else the set's.
    pub fn pattern_step_size(&self, pattern: &Pattern) -> Rational {
        pattern.own(&pattern::STEP_SIZE).unwrap_or_else(|| self.get(&STEP_SIZE))
    }

    /// The octave a pattern's step plays in where it names none: the set's drum octave for a drum pattern, else its
    /// octave.
    pub fn pattern_default_octave(&self, pattern: &Pattern) -> i64 {
        if pattern.is_drum() {
            self.get(&DEFAULT_DRUM_OCTAVE)
        } else {
            self.get(&DEFAULT_OCTAVE)
        }
    }

    /// How long one pass through a pattern lasts: its steps times its step size, whatever the steps hold.
    pub fn pattern_length(&self, pattern: &Pattern) -> Rational {
        Rational::whole(pattern.step_count()) * self.pattern_step_size(pattern)
    }

    /// Stores the visualizers to leave out, each a visualizer's word, in the visualizers' own order; the setting left
    /// out where they name none.
    pub(crate) fn set_hidden_visualizers(
        &mut self,
        names: Option<Vec<String>>,
    ) -> Result<(), ValueError> {
        let names = names.unwrap_or_default();
        let kept: Vec<String> = Visualizer::ALL
            .iter()
            .map(|visualizer| visualizer.word().to_string())
            .filter(|word| names.contains(word))
            .collect();
        self.set(&HIDDEN_VISUALIZERS, Some(kept).filter(|kept| !kept.is_empty()))
    }
}
