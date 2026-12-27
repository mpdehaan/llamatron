// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track as a set stores it: its settings, each reached through its declaration (`track.get(&MUTE)`,
//! `track.set(&ACCENT, value)`), which checks a value and refuses a bad one with its text; and its instrument.

pub mod settings;
pub mod solo;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

pub use self::settings::{
    TrackContext, ACCENT, BUILT_IN, CC, DEFAULT_VELOCITY, GENERATORS, GROOVE, HIGHEST_OCTAVE,
    LOWEST_OCTAVE, MUTE, NAME, SOLO, TRANSPOSE, VELOCITY,
};
use crate::file::constants::file_format::{SetSectionWords, TrackWords};
use crate::kinds::checked::{leave_out_listed, leave_out_unnamed};
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::generators::GeneratorSettings;
use crate::objects::ids::{item_id, with_id, TrackId};
use crate::objects::instrument::Instrument;
use crate::objects::rename::{step_kind, Rename};
use crate::objects::song::built_ins_passed_over;
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::schema::validation::KnownNames;

/// A track's id, its settings and its instrument.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    id: TrackId,
    settings: Settings,
    instrument: Instrument,
}

/// The track's layout, wherever it stands: its settings in the file's order.
fn layout<'a>() -> ObjectLayout<Track, TrackContext<'a>> {
    <Track as HasLayout<TrackContext<'a>>>::layout()
}

impl Track {
    /// A track read from its data in the set its names are looked up in: its id, every setting taken by its
    /// declaration, a groove or generator the set lacks left out, and both octaves where they cross; then its
    /// instrument, its sound fitted to the track's type.
    pub(crate) fn from_data(
        data: &Data,
        names: &dyn KnownNames,
    ) -> Result<Track, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_TRACK_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let id = item_id(data, TrackId::from_data)?;
        let instrument = match data.get(TrackWords::INSTRUMENT) {
            None | Some(Data::Null) => Instrument::off(),
            Some(held) => Instrument::from_data(held)?,
        };
        let mut settings = layout().settings_of(&built_ins_passed_over(data, TrackWords::BUILT_IN));
        leave_out_unnamed(&mut settings, &GROOVE, names);
        leave_out_unnamed(&mut settings, &GENERATORS, names);
        let mut track = Track { id, settings, instrument };
        if track.has_crossed_octaves() {
            for end in [&LOWEST_OCTAVE, &HIGHEST_OCTAVE] {
                track.unset(end);
            }
        }
        track.instrument.fit_sound(track.get(&TRACK_TYPE));
        Ok(track)
    }

    /// A new track under an id and a name, of a type, with no other settings of its own, playing an instrument whose
    /// sound is fitted to the type.
    pub(crate) fn new(id: TrackId, name: &str, kind: TrackType, instrument: Instrument) -> Track {
        let mut track = Track { id, settings: Settings::default(), instrument };
        track.put(&NAME, Some(name.to_string()));
        track.put(&TRACK_TYPE, Some(kind));
        track.instrument.fit_sound(kind);
        track
    }

    /// The id, the settings the file writes, and the instrument last, unless it writes nothing: it is off with nothing
    /// else set.
    pub(crate) fn to_data(&self) -> Data {
        let mut pairs = layout().written(&self.settings);
        let instrument = self.instrument.to_data();
        if instrument.as_map().is_some_and(|written| !written.is_empty()) {
            pairs.push((Data::text(TrackWords::INSTRUMENT), instrument));
        }
        with_id(self.id.to_data(), &Data::Map(pairs))
    }

    /// The track's id in its song.
    pub fn id(&self) -> TrackId {
        self.id
    }

    /// The track, under another id, as a copy of it takes.
    pub(crate) fn with_new_id(&self, id: TrackId) -> Track {
        Track { id, ..self.clone() }
    }

    /// The track's name, which is only a comment: another track may have the same one.
    pub fn name(&self) -> String {
        self.own(&NAME).unwrap_or_default()
    }

    /// The track's instrument, which may play through another track's.
    pub fn own_instrument(&self) -> &Instrument {
        &self.instrument
    }

    /// The track's own instrument, to change unchecked: the model's own reading and its preview pattern alone, since
    /// every other change goes through the song's `change_instrument`.
    pub(crate) fn instrument_mut(&mut self) -> &mut Instrument {
        &mut self.instrument
    }

    /// Whether it plays drums: one drum, or a kit.
    pub fn is_drum(&self) -> bool {
        self.get(&TRACK_TYPE).is_drum()
    }

    /// How many notes of the scale its notes move: none on a drum track, whatever it holds.
    pub fn transpose(&self) -> i64 {
        match self.is_drum() {
            true => TRANSPOSE.default_value(),
            false => self.get(&TRANSPOSE),
        }
    }

    /// Stores one end of the octaves the track's notes may reach; refused, and the track unchanged, where the Lowest
    /// would stand above the Highest.
    pub(crate) fn set_octave(
        &mut self,
        end: &Setting<WholeKind>,
        octave: Option<i64>,
    ) -> Result<(), ValueError> {
        let before = self.settings.clone();
        self.set(end, octave)?;
        let (lowest, highest) = (self.get(&LOWEST_OCTAVE), self.get(&HIGHEST_OCTAVE));
        if lowest <= highest {
            return Ok(());
        }
        self.settings = before;
        let ends = [(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())];
        Err(ValueError::new(named(errors::ERR_OCTAVE_RANGE_BACKWARDS, &ends)))
    }

    fn has_crossed_octaves(&self) -> bool {
        self.get(&LOWEST_OCTAVE) > self.get(&HIGHEST_OCTAVE)
    }

    /// The settings of the generator of a kind built into the track; None where the track builds in none.
    pub fn built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        built_in_of(self.own(&BUILT_IN).as_ref(), kind)
    }

    /// Stores the settings of the generator of a kind built into the track, or takes it out with None.
    pub fn set_built_in(
        &mut self,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), ValueError> {
        let changed = with_built_in(self.own(&BUILT_IN).as_ref(), kind, settings);
        self.set(&BUILT_IN, changed)
    }

    /// Takes an item of a section that goes out of the track: a generator out of its generators.
    pub(crate) fn forget(&mut self, section: &str, name: &str) -> Result<(), ValueError> {
        match step_kind(section) {
            Some(_) => leave_out_listed(&mut self.settings, &GENERATORS, name),
            None => Ok(()),
        }
    }

    /// Gives the track an instrument of its own, as when the track it played through goes, its sound fitted to the
    /// track's type.
    pub(crate) fn set_instrument(&mut self, instrument: Instrument) {
        self.instrument = instrument;
        self.instrument.fit_sound(self.get(&TRACK_TYPE));
    }

    /// Follows a rename through the track: its groove and its generators.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) -> Result<(), ValueError> {
        if rename.is_in(SetSectionWords::GROOVES) {
            rename.follow_in(self, &GROOVE)?;
        }
        if rename.is_of_generators() {
            rename.follow_in(self, &GENERATORS)?;
        }
        Ok(())
    }
}
