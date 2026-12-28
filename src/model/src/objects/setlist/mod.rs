// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole set as it is stored: its settings, then its sections in the
//! order a file writes them, each a list of named items or left out: scales, patterns, every generator kind's section in
//! the order of the generator kinds' names, grooves, instruments, and the songs last. Each section is read in that
//! order, so that each can name what the ones before it hold.

mod generator_order;
mod list_actions;
pub mod music;
mod names;
pub mod new_set;
pub mod new_song;
pub mod pattern_groups;
pub(crate) mod settings;
pub mod shown;
pub mod song_choice;
#[cfg(test)]
mod tests;
pub mod uses;
mod words;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::listing::move_in_list;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::{lookup, lookup_mut};
use llamatron_strings::{errors, named};

use self::generator_order::order_step;
pub use self::list_actions::UsedItemDeletion;
pub use self::settings::{
    AUTHOR, DEFAULT_DRUM_OCTAVE, DEFAULT_FOLLOW_ACTION, DEFAULT_OCTAVE, DEFAULT_STEP_SIZE,
    DESCRIPTION, GENERATOR_ORDER, PROTECTED, REAL_TIME, STEP_SIZE, TITLE, VERSION,
};
use crate::constants::problem_keys;
use crate::file::constants::file_format::SetSectionWords;
use crate::file::data::YamlError;
use crate::file::layout::as_object_layout;
use crate::file::migrations::migrated;
use crate::file::unknown_kinds::without_unknown_kinds;
use crate::objects::choices::set_section::SetSection;
use crate::objects::fracturing::{FracturePlan, FracturedClips, PatternCopies};
use crate::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};
use crate::objects::generators::GeneratorSettings;
use crate::objects::groove::factory::is_factory_groove;
use crate::objects::groove::Groove;
use crate::objects::ids::{SongId, TrackId};
use crate::objects::instrument::owner::InstrumentOwner;
use crate::objects::instrument::previews::preview_scale_instrument;
use crate::objects::instrument::Instrument;
use crate::objects::named_list::sort_named;
use crate::objects::naming::is_taken;
use crate::objects::pattern::{self, Pattern};
use crate::objects::rename::{rename_named, step_kind, Rename};
use crate::objects::scale::NamedScale;
use crate::objects::song::Song;
use crate::objects::track;
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::schema::validation::KnownNames;
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// An item of one of the set's sections.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Scale(NamedScale),
    Pattern(Pattern),
    Generator(GeneratorSettings),
    Groove(Groove),
    Song(Box<Song>),
}

impl Item {
    fn to_data(&self) -> Data {
        match self {
            Item::Scale(scale) => scale.to_data(),
            Item::Pattern(pattern) => pattern.to_data(),
            Item::Generator(settings) => settings.to_data(),
            Item::Groove(groove) => groove.to_data(),
            Item::Song(song) => song.to_data(),
        }
    }

    /// A copy of the item to add beside it, a song's under an id of its own.
    fn to_copy(&self) -> Item {
        match self {
            Item::Song(song) => Item::Song(Box::new(song.with_new_id())),
            Item::Scale(_) | Item::Pattern(_) | Item::Generator(_) | Item::Groove(_) => {
                self.clone()
            }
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
        lookup(self.items.as_ref()?, name)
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

impl From<YamlError> for SongFileError {
    /// A file that is not YAML, said as its reader says it.
    fn from(error: YamlError) -> SongFileError {
        SongFileError::plain(error.0)
    }
}

impl From<SongFileError> for ValueError {
    /// A set's refusal, as a refused value's.
    fn from(error: SongFileError) -> ValueError {
        ValueError::new(error.message)
    }
}

impl From<SongFileError> for Refused {
    /// A set's refusal, said in its line.
    fn from(error: SongFileError) -> Refused {
        Refused::said(error.message)
    }
}

/// Where in a set file an item stands: its section and its name.
fn item_place(section: &str, name: &str) -> String {
    named(errors::ERR_WHERE_ITEM, &[(fill::KIND, section.into()), (fill::NAME, name.into())])
}

/// The set's sections, in the order a file writes them.
pub(crate) fn setlist_sections() -> Vec<&'static str> {
    let mut sections = vec![SetSectionWords::SCALES, SetSectionWords::PATTERNS];
    sections.extend(GENERATOR_REGISTRY.iter().map(|entry| entry.section));
    sections.extend([SetSectionWords::GROOVES, SetSectionWords::SONGS]);
    sections
}

/// The sections of the set's generators, in the order a file writes them.
pub fn generator_sections() -> impl Iterator<Item = &'static str> {
    GENERATOR_REGISTRY.iter().map(|entry| entry.section)
}

/// The set's settings read from a file's data, its Generators page's order keeping only the steps it can name.
fn settings_read(data: &Data) -> Result<Settings, ValueError> {
    let mut set = Setlist::of(Setlist::settings_layout().settings_of(data));
    let order = sensible_generator_order(set.own(&GENERATOR_ORDER).as_ref());
    set.set(&GENERATOR_ORDER, order)?;
    Ok(set.settings)
}

/// A generator order made sensible: each entry a one-key map of a generator's kind to its name, anything else left out.
fn sensible_generator_order(value: Option<&Data>) -> Option<Data> {
    let entries = value.and_then(Data::as_list).unwrap_or(&[]).to_vec();
    let kept: Vec<Data> = entries
        .into_iter()
        .filter(|entry| match entry.as_map() {
            Some([(Data::Text(kind), Data::Text(_))]) => GeneratorEntry::of_kind(kind).is_some(),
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
        let (moved, conversion) = migrated(crate::file::data::loading::load(text)?);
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
                    SongFileError::at(&item_place(section, &name), problem)
                })?;
            }
            let mut items = Vec::new();
            for (name, item) in held.pairs() {
                let name = name.as_written();
                let read = setlist
                    .read_item(section, item)
                    .map_err(|problem| SongFileError::at(&item_place(section, &name), problem))?;
                items.push((name, read));
            }
            setlist.sections[place].items = Some(items);
        }
        setlist.list_only_empty_groups();
        Ok(setlist)
    }

    fn read_item(&self, section: &str, data: &Data) -> Result<Item, NearestValueError> {
        Ok(match section {
            SetSectionWords::SCALES => Item::Scale(NamedScale::from_data(data)?),
            SetSectionWords::PATTERNS => Item::Pattern(Pattern::from_data(data)?),
            SetSectionWords::GROOVES => Item::Groove(Groove::from_data(data)?),
            SetSectionWords::SONGS => Item::Song(Box::new(Song::from_data(data, self)?)),
            other => {
                let kind = step_kind(other).unwrap_or_default();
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
        if let Some(instrument) = crate::objects::instrument::previews::preview_instrument(name) {
            let held = InstrumentOwner::of_key(instrument)?;
            let track = self.song_mut(held.song)?.track_mut(held.track)?;
            return track.instrument_mut().preview_mut();
        }
        match self.item_mut(SetSectionWords::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }

    /// The type of track a pattern plays on, by its name, or an instrument's preview pattern by its key; None where the
    /// set holds no such pattern.
    pub fn pattern_type(&self, name: &str) -> Option<TrackType> {
        Some(self.pattern(name)?.get(&TRACK_TYPE))
    }

    /// A generator of its kind's section, by its name.
    pub fn generator(&self, section: &str, name: &str) -> Option<&GeneratorSettings> {
        match self.item(section, name)? {
            Item::Generator(settings) => Some(settings),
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
    ) -> Result<(), ValueError> {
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

    /// A groove of the set's own, by its name, to change.
    pub fn groove_mut(&mut self, name: &str) -> Option<&mut Groove> {
        match self.item_mut(SetSectionWords::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    pub(crate) fn item_mut(&mut self, section: &str, name: &str) -> Option<&mut Item> {
        lookup_mut(self.section_items_mut(section)?, name)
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

    /// A name free in a section of the set: the name wanted where no item has it, else its copy's name as the section
    /// marks a copy.
    pub fn free_name(&self, section: &str, wanted: &str) -> String {
        SetSection::copy_mark_of(section).unique_name(wanted, &self.names_in(section))
    }

    /// The names of a section's items.
    pub(crate) fn names_in(&self, section: &str) -> Vec<&str> {
        self.items(section).iter().map(|(name, _)| name.as_str()).collect()
    }

    /// Adds a new song of no tracks and no scenes after the others, at a tempo; refused where a song has the name.
    pub fn add_song(&mut self, name: &str, tempo: i64) -> Result<(), ValueError> {
        let song = Song::at_tempo(tempo)?;
        self.add_item(SetSectionWords::SONGS, name, Item::Song(Box::new(song)))
    }

    /// Checks that each song's clips are on tracks and play patterns there are, as reading the set does, after a change
    /// that may name one there is not; the refusal where one does. Any other name the set lacks, such as a scale's,
    /// reading leaves out and never refuses.
    pub fn check_references(&self) -> Result<(), SongFileError> {
        for (name, item) in self.items(SetSectionWords::SONGS) {
            let Item::Song(song) = item else { continue };
            song.check_references(self).map_err(|problem| {
                SongFileError::at(&item_place(SetSectionWords::SONGS, name), problem)
            })?;
        }
        Ok(())
    }

    /// Gives the clips chosen of a song patterns of their own, and names the copies made: every other clip of the song
    /// keeps its patterns, the first clip chosen to play a pattern no other clip plays, reading the scenes from the top
    /// and each scene's tracks in the file's order, keeps it, and every later clip chosen that plays it plays a copy,
    /// named as a duplicate is and kept in the pattern's group. A pattern a clip names twice in its own list stays one
    /// pattern there.
    pub fn fracture(
        &mut self,
        song: &str,
        chosen: FracturedClips,
    ) -> Result<Vec<String>, ValueError> {
        let plan = self.fracture_plan(song, chosen);
        if let Some(held) = self.song_mut(song) {
            held.play_copies(&plan)?;
        }
        for (old, new) in plan.copies() {
            self.copy_item(SetSectionWords::PATTERNS, old, new)?;
        }
        Ok(plan.copies().iter().map(|(_, new)| new.clone()).collect())
    }

    /// What giving the clips chosen of a song patterns of their own changes, as `fracture` gives them; nothing where
    /// the set holds no song of that name.
    pub fn fracture_plan(&self, song: &str, chosen: FracturedClips) -> FracturePlan {
        let taken =
            self.items(SetSectionWords::PATTERNS).iter().map(|(name, _)| name.clone()).collect();
        let fracturing = PatternCopies::of(taken);
        match self.song(song) {
            Some(held) => held.fracture_plan(chosen, fracturing),
            None => fracturing.into_plan(Vec::new()),
        }
    }

    /// Renames an item of one of the set's sections, keeping its place, and everything that names it follows: the
    /// Generators page's order for a generator, and every song.
    pub fn rename_item(&mut self, section: &str, old: &str, new: &str) -> Result<(), ValueError> {
        if let Some(items) = self.section_items_mut(section) {
            rename_named(items, old, new);
        }
        let rename = Rename { section, old, new };
        if let Some(kind) = rename.step_kind() {
            self.change_order(|order| {
                for step in order.iter_mut() {
                    rename.follow_in_step(step, kind);
                }
            })?;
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
            let copy = lookup(items, name).map(Item::to_copy);
            items.extend(copy.map(|copy| (new.to_string(), copy)));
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

    /// Takes an item out of a section, and, where the section's deletion takes a used item out of its uses, out of
    /// everything of every song that uses it; a generator goes out of the Generators page's order as well.
    pub fn remove_item(&mut self, section: &str, name: &str) -> Result<(), ValueError> {
        if let Some(items) = self.section_items_mut(section) {
            items.retain(|(each, _)| each != name);
        }
        if Setlist::deletion_of_used(section) != UsedItemDeletion::Refused {
            for item in self.items_mut(SetSectionWords::SONGS) {
                if let Item::Song(song) = item {
                    song.forget(section, name)?;
                }
            }
        }
        let Some(kind) = step_kind(section) else {
            return Ok(());
        };
        self.change_order(|order| order.retain(|each| *each != order_step(kind, name)))
    }

    /// Renames a track of a song, refused where the name is empty or too long; the patterns grouped under its old name
    /// move to a group of the new name, unless another track of the song keeps the old name or a group has the new one.
    pub fn rename_track(
        &mut self,
        song: &str,
        track: TrackId,
        new: &str,
    ) -> Result<(), ValueError> {
        let Some(held) = self.song_mut(song) else {
            return Ok(());
        };
        let Some(renamed) = held.track_mut(track) else {
            return Ok(());
        };
        let old = renamed.name();
        renamed.set(&track::NAME, Some(new.to_string()))?;
        let old_kept = held.tracks().iter().any(|each| each.name() == old);
        let groups = self.pattern_groups();
        if !old_kept && groups.contains(&old) && !groups.iter().any(|group| group == new) {
            self.rename_pattern_group(&old, new);
        }
        Ok(())
    }

    /// Changes the steps of the Generators page's order, where the set keeps one.
    fn change_order(&mut self, change: impl FnOnce(&mut Vec<Data>)) -> Result<(), ValueError> {
        self.change(&GENERATOR_ORDER, |mut order| {
            if let Data::List(steps) = &mut order {
                change(steps);
            }
            order
        })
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
        let mut pairs = Setlist::settings_layout().written(&self.settings);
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
    for (name, _) in grooves.pairs() {
        let name = name.as_written();
        if is_factory_groove(&name) {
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
    fn has_track(&self, _: TrackId) -> bool {
        false
    }
    fn has_groove(&self, name: &str) -> bool {
        is_factory_groove(name)
            || self.section(SetSectionWords::GROOVES).is_some_and(|items| items.has(name))
    }
    fn has_generator_named(&self, name: &str) -> bool {
        generator_sections()
            .any(|section| self.section(section).is_some_and(|items| items.has(name)))
    }
}

impl Setlist {
    pub fn song_names(&self) -> Vec<&str> {
        self.names_in(SetSectionWords::SONGS)
    }

    /// The name of a song now, by its id; none where the set has no such song.
    pub fn song_name_of(&self, id: SongId) -> Option<&str> {
        let is_the_song = |name: &&str| self.song(name).is_some_and(|song| song.id() == id);
        self.song_names().into_iter().find(is_the_song)
    }

    pub fn song(&self, name: &str) -> Option<&Song> {
        match self.item(SetSectionWords::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, None until one is made.
    pub fn pattern(&self, name: &str) -> Option<&Pattern> {
        if let Some(instrument) = crate::objects::instrument::previews::preview_instrument(name) {
            return self.instrument(instrument)?.preview();
        }
        match self.item(SetSectionWords::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }

    /// The scale of a name, or the hidden chromatic scale on C a tonal preview pattern plays under, by its key.
    pub fn named_scale(&self, name: &str) -> Option<&NamedScale> {
        if name == crate::objects::instrument::previews::PREVIEW_SCALE_KEY {
            return crate::objects::instrument::previews::preview_scale();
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
    pub fn sounding_instruments(&self) -> Vec<(TrackId, &Instrument)> {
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

    /// The song and the track that an instrument is of, by its key.
    pub(crate) fn instrument_track(&self, key: &str) -> Option<(&Song, TrackId)> {
        let owner = InstrumentOwner::of_key(key)?;
        Some((self.song(owner.song)?, owner.track))
    }

    /// Changes the instrument of every track of every song that names a MIDI device, each given with its key.
    pub(crate) fn change_midi_device(
        &mut self,
        name: &str,
        change: impl Fn(&str, &mut Instrument),
    ) {
        let songs: Vec<String> = self.song_names().into_iter().map(str::to_string).collect();
        for song_name in songs {
            let Some(song) = self.song_mut(&song_name) else { continue };
            song.change_midi_device(name, |track, instrument| {
                change(&InstrumentOwner { song: &song_name, track }.key(), instrument);
            });
        }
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
}
