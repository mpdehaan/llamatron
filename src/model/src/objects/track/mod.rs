// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track as a set stores it: its settings, each through a getter named for it, which gives its default where the
//! file leaves it out, and a setter `set_` and its name, which runs the setting's own check and refuses a bad value
//! with its text (rules OB2, OB3); and its instrument. Only this file knows the file's names for its settings (OB8).

pub mod rows;

use llamatron_description::refusal::Refusal;
use llamatron_description::value::Value;
use llamatron_names::file_format::{Section, TrackSetting};
use llamatron_names::spec;
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_strings::{errors, named};

use crate::file::data::Data;
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::generators::GeneratorSettings;
use crate::objects::groove_choice::GrooveChoice;
use crate::objects::holder::{in_table, passed_over, Holder};
use crate::objects::instrument::Instrument;
use crate::objects::rename::Rename;
use crate::objects::song::{built_ins_passed_over, checked_octave_order};
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::defaults;
use crate::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use crate::schema::tables::settings::{Described, TEXT_DESCRIBED, TRACK};
use crate::schema::validation::{Context, InvalidValue};

/// A track's settings and its instrument.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    settings: Holder,
    instrument: Instrument,
}

impl Track {
    pub fn from_data(data: &Data, names: &dyn Context) -> Result<Track, InvalidValue> {
        let data = if data.is_null() {
            Data::Map(Vec::new())
        } else {
            data.clone()
        };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_TRACK_EXPECTED_SETTINGS,
                &[(spec::DATA, (&data).into())],
            )));
        }
        let instrument = match data.get(TrackSetting::INSTRUMENT) {
            None | Some(Data::Null) => Instrument::off(),
            Some(held) => Instrument::from_data(held)?,
        };
        let data = passed_over(&data, &|name| in_table(TRACK, name));
        let data = built_ins_passed_over(&data, TrackSetting::BUILT_IN);
        let settings = Holder::read(TRACK, &data, Some(names), &[])?;
        checked_octave_order(&settings)?;
        Ok(Track {
            settings,
            instrument,
        })
    }

    /// A new track of a kind, with no settings of its own but what marks its kind, playing an instrument.
    pub fn new(kind: TrackKind, instrument: Instrument) -> Track {
        let mut settings = Holder::empty(TRACK);
        match kind {
            TrackKind::Normal => {}
            TrackKind::Drum => settings.put(TrackSetting::DRUM, Some(Data::Bool(true))),
            TrackKind::Kit => settings.put(TrackSetting::KIT, Some(Data::Bool(true))),
        }
        Track {
            settings,
            instrument,
        }
    }

    /// The track's instrument, which may play through another track's.
    pub fn own_instrument(&self) -> &Instrument {
        &self.instrument
    }

    /// The track's own instrument, to change.
    pub fn instrument_mut(&mut self) -> &mut Instrument {
        &mut self.instrument
    }

    pub fn kind(&self) -> TrackKind {
        let drum = self.settings.is_true(TrackSetting::DRUM);
        TrackKind::of(drum, self.settings.is_true(TrackSetting::KIT))
    }

    /// Whether it plays drums: one drum, or a kit.
    pub fn is_drum(&self) -> bool {
        self.kind().is_drum()
    }

    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// The settings the file writes, and the instrument last, unless it is off with nothing else set.
    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written_without(&self.names_at_default());
        if self.instrument != Instrument::off() {
            let instrument = self.instrument.to_data();
            pairs.push((Data::text(TrackSetting::INSTRUMENT), instrument));
        }
        Data::Map(pairs)
    }
}

impl Track {
    pub fn transpose(&self) -> i64 {
        if self.is_drum() {
            return defaults::DEFAULT_TRANSPOSE;
        }
        self.settings
            .whole_or(TrackSetting::TRANSPOSE, defaults::DEFAULT_TRANSPOSE)
    }

    pub fn default_velocity(&self) -> Option<i64> {
        self.whole(TrackSetting::DEFAULT_VELOCITY)
    }

    pub fn accent(&self) -> i64 {
        self.settings
            .whole_or(TrackSetting::ACCENT, defaults::DEFAULT_TRACK_ACCENT)
    }
}

impl Track {
    fn whole(&self, name: &str) -> Option<i64> {
        self.stored_value(name).and_then(Data::as_i64)
    }

    fn flag(&self, name: &str) -> Option<bool> {
        match self.stored_value(name)? {
            Data::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings
            .put_checked(name, value)
            .map_err(Refusal::from)
    }

    /// What the track holds an accented step adds; None where the file leaves it out.
    pub fn own_accent(&self) -> Option<i64> {
        self.whole(TrackSetting::ACCENT)
    }

    pub fn set_accent(&mut self, accent: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::ACCENT, Data::optional_whole(accent))
    }

    /// The settings of the generator of a kind built into the track; None where the track builds in none.
    pub fn built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        built_in_of(self.stored_value(TrackSetting::BUILT_IN), kind)
    }

    /// Stores the settings of the generator of a kind built into the track, or takes it out with None.
    pub fn set_built_in(
        &mut self,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), Refusal> {
        let built_ins = self.stored_value(TrackSetting::BUILT_IN);
        let changed = with_built_in(built_ins, kind, settings);
        self.put(TrackSetting::BUILT_IN, changed)
    }

    /// The CC number each of the pattern editor's CC rows sends on the track, blank where a row sends none; None
    /// where the file leaves the setting out.
    pub fn cc_numbers(&self) -> Option<Vec<Option<i64>>> {
        let numbers = self.stored_value(TrackSetting::CC)?.as_list()?;
        Some(numbers.iter().map(Data::as_i64).collect())
    }

    pub fn set_cc_numbers(&mut self, numbers: Option<Vec<Option<i64>>>) -> Result<(), Refusal> {
        let value = numbers.map(|numbers| {
            Data::List(
                numbers
                    .into_iter()
                    .map(|number| number.map_or(Data::Null, Data::whole))
                    .collect(),
            )
        });
        self.put(TrackSetting::CC, value)
    }

    /// The chains the track holds, by their names; None where it holds none.
    pub fn own_chains(&self) -> Option<Vec<String>> {
        let chains: Vec<String> = self
            .stored_value(TrackSetting::CHAINS)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::as_written)
            .collect();
        Some(chains).filter(|chains| !chains.is_empty())
    }

    pub fn set_chains(&mut self, chains: Option<Vec<String>>) -> Result<(), Refusal> {
        self.put(TrackSetting::CHAINS, Data::listed(chains))
    }

    pub fn set_default_velocity(&mut self, velocity: Option<i64>) -> Result<(), Refusal> {
        self.put(
            TrackSetting::DEFAULT_VELOCITY,
            Data::optional_whole(velocity),
        )
    }

    /// Whether the track holds that it plays one drum; None where the file leaves it out.
    pub fn own_drum(&self) -> Option<bool> {
        self.flag(TrackSetting::DRUM)
    }

    pub fn set_drum(&mut self, drum: Option<bool>) -> Result<(), Refusal> {
        self.put(TrackSetting::DRUM, drum.map(Data::Bool))
    }

    /// Whether the track holds that it plays a kit; None where the file leaves it out.
    pub fn own_kit(&self) -> Option<bool> {
        self.flag(TrackSetting::KIT)
    }

    pub fn set_kit(&mut self, kit: Option<bool>) -> Result<(), Refusal> {
        self.put(TrackSetting::KIT, kit.map(Data::Bool))
    }

    /// The groove the track plays with; None where it plays its scene's or its song's.
    pub fn groove(&self) -> Option<GrooveChoice> {
        GrooveChoice::from_data(self.stored_value(TrackSetting::GROOVE)?)
    }

    pub fn set_groove(&mut self, groove: Option<GrooveChoice>) -> Result<(), Refusal> {
        self.put(TrackSetting::GROOVE, groove.map(|groove| groove.to_data()))
    }

    /// The lowest octave the track's notes may reach; None where the file leaves it out.
    pub fn own_lowest_octave(&self) -> Option<i64> {
        self.whole(TrackSetting::LOWEST_OCTAVE)
    }

    /// The lowest octave the track's notes may reach, the lowest there is where the file leaves it out.
    pub fn lowest_octave(&self) -> i64 {
        self.own_lowest_octave().unwrap_or(MIN_OCTAVE)
    }

    /// Refuses a lowest octave above the highest, as the file reader does.
    pub fn set_lowest_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal> {
        self.put_octave(TrackSetting::LOWEST_OCTAVE, octave)
    }

    /// The highest octave the track's notes may reach; None where the file leaves it out.
    pub fn own_highest_octave(&self) -> Option<i64> {
        self.whole(TrackSetting::HIGHEST_OCTAVE)
    }

    /// The highest octave the track's notes may reach, the highest there is where the file leaves it out.
    pub fn highest_octave(&self) -> i64 {
        self.own_highest_octave().unwrap_or(MAX_OCTAVE)
    }

    /// Refuses a highest octave below the lowest, as the file reader does.
    pub fn set_highest_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal> {
        self.put_octave(TrackSetting::HIGHEST_OCTAVE, octave)
    }

    /// One end of the octaves stored, given back where the two ends no longer stand in order.
    fn put_octave(&mut self, name: &str, octave: Option<i64>) -> Result<(), Refusal> {
        let before = self.settings.clone();
        self.put(name, Data::optional_whole(octave))?;
        if let Err(problem) = checked_octave_order(&self.settings) {
            self.settings = before;
            return Err(Refusal::from(problem));
        }
        Ok(())
    }

    /// Whether the track is muted: not where the file leaves it out.
    pub fn is_muted(&self) -> bool {
        self.own_mute().unwrap_or_default()
    }

    pub fn own_mute(&self) -> Option<bool> {
        self.flag(TrackSetting::MUTE)
    }

    pub fn set_mute(&mut self, mute: Option<bool>) -> Result<(), Refusal> {
        self.put(TrackSetting::MUTE, mute.map(Data::Bool))
    }

    /// Whether the track is soloed: not where the file leaves it out.
    pub fn is_soloed(&self) -> bool {
        self.own_solo().unwrap_or_default()
    }

    pub fn own_solo(&self) -> Option<bool> {
        self.flag(TrackSetting::SOLO)
    }

    pub fn set_solo(&mut self, solo: Option<bool>) -> Result<(), Refusal> {
        self.put(TrackSetting::SOLO, solo.map(Data::Bool))
    }

    /// The transposition the track holds; None where the file leaves it out.
    pub fn own_transpose(&self) -> Option<i64> {
        self.whole(TrackSetting::TRANSPOSE)
    }

    pub fn set_transpose(&mut self, transpose: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::TRANSPOSE, Data::optional_whole(transpose))
    }

    /// Takes a generator or a chain out of the track's chains.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        self.settings.forget_listed(TrackSetting::CHAINS, name);
    }

    /// Gives the track an instrument of its own, as when the track it played through goes.
    pub(crate) fn set_instrument(&mut self, instrument: Instrument) {
        self.instrument = instrument;
    }

    /// Follows a rename through the track: its groove, its chains, and, for a track renamed, its built-in generators and
    /// the track its instrument plays through.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(Section::GROOVES) {
            self.settings.follow_rename(TrackSetting::GROOVE, rename);
        }
        if rename.is_of_generators() {
            self.settings.follow_rename(TrackSetting::CHAINS, rename);
        }
        if rename.is_in(Section::TRACKS) {
            if let Some(built_ins) = self.settings.value_mut(TrackSetting::BUILT_IN) {
                rename.follow_in_built_ins(built_ins);
            }
            self.instrument.follow_rename(rename);
        }
    }

    /// Whether the track plays with one of the set's grooves, by its name.
    pub fn names_groove(&self, name: &str) -> bool {
        matches!(self.groove(), Some(GrooveChoice::Named(groove)) if groove == name)
    }

    /// Whether the track's chains name a chain or a generator, by its name.
    pub fn names_in_chains(&self, name: &str) -> bool {
        self.own_chains()
            .unwrap_or_default()
            .iter()
            .any(|chain| chain == name)
    }

    /// The track's loudness as a percentage of its clips'; None where it leaves them as they are.
    pub fn own_velocity_percent(&self) -> Option<i64> {
        self.whole(TrackSetting::VELOCITY)
    }

    /// The track's loudness as a percentage of its clips', all of it where the file leaves it out.
    pub fn velocity_percent(&self) -> i64 {
        self.own_velocity_percent().unwrap_or(UNCHANGED_PERCENT)
    }

    pub fn set_velocity_percent(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::VELOCITY, Data::optional_whole(percent))
    }
}

/// Every field of the track, in the order the enum lists them.
const EVERY_FIELD: [TrackField; 12] = [
    TrackField::Accent,
    TrackField::Chains,
    TrackField::DefaultVelocity,
    TrackField::Drum,
    TrackField::Groove,
    TrackField::HighestOctave,
    TrackField::Kit,
    TrackField::LowestOctave,
    TrackField::Mute,
    TrackField::Solo,
    TrackField::Transpose,
    TrackField::Velocity,
];

/// Each of a track's settings a page names: a typed key, never the setting's name in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackField {
    Accent,
    Chains,
    DefaultVelocity,
    Drum,
    Groove,
    HighestOctave,
    Kit,
    LowestOctave,
    Mute,
    Solo,
    Transpose,
    Velocity,
}

impl TrackField {
    /// The setting's value through the track's own getters and setter.
    pub fn value(self) -> Value<Track> {
        match self {
            TrackField::Accent => Value::of(Track::own_accent, Track::set_accent, Track::accent),
            TrackField::Chains => Value::held(Track::own_chains, Track::set_chains),
            TrackField::DefaultVelocity => {
                Value::held(Track::default_velocity, Track::set_default_velocity)
            }
            TrackField::Drum => Value::held(Track::own_drum, Track::set_drum),
            TrackField::Groove => Value::held(Track::groove, Track::set_groove),
            TrackField::HighestOctave => Value::of(
                Track::own_highest_octave,
                Track::set_highest_octave,
                Track::highest_octave,
            ),
            TrackField::Kit => Value::held(Track::own_kit, Track::set_kit),
            TrackField::LowestOctave => Value::of(
                Track::own_lowest_octave,
                Track::set_lowest_octave,
                Track::lowest_octave,
            ),
            TrackField::Mute => Value::of(Track::own_mute, Track::set_mute, Track::is_muted),
            TrackField::Solo => Value::of(Track::own_solo, Track::set_solo, Track::is_soloed),
            TrackField::Transpose => {
                Value::of(Track::own_transpose, Track::set_transpose, Track::transpose)
            }
            TrackField::Velocity => Value::of(
                Track::own_velocity_percent,
                Track::set_velocity_percent,
                Track::velocity_percent,
            ),
        }
    }

    /// The track's loudness level; a track has no loudness ramps.
    pub fn loudness(ramp: Option<(&str, &str)>) -> Option<TrackField> {
        ramp.is_none().then_some(TrackField::Velocity)
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = self.file_name();
        let found = TRACK.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }

    fn file_name(self) -> &'static str {
        match self {
            TrackField::Accent => TrackSetting::ACCENT,
            TrackField::Chains => TrackSetting::CHAINS,
            TrackField::DefaultVelocity => TrackSetting::DEFAULT_VELOCITY,
            TrackField::Drum => TrackSetting::DRUM,
            TrackField::Groove => TrackSetting::GROOVE,
            TrackField::HighestOctave => TrackSetting::HIGHEST_OCTAVE,
            TrackField::Kit => TrackSetting::KIT,
            TrackField::LowestOctave => TrackSetting::LOWEST_OCTAVE,
            TrackField::Mute => TrackSetting::MUTE,
            TrackField::Solo => TrackSetting::SOLO,
            TrackField::Transpose => TrackSetting::TRANSPOSE,
            TrackField::Velocity => TrackSetting::VELOCITY,
        }
    }
}

impl Track {
    /// The names in the file of the settings held at the value the object plays with them left out, judged on a copy of
    /// its settings alone, whose defaults its children do not change.
    fn names_at_default(&self) -> Vec<&'static str> {
        let settings_only = Track {
            settings: self.settings.clone(),
            instrument: Instrument::off(),
        };
        EVERY_FIELD
            .iter()
            .filter(|field| field.value().is_at_default(&settings_only))
            .map(|field| field.file_name())
            .collect()
    }
}
