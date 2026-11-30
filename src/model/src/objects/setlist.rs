// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole set as it is stored: its settings, then its sections in the
//! order a file writes them, each a list of named items or left out: scales, patterns, every generator plugin's section in
//! the order of the plugins' names, the chains, grooves, instruments, and the songs last. Each section is read in that
//! order, so that each can name what the ones before it hold.

use llamatron_math::Rational;
use llamatron_names::{file_format, fill, spec};
use llamatron_strings::{errors, named};

use crate::file::corrections::{corrected, Correction};
use crate::file::data::Data;
use crate::file::layout::{as_object_layout, GENERATORS_WITHOUT_PLUGIN};
use crate::file::migrations::migrated;
use crate::objects::holder::{in_table, passed_over, Holder, SongFileError};
use crate::objects::named::{plugin_table, Chain, GeneratorSettings, Groove, NamedScale};
use crate::objects::pattern::Pattern;
use crate::objects::song::{sensible_visualizer, Song};
use crate::schema::checking::written_length;
use crate::schema::checking::{Context, InvalidValue};
use crate::schema::tables::defaults;
use crate::schema::tables::file_format::{
    InstrumentKind, InstrumentSetting, Section, SetlistSetting, FLUIDSYNTH_DEVICE,
    OPEN_GENERATOR_TYPES, VISUALIZER_NAMES,
};
use crate::schema::tables::limits::MAX_PAN;
use crate::schema::tables::limits::MAX_STEP_SIZE;
use crate::schema::tables::plugins::PLUGINS;
use crate::schema::tables::settings::{INSTRUMENT, SETLIST};
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// An instrument's settings, and its preview pattern, or none.
#[derive(Clone, Debug, PartialEq)]
pub struct Instrument {
    settings: Holder,
    preview: Option<Pattern>,
}

impl Instrument {
    pub fn from_data(data: &Data) -> Result<Instrument, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_INSTRUMENT_EXPECTED_SETTINGS,
                &[(spec::DATA, data.into())],
            )));
        }
        let data = passed_over(data, &|name| in_table(INSTRUMENT, name));
        let settings = Holder::read(INSTRUMENT, &data, None, &[InstrumentSetting::PREVIEW])?;
        let preview = match data
            .get(InstrumentSetting::PREVIEW)
            .filter(|preview| !preview.is_null())
        {
            Some(preview) => Some(Pattern::from_data(preview)?),
            None => None,
        };
        Ok(Instrument { settings, preview })
    }

    pub fn get_written(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// Write one of its settings as a file holds it, or take it out with None.
    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        self.settings.put(name, value);
    }

    pub fn get_preview(&self) -> Option<&Pattern> {
        self.preview.as_ref()
    }

    /// The preview pattern, to change, or None until one is made.
    pub fn get_preview_mut(&mut self) -> Option<&mut Pattern> {
        self.preview.as_mut()
    }

    /// Give the instrument its starting preview pattern, a drum's for a percussion instrument, unless it has one.
    pub fn make_preview(&mut self, drum: bool) {
        if self.preview.is_none() {
            let data = crate::objects::instrument_previews::starting_preview(drum);
            // A test holds that both starting previews read.
            self.preview = Pattern::from_data(&data).ok();
        }
    }

    /// The settings the file writes, and the preview pattern's data under preview where it has one, last.
    pub fn to_data(&self) -> Data {
        let mut pairs: Vec<(Data, Data)> = self
            .settings
            .written()
            .into_iter()
            .filter(|(key, _)| key.as_str() != Some(InstrumentSetting::PREVIEW))
            .collect();
        if let Some(preview) = &self.preview {
            pairs.push((Data::text(InstrumentSetting::PREVIEW), preview.to_data()));
        }
        Data::Map(pairs)
    }
}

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
    sections.extend(PLUGINS.iter().map(|plugin| plugin.section));
    sections.extend([
        Section::CHAINS,
        Section::GROOVES,
        Section::INSTRUMENTS,
        Section::SONGS,
    ]);
    sections
}

fn plugin_of_section(section: &str) -> Option<&'static str> {
    PLUGINS
        .iter()
        .find(|plugin| plugin.section == section)
        .map(|plugin| plugin.name)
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
                kind == file_format::FileLayout::CHAIN
                    || PLUGINS.iter().any(|plugin| plugin.name == kind)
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
        let data =
            crate::file::data::load(text).map_err(|problem| SongFileError::plain(problem.0))?;
        Setlist::read_data(data)
    }

    /// A set from data laid out as a set file is, as a file's text reads to: migrated, then laid out as the objects are.
    pub fn read_data(data: Data) -> Result<Setlist, SongFileError> {
        let (moved, _) = migrated(data);
        let laid_out = as_object_layout(&moved)
            .map_err(|problem| SongFileError::at(&problem.section, problem.problem))?;
        Setlist::from_data(&laid_out)
    }

    /// A set from a file's text, with each value that cannot be used but has an allowed value near it changed to that value,
    /// and the corrections made: none where the file reads as it is. A problem with no allowed value near it still refuses
    /// the file. The file itself is not changed.
    pub fn read_text_corrected(text: &str) -> Result<ReadSet, SongFileError> {
        let data =
            crate::file::data::load(text).map_err(|problem| SongFileError::plain(problem.0))?;
        let (moved, conversion) = migrated(data);
        let laid_out = as_object_layout(&moved)
            .map_err(|problem| SongFileError::at(&problem.section, problem.problem))?;
        let refusal = match Setlist::from_data(&laid_out) {
            Ok(setlist) => {
                return Ok(ReadSet {
                    setlist,
                    corrections: Vec::new(),
                    conversion,
                })
            }
            Err(refusal) => refusal,
        };
        let (fixed, corrections) = corrected(&laid_out);
        if corrections.is_empty() {
            return Err(refusal);
        }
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
                || name == GENERATORS_WITHOUT_PLUGIN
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
                let table = plugin_of_section(other)
                    .and_then(plugin_table)
                    .unwrap_or(&[]);
                Item::Generator(GeneratorSettings::from_data(table, data)?)
            }
        })
    }

    fn section(&self, section: &str) -> Option<&NamedItems> {
        self.sections.iter().find(|items| items.section == section)
    }

    pub fn get_written(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// A section's items by name, in order; none for a section the file left out.
    pub fn items(&self, section: &str) -> &[(String, Item)] {
        self.section(section)
            .and_then(|items| items.items.as_deref())
            .unwrap_or(&[])
    }

    pub fn get_item(&self, section: &str, name: &str) -> Option<&Item> {
        self.section(section)?.get(name)
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, to change.
    pub fn get_pattern_mut(&mut self, name: &str) -> Option<&mut Pattern> {
        if let Some(instrument) = crate::objects::instrument_previews::preview_instrument(name) {
            return match self.get_item_mut(Section::INSTRUMENTS, instrument)? {
                Item::Instrument(instrument) => instrument.get_preview_mut(),
                _ => None,
            };
        }
        match self.get_item_mut(Section::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }

    /// A generator of a plugin's section, by its name.
    pub fn get_generator(&self, section: &str, name: &str) -> Option<&GeneratorSettings> {
        match self.get_item(section, name)? {
            Item::Generator(settings) => Some(settings),
            _ => None,
        }
    }

    /// A chain, by its name.
    pub fn get_chain(&self, name: &str) -> Option<&Chain> {
        match self.get_item(Section::CHAINS, name)? {
            Item::Chain(chain) => Some(chain),
            _ => None,
        }
    }

    /// A groove of the set's own, by its name; a factory groove is not one.
    pub fn get_groove(&self, name: &str) -> Option<&Groove> {
        match self.get_item(Section::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    /// A song, by its name, to change.
    pub fn get_song_mut(&mut self, name: &str) -> Option<&mut Song> {
        match self.get_item_mut(Section::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// An instrument, by its name, to change.
    pub fn get_instrument_mut(&mut self, name: &str) -> Option<&mut Instrument> {
        match self.get_item_mut(Section::INSTRUMENTS, name)? {
            Item::Instrument(instrument) => Some(instrument),
            _ => None,
        }
    }

    /// A scale of the set's own, by its name, to change.
    pub fn get_named_scale_mut(&mut self, name: &str) -> Option<&mut NamedScale> {
        match self.get_item_mut(Section::SCALES, name)? {
            Item::Scale(scale) => Some(scale),
            _ => None,
        }
    }

    /// A generator of a plugin's section, by its name, to change.
    pub fn get_generator_mut(
        &mut self,
        section: &str,
        name: &str,
    ) -> Option<&mut GeneratorSettings> {
        match self.get_item_mut(section, name)? {
            Item::Generator(settings) => Some(settings),
            _ => None,
        }
    }

    /// A chain, by its name, to change.
    pub fn get_chain_mut(&mut self, name: &str) -> Option<&mut Chain> {
        match self.get_item_mut(Section::CHAINS, name)? {
            Item::Chain(chain) => Some(chain),
            _ => None,
        }
    }

    /// A groove of the set's own, by its name, to change.
    pub fn get_groove_mut(&mut self, name: &str) -> Option<&mut Groove> {
        match self.get_item_mut(Section::GROOVES, name)? {
            Item::Groove(groove) => Some(groove),
            _ => None,
        }
    }

    pub fn get_item_mut(&mut self, section: &str, name: &str) -> Option<&mut Item> {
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
            let names = crate::schema::checking::listed(FACTORY_GROOVE_NAMES);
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
        matches!(self.get_item(Section::PATTERNS, name), Some(Item::Pattern(pattern)) if pattern.is_drum())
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
        PLUGINS
            .iter()
            .map(|plugin| plugin.section)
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

    pub fn get_song(&self, name: &str) -> Option<&Song> {
        match self.get_item(Section::SONGS, name)? {
            Item::Song(song) => Some(song),
            _ => None,
        }
    }

    /// The pattern of a name, or an instrument's preview pattern by its key, None until one is made.
    pub fn get_pattern(&self, name: &str) -> Option<&Pattern> {
        if let Some(instrument) = crate::objects::instrument_previews::preview_instrument(name) {
            return self.get_instrument(instrument)?.get_preview();
        }
        match self.get_item(Section::PATTERNS, name)? {
            Item::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }

    /// The scale of a name, or the hidden chromatic scale on C a tonal preview pattern plays under, by its key.
    pub fn get_named_scale(&self, name: &str) -> Option<&NamedScale> {
        if name == crate::objects::instrument_previews::PREVIEW_SCALE_KEY {
            return crate::objects::instrument_previews::preview_scale();
        }
        match self.get_item(Section::SCALES, name)? {
            Item::Scale(scale) => Some(scale),
            _ => None,
        }
    }

    pub fn get_instrument(&self, name: &str) -> Option<&Instrument> {
        match self.get_item(Section::INSTRUMENTS, name)? {
            Item::Instrument(instrument) => Some(instrument),
            _ => None,
        }
    }

    pub fn get_step_size(&self) -> Rational {
        let written = self
            .get_written(SetlistSetting::STEP_SIZE)
            .cloned()
            .unwrap_or(Data::text(defaults::DEFAULT_STEP_SIZE));
        written_length(&written, Rational::whole(MAX_STEP_SIZE as i128))
            .unwrap_or(Rational::new(1, FALLBACK_STEP_DENOMINATOR))
    }

    /// How long each step of a pattern is: its own step size, or else the set's.
    pub fn pattern_step_size(&self, pattern: &Pattern) -> Rational {
        pattern
            .get_step_size()
            .unwrap_or_else(|| self.get_step_size())
    }

    /// How long one pass through a pattern lasts: its steps times its step size, whatever the steps hold.
    pub fn pattern_length(&self, pattern: &Pattern) -> Rational {
        Rational::whole(pattern.get_steps()) * self.pattern_step_size(pattern)
    }

    pub fn get_default_octave(&self) -> i64 {
        self.get_written(SetlistSetting::DEFAULT_OCTAVE)
            .and_then(Data::as_i64)
            .unwrap_or(defaults::DEFAULT_OCTAVE)
    }

    pub fn get_default_drum_octave(&self) -> i64 {
        self.get_written(SetlistSetting::DEFAULT_DRUM_OCTAVE)
            .and_then(Data::as_i64)
            .unwrap_or(defaults::DEFAULT_DRUM_OCTAVE)
    }
}

impl Instrument {
    pub fn get_default_velocity(&self) -> Option<i64> {
        self.get_written(InstrumentSetting::DEFAULT_VELOCITY)
            .and_then(Data::as_i64)
    }

    pub fn get_accent(&self) -> i64 {
        self.get_written(InstrumentSetting::ACCENT)
            .and_then(Data::as_i64)
            .unwrap_or(defaults::DEFAULT_INSTRUMENT_ACCENT)
    }

    /// Where the instrument stands in the stereo field, from 0, hard left, to 100, hard right, 50 unless its Pan says.
    pub fn get_pan(&self) -> i64 {
        self.get_written(InstrumentSetting::PAN)
            .and_then(Data::as_i64)
            .unwrap_or(defaults::DEFAULT_PAN)
    }

    /// The value of the pan CC, 10, that places the instrument where its Pan says, 0 to 127 with 64 the middle; None where
    /// its Pan was never set, so that nothing is sent and the player's own middle stands.
    pub fn pan_control(&self) -> Option<i64> {
        self.get_written(InstrumentSetting::PAN)
            .and_then(Data::as_i64)
            .map(pan_control_of)
    }

    /// The MIDI note of each of its keyswitch slots, by slot from 0, None for a slot with no note.
    pub fn keyswitch_notes(&self) -> Vec<Option<i64>> {
        let Some(slots) = self
            .get_written(InstrumentSetting::KEYSWITCHES)
            .and_then(Data::as_list)
        else {
            return Vec::new();
        };
        slots
            .iter()
            .map(|slot| {
                slot.get(file_format::KeyswitchSetting::NOTE)
                    .and_then(Data::as_i64)
            })
            .collect()
    }

    /// How many milliseconds before its note a keyswitch is sent, 0 for at the same moment.
    pub fn keyswitch_lead(&self) -> i64 {
        self.get_written(InstrumentSetting::KEYSWITCH_LEAD)
            .and_then(Data::as_i64)
            .unwrap_or(defaults::DEFAULT_KEYSWITCH_LEAD)
    }

    /// What it plays through: off, MIDI or a built-in synth, MIDI where its file does not say.
    pub fn get_kind(&self) -> &str {
        self.get_written(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            .unwrap_or(InstrumentKind::MIDI)
    }

    /// The MIDI device it plays through, where it is a MIDI instrument whose device is chosen: one switched off, or built
    /// in, keeps its device for when it is MIDI again, and plays nothing through it.
    pub fn played_device(&self) -> Option<&str> {
        if self.get_kind() != InstrumentKind::MIDI {
            return None;
        }
        self.get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str)
    }

    /// Whether it plays through FluidSynth, which would sound a keyswitch as a note, rather than through a MIDI port.
    pub fn uses_fluidsynth(&self) -> bool {
        self.get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str)
            == Some(FLUIDSYNTH_DEVICE)
    }

    /// The value of the pan CC that places the instrument where its Pan stands, set or not, 64 in the middle.
    pub fn pan_control_in_effect(&self) -> i64 {
        pan_control_of(self.get_pan())
    }
}

/// The pan CC's value for a Pan's percent, rounded to the nearest.
fn pan_control_of(percent: i64) -> i64 {
    (percent * HIGHEST_CONTROL_VALUE + PAN_HALF_STEP) / MAX_PAN
}

/// The highest value a MIDI CC carries, and half of one percent's share of it, rounding a pan to its nearest CC value.
const HIGHEST_CONTROL_VALUE: i64 = 127;
/// The step size a set falls back on where its own cannot be read, a sixteenth.
const FALLBACK_STEP_DENOMINATOR: i128 = 16;
const PAN_HALF_STEP: i64 = MAX_PAN / 2;

#[cfg(test)]
mod tests {
    use super::*;

    /// A piano on an outside device, its Pan set or left alone, built as the file's data.
    fn piano(pan: Option<i64>) -> Instrument {
        let (name, device) = ("piano", "FluidSynth");
        let mut pairs = vec![
            (Data::text(file_format::FileLayout::NAME), Data::text(name)),
            (Data::text(InstrumentSetting::DEVICE), Data::text(device)),
        ];
        if let Some(pan) = pan {
            pairs.push((Data::text(InstrumentSetting::PAN), Data::whole(pan)));
        }
        Instrument::from_data(&Data::Map(pairs)).expect("the scenario's instrument is valid")
    }

    /// Pan sends CC 10 only once set, its percent rounded to the nearest of the CC's values, the middle at 64; an
    /// instrument that never set it stands at 50%.
    #[test]
    fn a_pan_sends_the_cc_value_nearest_its_percent() {
        let control = |pan: i64| piano(Some(pan)).pan_control();
        let (left, middle, right) = (0, 50, 100);
        assert_eq!(control(left), Some(0));
        let middle_value = 64;
        assert_eq!(control(middle), Some(middle_value));
        assert_eq!(control(right), Some(HIGHEST_CONTROL_VALUE));
        let unset = piano(None);
        assert_eq!(unset.pan_control(), None);
        assert_eq!(unset.get_pan(), defaults::DEFAULT_PAN);
    }
}
