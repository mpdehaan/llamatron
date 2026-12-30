// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a step's chord that the Chord window shows as fields: Omit, Bass and Bass Octave.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_word::ListedWordKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{labels, marks};

use crate::file::constants::file_format::{PatternRowWords, BASS_NOTES, OMISSIONS};
use crate::objects::pattern::notes::value;
use crate::objects::pattern::Pattern;

pub static OMIT: Setting<ListedWordKind> = Setting::optional(
    PatternRowWords::OMIT,
    labels::MSG_OMIT_PATTERN_ROW_LABEL,
    ListedWordKind::as_written(OMISSIONS),
);
pub static BASS: Setting<ListedWordKind> = Setting::optional(
    PatternRowWords::BASS,
    labels::MSG_BASS_PATTERN_ROW_LABEL,
    ListedWordKind::built(bass_names),
);
pub static BASS_OCTAVE: Setting<FlagKind> =
    Setting::new(PatternRowWords::BASS_OCTAVE, labels::MSG_BASS_OCTAVE_PATTERN_ROW_LABEL, FlagKind);

fn bass_names() -> &'static [(&'static str, &'static str)] {
    static NAMES: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    NAMES.get_or_init(|| BASS_NOTES.iter().map(|(name, _)| (*name, *name)).collect())
}

/// The settings of the chord on one step of a pattern.
#[derive(Clone, Debug)]
pub struct ChordSettings {
    settings: Settings,
}

impl ChordSettings {
    pub(crate) fn from_step(pattern: &Pattern, step: usize) -> ChordSettings {
        let stored =
            |row: &'static str| value(pattern, row, step).map(|value| (row, value.clone()));
        let settings = ChordSettings::layout().into_settings();
        let rows: Vec<&str> = settings.iter().map(ObjectSetting::file_key).collect();
        let values = Data::map_of(rows.iter().copied().filter_map(stored).collect());
        ChordSettings::of(Settings::read(&values, rows.into_iter()))
    }

    pub(crate) fn write_to(
        &self,
        pattern: &mut Pattern,
        step: usize,
    ) -> Result<(), NearestValueError> {
        for setting in ChordSettings::layout().into_settings() {
            let value = setting.value().own(self).into_data();
            pattern.set_value(setting.file_key(), step, value)?;
        }
        Ok(())
    }
}

impl HasSettings for ChordSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ChordSettings {
    fn of(settings: Settings) -> ChordSettings {
        ChordSettings { settings }
    }

    fn layout() -> ObjectLayout<ChordSettings> {
        ObjectLayout::filed(vec![
            ObjectSetting::of(&OMIT).none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&BASS).none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&BASS_OCTAVE),
        ])
    }
}
