// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's built-in sound as its page edits it: the sound's own settings and each part's type, drawn from the
//! sound's rows where the instrument's track stands, and stored back through the sound.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::instrument::SOUND;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_synthesis::synth::oscillators::Suitability;
use llamatron_synthesis::synth::sound::{part_type_setting, SoundContext, SynthSound, VOICE_PARTS};

use super::reset::ResetTarget;
use super::values::part_label;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::document::Document;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditScope, FieldLabels, SettingsTarget};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// The built-in sound of an instrument, by its name, on a kind of track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SoundRef {
    instrument: String,
    track: TrackKind,
}

impl SoundRef {
    /// The instrument's sound, its starting one where it holds none.
    fn sound(&self, setlist: &Setlist) -> Option<SynthSound> {
        setlist.instrument(&self.instrument).map(|instrument| Sound::of(instrument).synth().clone())
    }

    /// Where the sound's rows stand: the oscillators its track takes.
    fn context(&self) -> SoundContext {
        let track_takes = match self.track {
            TrackKind::Kit => Suitability::Kit,
            TrackKind::Drum => Suitability::Drum,
            TrackKind::Normal => Suitability::Any,
        };
        SoundContext { track_takes }
    }
}

impl SettingsTarget for SoundRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SoundRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let sound = self.sound(document.setlist())?;
        SynthSound::row(setting)?.value.own(&sound).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let (Some(row), Some(mut sound)) = (SynthSound::row(setting), self.sound(edited.setlist))
        else {
            return;
        };
        if row.value.store(&mut sound, &PlainValue::of(value.as_ref())).is_err() {
            return;
        }
        if let Some(instrument) = edited.setlist.instrument_mut(&self.instrument) {
            // The sound changed through its own setter, which checked the value.
            let _ = instrument.set(&SOUND, Some(sound));
        }
    }

    fn exists(&self, document: &Document) -> bool {
        document.setlist().instrument(&self.instrument).is_some()
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let row = SynthSound::row(setting)?;
        let sound = self.sound(document.setlist())?;
        Some(RowFacts::of(&row, &sound, &self.context(), &sound))
    }

    /// A part's type is labeled by its part, and its column shows its short label.
    fn field_labels(&self, facts: &RowFacts) -> Option<FieldLabels> {
        let part = VOICE_PARTS.get(facts.number?.checked_sub(1)?)?;
        Some(FieldLabels { full: part_label(part, facts.label), shown: facts.label.to_string() })
    }
}

impl InstrumentEditor {
    /// The instrument's built-in sound, on its track.
    pub(super) fn sound_ref(&self, app: &App) -> Option<SoundRef> {
        let track = self.track_kind(app, self.instrument(app)?);
        Some(SoundRef { instrument: self.name.clone(), track })
    }

    /// The fields of those of the sound's settings its types offer, each putting its part back as its type starts with
    /// the reset key.
    pub(super) fn sound_fields(
        &self,
        app: &App,
        settings: &[SettingId],
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let Some(target) = self.sound_ref(app) else {
            return Vec::new();
        };
        let Some(sound) = target.sound(app.document.setlist()) else {
            return Vec::new();
        };
        let context = TargetContext { app, target: &target };
        let is_shown = |setting: &&SettingId| {
            SynthSound::row(**setting).is_some_and(|row| row.shown.is_shown(&sound))
        };
        let field = |setting: &SettingId| {
            wiring.with_reset(ResetTarget::of_sound(*setting), setting_field(*setting, &context))
        };
        settings.iter().filter(is_shown).map(field).collect()
    }

    /// The field of a part's type.
    pub(super) fn type_fields(&self, app: &App, part: &str, wiring: &mut Wiring) -> Vec<Field> {
        let setting: Vec<SettingId> = part_type_setting(part).into_iter().collect();
        self.sound_fields(app, &setting, wiring)
    }
}
