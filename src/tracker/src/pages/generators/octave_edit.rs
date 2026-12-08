// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Edits the lowest or the highest octave of a generator's range, and stops the two from crossing.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::document::settings::shown_octave;
use crate::fields::field::Edit;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::{octave_limits, view_behavior};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::tables::generator_views::view_of;

pub struct OctaveLimit {
    pub kind: &'static str,
    pub setting: GeneratorField,
    pub label: &'static str,
    pub default: i64,
}

/// The edit's number is in the set's octave labels. Returns false if the edit is not a number.
pub fn edit_octave(
    app: &mut App,
    generator_ref: &GeneratorRef,
    end: &OctaveLimit,
    edit: &Edit,
) -> bool {
    let Edit::Number(shown) = edit else {
        return false;
    };
    let octave = shown - shown_octave(app.document.setlist(), 0);
    let value = (octave != end.default).then_some(Data::whole(octave));
    generator_ref.write(app, end.setting, value);
    true
}

impl OctaveLimit {
    pub fn range(&self, written: &dyn Fn(GeneratorField) -> Option<i64>) -> (i64, i64) {
        let (lowest, highest) = octave_limits(self.kind, self.setting);
        match self.setting {
            GeneratorField::VoicingLowestOctave => (
                lowest,
                self.other_limit(written, GeneratorField::VoicingHighestOctave)
                    .unwrap_or(highest),
            ),
            GeneratorField::VoicingHighestOctave => (
                self.other_limit(written, GeneratorField::VoicingLowestOctave)
                    .unwrap_or(lowest),
                highest,
            ),
            _ => (lowest, highest),
        }
    }

    fn other_limit(
        &self,
        written: &dyn Fn(GeneratorField) -> Option<i64>,
        other: GeneratorField,
    ) -> Option<i64> {
        for view in view_of(self.kind)?.every_setting() {
            let end = view_behavior(view).octave_limit(self.kind);
            if let Some(end) = end.filter(|end| end.setting == other) {
                return Some(written(other).unwrap_or(end.default));
            }
        }
        None
    }
}
