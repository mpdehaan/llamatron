// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track as a set stores it: its settings, each reached through its declaration (`track.get(&MUTE)`,
//! `track.set(&ACCENT, value)`), which checks a value and refuses a bad one with its text; and its instrument.

pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, SettingsTab};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

pub use self::settings::{
    TrackContext, ACCENT, BUILT_IN, CC, CHAINS, DEFAULT_VELOCITY, DRUM, GROOVE, HIGHEST_OCTAVE,
    KIT, LOWEST_OCTAVE, MUTE, SOLO, TRANSPOSE, VELOCITY,
};
use crate::file::constants::file_format::{SetSectionWords, TrackWords};
use crate::kinds::checked::{leave_out_listed, leave_out_unnamed};
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::generators::GeneratorSettings;
use crate::objects::instrument::Instrument;
use crate::objects::rename::Rename;
use crate::objects::song::built_ins_passed_over;
use crate::objects::track_type::TrackType;
use crate::schema::validation::KnownNames;

/// A track's settings and its instrument.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    settings: Settings,
    instrument: Instrument,
}

/// The track's layout, wherever it stands: its settings in the file's order.
fn layout<'a>() -> ObjectLayout<Track, TrackContext<'a>> {
    <Track as HasLayout<TrackContext<'a>>>::layout()
}

impl Track {
    /// A track read from its data in the set its names are looked up in: every setting taken by its declaration, a
    /// groove or chain the set lacks left out, and both octaves where they cross; then its instrument, its sound
    /// fitted to the track's type.
    pub fn from_data(data: &Data, names: &dyn KnownNames) -> Result<Track, RefusalWithNearest> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(RefusalWithNearest::new(named(
                errors::ERR_TRACK_EXPECTED_SETTINGS,
                &[(fill::DATA, (&data).into())],
            )));
        }
        let instrument = match data.get(TrackWords::INSTRUMENT) {
            None | Some(Data::Null) => Instrument::off(),
            Some(held) => Instrument::from_data(held)?,
        };
        let mut settings = layout().settings_of(&built_ins_passed_over(&data, BUILT_IN.name()));
        leave_out_unnamed(&mut settings, &GROOVE, names);
        leave_out_unnamed(&mut settings, &CHAINS, names);
        let mut track = Track { settings, instrument };
        if track.has_crossed_octaves() {
            for end in [&LOWEST_OCTAVE, &HIGHEST_OCTAVE] {
                // Taking a setting out is never refused.
                let _ = track.set(end, None);
            }
        }
        track.instrument.fit_sound(track.kind());
        Ok(track)
    }

    /// A new track of a type, with no settings of its own but what marks its type, playing an instrument whose sound
    /// is fitted to the type.
    pub fn new(kind: TrackType, instrument: Instrument) -> Track {
        let mut track = Track { settings: Settings::default(), instrument };
        let marked = match kind {
            TrackType::Normal => None,
            TrackType::Drum => Some(&DRUM),
            TrackType::Kit => Some(&KIT),
        };
        if let Some(marked) = marked {
            // A flag always takes true.
            let _ = track.set(marked, Some(true));
        }
        track.instrument.fit_sound(kind);
        track
    }

    /// The settings the file writes, and the instrument last, unless it is off with nothing else set.
    pub fn to_data(&self) -> Data {
        let mut pairs = layout().written(&self.settings);
        if self.instrument != Instrument::off() {
            pairs.push((TrackWords::INSTRUMENT, self.instrument.to_data()));
        }
        Data::map_of(pairs)
    }

    /// The row of one of the track's settings, as its page draws it.
    pub fn row<'a>(id: SettingId) -> Option<SettingRow<Track, TrackContext<'a>>> {
        layout().row(id)
    }

    /// Every one of the track's rows, in the file's order.
    pub fn rows<'a>() -> Vec<SettingRow<Track, TrackContext<'a>>> {
        layout().rows()
    }

    /// The tabs the track's page places its settings on.
    pub fn placed() -> Vec<SettingsTab> {
        layout().placed()
    }

    /// The track's instrument, which may play through another track's.
    pub fn own_instrument(&self) -> &Instrument {
        &self.instrument
    }

    /// The track's own instrument, to change.
    pub fn instrument_mut(&mut self) -> &mut Instrument {
        &mut self.instrument
    }

    pub fn kind(&self) -> TrackType {
        TrackType::of(self.get(&DRUM), self.get(&KIT))
    }

    /// Whether it plays drums: one drum, or a kit.
    pub fn is_drum(&self) -> bool {
        self.kind().is_drum()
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
    pub fn set_octave(
        &mut self,
        end: &SettingDeclaration<WholeKind>,
        octave: Option<i64>,
    ) -> Result<(), Refusal> {
        let before = self.settings.clone();
        self.set(end, octave)?;
        let (lowest, highest) = (self.get(&LOWEST_OCTAVE), self.get(&HIGHEST_OCTAVE));
        if lowest <= highest {
            return Ok(());
        }
        self.settings = before;
        let ends = [(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())];
        Err(Refusal::new(named(errors::ERR_OCTAVE_RANGE_BACKWARDS, &ends)))
    }

    fn has_crossed_octaves(&self) -> bool {
        self.get(&LOWEST_OCTAVE) > self.get(&HIGHEST_OCTAVE)
    }

    /// The settings of the generator of a kind built into the track; None where the track builds in none.
    pub fn built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        built_in_of(self.settings.held(BUILT_IN.name()), kind)
    }

    /// Stores the settings of the generator of a kind built into the track, or takes it out with None.
    pub fn set_built_in(
        &mut self,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), Refusal> {
        let changed = with_built_in(self.settings.held(BUILT_IN.name()), kind, settings);
        self.set(&BUILT_IN, changed)
    }

    /// Takes a generator or a chain out of the track's chains.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        leave_out_listed(&mut self.settings, &CHAINS, name);
    }

    /// Gives the track an instrument of its own, as when the track it played through goes, its sound fitted to the
    /// track's type.
    pub(crate) fn set_instrument(&mut self, instrument: Instrument) {
        self.instrument = instrument;
        self.instrument.fit_sound(self.kind());
    }

    /// Follows a rename through the track: its groove, its chains, and, for a track renamed, its built-in generators and
    /// the track its instrument plays through.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(SetSectionWords::GROOVES) {
            self.settings.change(&GROOVE, |groove| rename.follow_in(groove));
        }
        if rename.is_of_generators() {
            self.settings.change(&CHAINS, |chains| rename.follow_in(chains));
        }
        if rename.is_in(SetSectionWords::TRACKS) {
            self.settings.change(&BUILT_IN, |built_ins| rename.follow_in_built_ins(built_ins));
            self.instrument.follow_rename(rename);
        }
    }
}
