// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a track.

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
use crate::fields::field_page::{FormKeyEntry, Sides};
use crate::fields::settings_target::{GeneratorHolder, SettingsTarget, TrackRef};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::fields::{layout, ColumnLayout, NameLayout, PageLayout, SettingsPage};
use crate::keybindings::{KeyClass, TrackEditor as Keys};
use crate::page_core::app::{App, TrackSide};
use crate::page_core::page::{editing_caption, follow_name, named_exists, Identity, Named};
use crate::pages::arrange::arrange_tabs::{self, built_in_kinds, tab_label_of};
use crate::pages::arrange::track_sides::{open_side, track_sides, SideCursor};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

const MAX_LISTED_CLIPS: usize = 3;

pub struct TrackEditor {
    pub name: String,
}

impl TrackEditor {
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
                with_cc_handlers(field, &self.name, lane)
            })
            .collect();
        Tab::new(labels::MSG_CC_LANES_TAB, vec![TabColumn::new(None, fields)])
    }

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
                .take(MAX_LISTED_CLIPS)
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
            label: labels::MSG_TRACK_SETTINGS_TAB,
            columns: vec![routing_column(), notes_column()],
        };
        let mut tabs = vec![settings, layout::TabLayout::Custom(self.cc_tab(track))];
        // The generators after a gap from the track's own settings.
        let generator_tabs = built_in_kinds(track.kind())
            .into_iter()
            .filter_map(|kind| self.built_in_tab(app, kind));
        for (place, tab) in generator_tabs.enumerate() {
            let tab = if place == 0 { tab.after_gap() } else { tab };
            tabs.push(layout::TabLayout::Custom(tab));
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

    fn own_keys(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }

    fn sides(&self, app: &App) -> Option<Sides> {
        track_sides(app, &self.name, TrackSide::Track)
    }

    fn open_other_side(&self, app: &mut App) {
        open_side(app, &self.name, TrackSide::Instrument, SideCursor::OnSides);
    }
}

static OWN_KEYS: &[FormKeyEntry<TrackEditor>] = &[FormKeyEntry {
    binding: &Keys::INSTRUMENT_SIDE,
    when: |page, app, _| SettingsPage::sides(page, app).is_some(),
    action: |page, app, _| {
        open_side(app, &page.name, TrackSide::Instrument, SideCursor::InSide);
    },
}];

fn routing_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::new(TrackSetting::DRUM),
        layout::FieldLayout::new(TrackSetting::MUTE),
        layout::FieldLayout::new(TrackSetting::GROOVE),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_ROUTING_HEADING),
        fields,
    }
}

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

fn set_cc_lane(written: Option<&Data>, lane: usize, number: Option<i64>) -> Option<Data> {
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

fn write_track(app: &mut App, track: &str, setting: &str, value: Option<Data>) {
    TrackRef::named(track).write(app, setting, value);
}

fn track_written(app: &App, track: &str, setting: &str) -> Option<Data> {
    TrackRef::named(track)
        .stored_value(&app.document, setting)
        .filter(|value| !value.is_null())
        .cloned()
}

fn write_cc_lane(app: &mut App, track: &str, lane: usize, number: Option<i64>) {
    let written = track_written(app, track, TrackSetting::CC);
    let value = set_cc_lane(written.as_ref(), lane, number);
    write_track(app, track, TrackSetting::CC, value);
}

fn with_cc_handlers(field: Field, track: &str, lane: usize) -> Field {
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .on_change(move |app, change| change_cc_lane(app, &changed, lane, change))
        .on_clear(move |app| write_cc_lane(app, &cleared, lane, None))
}

fn change_cc_lane(app: &mut App, track: &str, lane: usize, change: &Edit) {
    if let Edit::Number(number) = change {
        write_cc_lane(app, track, lane, Some(*number));
    }
}

#[cfg(test)]
mod tests;
