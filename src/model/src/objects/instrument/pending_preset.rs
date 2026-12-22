// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A preset chosen for an instrument and not loaded yet: the choice as it stands on the instrument, filled in on the
//! instrument's Presets tab, and the instrument's whole sound replaced by the preset's once it is applied.

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::text::fill;
use llamatron_strings::{messages, named};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators;
pub use llamatron_synthesis::synth::presets::SoundPreset;

use crate::addresses::pending_rows::{PendingField, PendingPart};
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::bars::{Bar, APPLY_BUTTONS};
use crate::commands::outcome::{Outcome, Status};
use crate::commands::pending_object::{PartRows, PendingObject};
use crate::constants::tabs;
use crate::fields::field_edits::{object_row, store_value};
use crate::objects::ids::TrackId;
use crate::objects::instrument::owner::InstrumentOwner;
use crate::objects::instrument::preset_choice::{PresetChoice, PresetContext};
use crate::objects::instrument::sound::Sound;
use crate::objects::setlist::shown::named_in;
use crate::pages::page::Caption;
use crate::pages::page_tab::PageTab;

/// Its only part, whose rows are the choice's.
const CHOICE: PendingPart = PendingPart { kind: spec::PRESET, place: 0 };

/// A choice of preset, made for the instrument of a track of the song open.
#[derive(Clone, Debug)]
pub struct PendingPreset {
    track: TrackId,
    choice: PresetChoice,
}

impl PendingPreset {
    pub fn new(track: TrackId, choice: PresetChoice) -> PendingPreset {
        PendingPreset { track, choice }
    }

    /// The key of the instrument it is made for.
    fn instrument(&self, song: &str) -> String {
        InstrumentOwner { song, track: self.track }.key()
    }

    /// The choice a person has made.
    pub fn choice(&self) -> &PresetChoice {
        &self.choice
    }

    /// The preset the choice comes to where the instrument stands; none where the track plays no built-in synth.
    pub fn preset(&self, scope: ReadScope<'_>) -> Option<&'static SoundPreset> {
        let (choice, around) = self.standing(scope)?;
        choice.preset(&around)
    }

    /// The choice as it stands on the instrument, and where that is; none where the track plays no built-in synth.
    fn standing(&self, scope: ReadScope<'_>) -> Option<(PresetChoice, PresetContext)> {
        let instrument = scope.setlist().instrument(&self.instrument(scope.song_name()));
        let instrument = instrument.filter(|held| held.is_built_in())?;
        let track_takes = scope.song().track_type(self.track).takes();
        let synth = Sound::of(instrument).part_type(spec::OSCILLATORS);
        let around = PresetContext { track_takes, synth };
        Some((self.choice.standing(&around), around))
    }
}

impl PendingObject for PendingPreset {
    fn caption(&self, _: ReadScope<'_>) -> Caption {
        Caption::from_text(&tabs::PRESETS.label())
    }

    fn tabs(&self, rows_of: PartRows<'_>, _: ReadScope<'_>) -> Vec<PageTab> {
        PageTab::all_placed::<PresetChoice, PresetContext>(&rows_of(CHOICE))
    }

    fn row(&self, field: PendingField, scope: ReadScope<'_>) -> Option<ResolvedRow> {
        let (choice, around) = self.standing(scope)?;
        object_row(&choice, &around, field.setting)
    }

    fn write(
        &mut self,
        field: PendingField,
        value: Option<&Data>,
        scope: ReadScope<'_>,
    ) -> Result<(), Refused> {
        let Some((mut choice, around)) = self.standing(scope) else { return Ok(()) };
        store_value(&mut choice, &around, field.setting, value)?;
        self.choice = choice;
        Ok(())
    }

    /// The instrument's whole sound replaced by the preset's, and the line saying so.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused> {
        let standing = edited.read_scope().and_then(|scope| self.standing(scope));
        let Some((choice, around)) = standing else { return Ok(Outcome::default()) };
        let Some(preset) = choice.preset(&around) else { return Ok(Outcome::default()) };
        edited.setlist.change_instrument(&self.instrument(&edited.song), |loaded| {
            loaded.load_preset(preset);
            Ok(())
        })?;
        let synth = named_in(&oscillators::offered(), &choice.synth(&around));
        let told = named(
            messages::MSG_PRESET_LOADED,
            &[(fill::SYNTH, synth.into()), (fill::PRESET, preset.name().into())],
        );
        Ok(Outcome { status: Some(Status::Told(told)), ..Outcome::default() })
    }

    fn clone_box(&self) -> Box<dyn PendingObject> {
        Box::new(self.clone())
    }

    fn tab_buttons(&self, tab: TabName) -> Option<Bar> {
        (tab == tabs::PRESETS).then_some(APPLY_BUTTONS)
    }

    fn exists(&self, scope: ReadScope<'_>) -> bool {
        self.standing(scope).is_some()
    }

    /// It stands on the Presets tab of the instrument's page.
    fn has_own_page(&self) -> bool {
        false
    }
}
