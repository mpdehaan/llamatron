// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page: its settings in tabs:
//! Settings, with its name, its routing and its notes, its MIDI CC lanes, a tab for each generator built into it, and its other
//! generators.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Track;
use llamatron_model::schema::tables::limits::CC_LANES;
use llamatron_names::file_format::{Section, TrackSetting, CC_ROWS};
use llamatron_names::midi::{MAX_CC_NUMBER, MIN_CC_NUMBER};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, messages, named, names};

use crate::document::history::Renames;
use crate::document::settings::named_in;
use crate::fields::field::{Edit, Field, NumberField};
use crate::fields::settings_target::{GeneratorHolder, SettingsTarget, TrackRef};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::fields::{layout, ColumnLayout, NameLayout, PageLayout, SettingsPage};
use crate::keybindings::{KeyClass, TrackEditor as Keys};
use crate::page_core::app::App;
use crate::page_core::page::{editing_caption, follow_name, named_exists, Identity, Named};
use crate::pages::arrange::arrange_tabs::{self, built_in_kinds, tab_label_of};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

/// The most clips a built-in generator's tab lists as overriding it.
const MOST_CLIPS_LISTED: usize = 3;

pub struct TrackEditor {
    pub name: String,
}

impl TrackEditor {
    /// The track the editor edits, or None where it is gone.
    fn track<'a>(&self, app: &'a App) -> Option<&'a Track> {
        app.document.song().track(&self.name)
    }

    fn cc_tab(&self, track: &Track) -> Tab {
        let lanes = track
            .stored_value(TrackSetting::CC)
            .and_then(Data::as_list)
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        let fields = (0..CC_ROWS.len())
            .map(|lane| {
                let number = lanes.get(lane).and_then(Data::as_i64);
                let shown = number.map_or(marks::MSG_NONE_SHOWN.to_string(), |number| {
                    number.to_string()
                });
                let field = Field::number(NumberField {
                    label: &named(labels::MSG_CC_LABEL, &[(fill::NUMBER, (lane + 1).into())]),
                    number,
                    lowest: Some(MIN_CC_NUMBER),
                    highest: Some(MAX_CC_NUMBER),
                    shown: Some(shown),
                    ..NumberField::default()
                })
                .with_clear(marks::MSG_NONE_SHOWN);
                cc_handled(field, &self.name, lane)
            })
            .collect();
        Tab::new(labels::MSG_CC_LANES_TAB, vec![TabColumn::new(None, fields)])
    }

    /// A built-in generator's tab, with what it says of the clips whose own built-in of its kind overrides it.
    fn built_in_tab(&self, app: &App, kind: &'static str) -> Option<Tab> {
        let generator_ref = GeneratorRef::BuiltIn {
            holder: GeneratorHolder::Track(TrackRef::named(&self.name)),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = arrange_tabs::built_in_tab(app, &generator_ref, kind)?;
        let word = tab_label_of(kind).to_lowercase();
        let song = app.document.song();
        let mut overriding = Vec::new();
        for (index, scene) in song.scenes().iter().enumerate() {
            let Some(clip) = scene.clip_slot(&self.name) else {
                continue;
            };
            let on = clip
                .stored_value(TrackSetting::BUILT_IN)
                .and_then(|built_ins| built_ins.get(kind))
                .and_then(|settings| settings.get(file_format::GENERATOR_ENABLED))
                .is_some_and(|value| value.is_true());
            if on {
                let name = scene.name().unwrap_or_else(|| {
                    named(
                        names::MSG_NEW_SCENE_NAME,
                        &[(fill::NUMBER, (index + 1).into())],
                    )
                });
                overriding.push(named(
                    messages::MSG_BUILT_IN_OVERRIDING_CLIP,
                    &[
                        (fill::SCENE, name.as_str().into()),
                        (fill::TRACK, self.name.as_str().into()),
                    ],
                ));
            }
        }
        if !overriding.is_empty() {
            let template = if overriding.len() == 1 {
                messages::MSG_BUILT_IN_OVERRIDDEN_ONCE
            } else {
                messages::MSG_BUILT_IN_OVERRIDDEN
            };
            let clips = overriding
                .iter()
                .take(MOST_CLIPS_LISTED)
                .cloned()
                .collect::<Vec<_>>()
                .join(messages::MSG_LIST_JOIN);
            tab.remarks = vec![named(
                template,
                &[
                    (fill::WORD, word.as_str().into()),
                    (fill::COUNT, overriding.len().into()),
                    (fill::CLIPS, clips.as_str().into()),
                ],
            )];
        }
        Some(tab)
    }
}

impl Named for TrackEditor {
    fn name(&self) -> &'static str {
        "TrackEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for TrackEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = Section::TRACKS;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, Section::TRACKS, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::ARRANGE.to_string(),
            named(
                labels::MSG_TRACK_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::TRACKS).to_uppercase();
        Some(editing_caption(&what, self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }
}

impl SettingsPage for TrackEditor {
    type Target = TrackRef;

    fn target(&self) -> TrackRef {
        TrackRef::named(&self.name)
    }

    fn layout(&self, app: &App) -> PageLayout<TrackRef> {
        let Some(track) = self.track(app) else {
            return PageLayout::default();
        };
        let settings = layout::TabLayout::Columns {
            label: labels::MSG_SETTINGS_TAB,
            columns: vec![routing_column(), notes_column()],
        };
        let mut tabs = vec![settings, layout::TabLayout::Custom(self.cc_tab(track))];
        for kind in built_in_kinds() {
            tabs.extend(self.built_in_tab(app, kind).map(layout::TabLayout::Custom));
        }
        let holder = GeneratorHolder::Track(self.target());
        let crumbs = self.crumbs(app);
        let generators = arrange_tabs::generators_tab(app, &holder, crumbs);
        tabs.push(layout::TabLayout::Custom(generators));
        let name = NameLayout::Listed {
            section: Section::TRACKS,
            name: self.name.clone(),
            prompt: messages::MSG_RENAME_TRACK_PROMPT,
        };
        PageLayout {
            name: Some(name),
            tabs,
            ..PageLayout::default()
        }
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        vec![Text::styled(messages::MSG_TRANSPOSE_NOTE, Style::DIM)]
    }
}

/// The Routing column: the track's instrument, its kind, which never changes, Mute and its groove.
fn routing_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::new(TrackSetting::INSTRUMENT),
        layout::FieldLayout::new(TrackSetting::DRUM),
        layout::FieldLayout::new(TrackSetting::MUTE),
        layout::FieldLayout::new(TrackSetting::GROOVE),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_ROUTING_HEADING),
        fields,
    }
}

/// The Notes column: Transpose, the track's octave range, Default velocity, Accent and Velocity.
fn notes_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::new(TrackSetting::TRANSPOSE),
        layout::FieldLayout::new(TrackSetting::LOWEST_OCTAVE),
        layout::FieldLayout::new(TrackSetting::HIGHEST_OCTAVE),
        layout::FieldLayout::new(TrackSetting::DEFAULT_VELOCITY),
        layout::FieldLayout::new(TrackSetting::ACCENT),
        layout::FieldLayout::new(TrackSetting::VELOCITY),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_NOTES_HEADING),
        fields,
    }
}

/// The track's CC numbers with one lane's number typed or cleared, left out of the file where every lane is blank.
fn cc_lanes_after(written: Option<&Data>, lane: usize, number: Option<i64>) -> Option<Data> {
    let mut lanes: Vec<Data> = written
        .and_then(Data::as_list)
        .map(<[Data]>::to_vec)
        .unwrap_or_default();
    lanes.resize(CC_LANES, Data::Null);
    lanes[lane] = number.map_or(Data::Null, Data::whole);
    lanes
        .iter()
        .any(|lane| !lane.is_null())
        .then_some(Data::List(lanes))
}

/// Write a setting of a track by its name, or take it out of the file with None.
fn write_track(app: &mut App, track: &str, setting: &str, value: Option<Data>) {
    TrackRef::named(track).write(app, setting, value);
}

/// A setting of a track by its name, as written, a null as none.
fn track_written(app: &App, track: &str, setting: &str) -> Option<Data> {
    TrackRef::named(track)
        .stored_value(&app.document, setting)
        .filter(|value| !value.is_null())
        .cloned()
}

/// A MIDI CC lane's number typed, stepped or cleared, the lanes left out of the file where every one is blank.
fn write_cc_lane(app: &mut App, track: &str, lane: usize, number: Option<i64>) {
    let written = track_written(app, track, TrackSetting::CC);
    let value = cc_lanes_after(written.as_ref(), lane, number);
    write_track(app, track, TrackSetting::CC, value);
}

/// A MIDI CC lane with handlers writing its number and blanking it with Bksp.
fn cc_handled(field: Field, track: &str, lane: usize) -> Field {
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .on_change(move |app, change| change_cc_lane(app, &changed, lane, change))
        .on_clear(move |app| write_cc_lane(app, &cleared, lane, None))
}

/// A MIDI CC lane's number typed or stepped.
fn change_cc_lane(app: &mut App, track: &str, lane: usize, change: &Edit) {
    if let Edit::Number(number) = change {
        write_cc_lane(app, track, lane, Some(*number));
    }
}

#[cfg(test)]
mod tests;
