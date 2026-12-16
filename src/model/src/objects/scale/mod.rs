// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale the set names: its root and its type, reached through their declarations (`scale.get(&ROOT)`).

pub mod new_scale;
pub(crate) mod pickers;
pub(crate) mod settings;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, SettingsTab};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::constants::tabs;
use crate::file::constants::file_format::ScaleWords;
use crate::fundamentals::chord_text::ChordScale;
use crate::objects::scale::settings::scale_layout;
pub use crate::objects::scale::settings::{KIND, ROOT};
use crate::values::note::{Expression, Note, Spelling};
use crate::values::scale::{Scale, ScaleType};

/// A scale the set names: a root and a type.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedScale {
    settings: Settings,
}

/// The keys a scale written in place holds, its root and its type, and nothing else.
const SCALE_KEYS: [&str; 2] = [ScaleWords::ROOT, ScaleWords::TYPE];

impl NamedScale {
    /// The one tab a scale's page places its settings on, under its name.
    pub fn placed() -> Vec<SettingsTab> {
        let columns = vec![(None, vec![ROOT.id(), KIND.id()])];
        vec![SettingsTab { name: tabs::NO_TAB, top: Vec::new(), columns }]
    }

    /// A scale read from its data: its root and its type and nothing else, each refused in its check's words where
    /// the check refuses it, since a scale never stands without either.
    pub(crate) fn from_data(data: &Data) -> Result<NamedScale, NearestValueError> {
        let pairs = data.as_map().unwrap_or(&[]);
        let names: Vec<&str> = pairs.iter().filter_map(|(key, _)| key.as_str()).collect();
        let exact =
            names.len() == SCALE_KEYS.len() && SCALE_KEYS.iter().all(|key| names.contains(key));
        if !exact {
            return Err(NearestValueError::new(named(
                errors::ERR_EXPECTED_ROOT_AND_TYPE,
                &[(fill::DATA, data.into())],
            )));
        }
        let written = |name| data.get(name).unwrap_or(&Data::Null);
        let refused = ROOT.taken(written(ScaleWords::ROOT)).err();
        if let Some(refused) = refused.or_else(|| KIND.taken(written(ScaleWords::TYPE)).err()) {
            return Err(NearestValueError::without_nearest(refused.error));
        }
        Ok(NamedScale { settings: scale_layout().settings_of(data) })
    }

    /// A scale of a root note's name and a scale type's name, as the scale's settings check them.
    pub fn of(root: &str, kind: &str) -> Result<NamedScale, NearestValueError> {
        NamedScale::from_data(&Data::map_of(vec![
            (ScaleWords::ROOT, Data::text(root)),
            (ScaleWords::TYPE, Data::text(kind)),
        ]))
    }

    pub fn to_data(&self) -> Data {
        Data::map_of(scale_layout().written(&self.settings))
    }

    pub(crate) fn scale_type(&self) -> Option<ScaleType> {
        ScaleType::named(&self.get(&KIND).trim().to_uppercase().replace(' ', "_"))
    }

    /// The scale as chord names and numerals are spelled in it, or None for a type no chord text knows.
    pub fn chord_scale(&self) -> Option<ChordScale> {
        ChordScale::new(&self.get(&ROOT), &self.get(&KIND))
    }

    /// The scale with its root in an octave.
    pub fn scale_at(&self, octave: i64) -> Result<Scale, ValueError> {
        let written = self.get(&ROOT);
        let spelling = Spelling { name: &written, octave };
        let root = Note::new(spelling, Expression::default())?;
        let kind = self.scale_type().ok_or_else(|| {
            ValueError::new(named(
                errors::ERR_NO_SUCH_SCALE_TYPE,
                &[(fill::KIND, self.get(&KIND).as_str().into())],
            ))
        })?;
        Ok(Scale::new(root, kind))
    }
}

impl HasSettings for NamedScale {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for NamedScale {
    fn of(settings: Settings) -> NamedScale {
        NamedScale { settings }
    }

    fn layout() -> ObjectLayout<NamedScale> {
        scale_layout()
    }
}
