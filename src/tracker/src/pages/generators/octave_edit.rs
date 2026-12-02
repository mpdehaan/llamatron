// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An end of a generator's range of octaves wherever the generator lives, a named one or one built into a track or a
//! clip: a number in the set's octave labels, typed or stepped within the ends its description and the range's other end
//! leave, and written with the default left out of the file.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::TrackSetting;

use crate::document::settings::shown_octave;
use crate::fields::field::Edit;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::{acting, octave_limits};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::tables::generator_views::view_of;

/// An end of a range of octaves on a generator's page: the generator's kind, whose view holds the other end, and the
/// end's setting, label and default.
pub struct OctaveEnd {
    pub kind: &'static str,
    pub setting: &'static str,
    pub label: &'static str,
    pub default: i64,
}

/// Write an end of a range of octaves typed or stepped, as the set's octave labels show it, saying whether the edit was
/// one an octave answers.
pub fn edit_octave(
    app: &mut App,
    generator_ref: &GeneratorRef,
    end: &OctaveEnd,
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

impl OctaveEnd {
    /// The lowest and highest the end may be: its description's, and never past the range's other end, read as the
    /// generator holds it.
    pub fn range(&self, written: &dyn Fn(&str) -> Option<i64>) -> (i64, i64) {
        let (lowest, highest) = octave_limits(self.kind, self.setting);
        match self.setting {
            TrackSetting::LOWEST_OCTAVE => (
                lowest,
                self.other_end(written, TrackSetting::HIGHEST_OCTAVE)
                    .unwrap_or(highest),
            ),
            TrackSetting::HIGHEST_OCTAVE => (
                self.other_end(written, TrackSetting::LOWEST_OCTAVE)
                    .unwrap_or(lowest),
                highest,
            ),
            _ => (lowest, highest),
        }
    }

    /// The range's other end, by its setting, where the generator's page shows one, its default where none is written.
    fn other_end(&self, written: &dyn Fn(&str) -> Option<i64>, other: &str) -> Option<i64> {
        for view in view_of(self.kind)?.every_setting() {
            let end = acting(view).octave_end(self.kind);
            if let Some(end) = end.filter(|end| end.setting == other) {
                return Some(written(other).unwrap_or(end.default));
            }
        }
        None
    }
}
