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
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::synth::oscillators::NotePlacer;

pub use self::settings::{
    TrackContext, ACCENT, BUILT_IN, CC, DEFAULT_VELOCITY, GENERATORS, GROOVE, HIGHEST_OCTAVE,
    LOWEST_OCTAVE, MUTE, NAME, SOLO, TRANSPOSE, VELOCITY,
};
use crate::file::constants::file_format::{SetSectionWords, TrackWords};
use crate::kinds::checked::{leave_out_listed, leave_out_unnamed};
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::generators::hand_playing::HandPlaying;
use crate::objects::generators::registry::GeneratorEntry;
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
        let known = built_ins_passed_over(data, TrackWords::BUILT_IN);
        let mut settings = Track::settings_layout().settings_of(&known);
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
        let mut pairs = Track::settings_layout().written(&self.settings);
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

    /// How a kind of generator plays the track's own instrument, and what places that instrument's notes; None for a
    /// kind that plays it as any other, and for an instrument that no hand frets.
    pub(crate) fn hand_playing(&self, kind: &str) -> Option<(HandPlaying, NotePlacer)> {
        let playing = GeneratorEntry::of_kind(kind)?.hand_playing?;
        Some((playing, self.own_instrument().note_placer()?))
    }

    /// The settings of the generator of a kind that a page shows for the track: those stored, else those that one
    /// starts as there, in the instrument's own tuning where a hand frets it; None for no kind.
    pub(crate) fn shown_built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        let stored = self.built_in(kind);
        match self.hand_playing(kind) {
            Some((playing, placer)) => playing.of_track(stored, &placer),
            None => stored.or_else(|| GeneratorSettings::of_kind(kind)),
        }
    }

    /// The generator of a kind that the track plays its clips through: the one built into it where it is switched on,
    /// or where a hand frets the track's instrument and the kind is always on there.
    pub(crate) fn built_in_played(&self, kind: &str) -> Option<GeneratorSettings> {
        match self.hand_playing(kind) {
            Some(_) => self.shown_built_in(kind),
            None => self.built_in(kind).filter(GeneratorSettings::is_switched_on),
        }
    }

    /// The settings of a generator of a kind that is not the track's own, such as a clip's, as they play on the track: in
    /// its instrument's tuning where a hand frets it and they name none that it can be in.
    pub fn tuned_to_instrument(
        &self,
        kind: &str,
        settings: GeneratorSettings,
    ) -> GeneratorSettings {
        match self.hand_playing(kind) {
            Some((playing, placer)) => playing.tuned_by(settings, &placer),
            None => settings,
        }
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
