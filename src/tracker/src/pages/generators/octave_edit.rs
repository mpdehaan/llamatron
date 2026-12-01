// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An end of a generator's range of octaves edited wherever the generator lives, a named one or one built into a track
//! or a clip: ENTER asks for it as the set's octave labels show it, and a number typed or `[` and `]` write it within
//! the ends its description and the range's other end leave, the default left out of the file.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_names::file_format::TrackSetting;

use crate::forms::nodes::Edit;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::plugin_editor::octave_limits;
use crate::settings::shown_octave;
use crate::tables::generator_views::{view_of, SettingView};
use crate::ui::app::App;

/// An end of a range of octaves on a generator's page: the generator's kind, whose view holds the other end, and the
/// end's setting, label and default.
pub struct OctaveEnd {
    pub kind: &'static str,
    pub setting: &'static str,
    pub label: &'static str,
    pub default: i64,
}

/// The end of a range of octaves a view of a generator's page shows, where it shows one.
pub fn octave_end(kind: &'static str, view: &SettingView) -> Option<OctaveEnd> {
    let SettingView::Octave {
        setting,
        label,
        default,
    } = *view
    else {
        return None;
    };
    Some(OctaveEnd {
        kind,
        setting,
        label,
        default,
    })
}

/// The prompt for an end of a range of octaves: its value and the ends it may take, as the set's octave labels show
/// them.
pub fn octave_asked(app: &App, home: &GeneratorHome, end: &OctaveEnd) -> Edit {
    let (lowest, highest) = octave_range(app, home, end);
    let current = octave_of(app, home, end.setting, end.default);
    let setlist = app.document.get_setlist();
    Edit::AskNumber {
        title: end.label.to_string(),
        value: shown_octave(setlist, current),
        lowest: Some(shown_octave(setlist, lowest)),
        highest: Some(shown_octave(setlist, highest)),
    }
}

/// Do what an edit does to an end of a range of octaves, saying whether it was one an octave answers: a number typed or
/// a step.
pub fn edit_octave(app: &mut App, home: &GeneratorHome, end: &OctaveEnd, edit: &Edit) -> bool {
    let (lowest, highest) = octave_range(app, home, end);
    let moved = match edit {
        Edit::Number(shown) => shown - shown_octave(app.document.get_setlist(), 0),
        Edit::Adjust(offset) => (octave_of(app, home, end.setting, end.default) + offset)
            .clamp(MIN_OCTAVE, MAX_OCTAVE)
            .clamp(lowest, highest),
        _ => return false,
    };
    let value = (moved != end.default).then_some(Data::whole(moved));
    home.set_setting(app, end.setting, value);
    true
}

/// An end of a range of octaves as the generator holds it, its default where the file leaves it out.
fn octave_of(app: &App, home: &GeneratorHome, setting: &str, default: i64) -> i64 {
    let written = home.setting(app, setting);
    written.as_ref().and_then(Data::as_i64).unwrap_or(default)
}

/// The lowest and highest an end of a range of octaves may be: its description's, and never past the range's other end.
fn octave_range(app: &App, home: &GeneratorHome, end: &OctaveEnd) -> (i64, i64) {
    let (lowest, highest) = octave_limits(end.kind, end.setting);
    match end.setting {
        TrackSetting::LOWEST_OCTAVE => (
            lowest,
            other_end(app, home, end, TrackSetting::HIGHEST_OCTAVE).unwrap_or(highest),
        ),
        TrackSetting::HIGHEST_OCTAVE => (
            other_end(app, home, end, TrackSetting::LOWEST_OCTAVE).unwrap_or(lowest),
            highest,
        ),
        _ => (lowest, highest),
    }
}

/// The range's other end, by its setting, where the generator's page shows one.
fn other_end(app: &App, home: &GeneratorHome, end: &OctaveEnd, other: &str) -> Option<i64> {
    for view in view_of(end.kind)?.every_setting() {
        if let SettingView::Octave {
            setting, default, ..
        } = view
        {
            if *setting == other {
                return Some(octave_of(app, home, other, *default));
            }
        }
    }
    None
}
