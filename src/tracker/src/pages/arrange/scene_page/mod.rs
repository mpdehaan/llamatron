// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's page: its name, then its settings in tabs:
//! what it plays, its velocity, its tempo ramps, its shapes, the draws it resets and its other generators; under them,
//! how long it plays.

use llamatron_engine::units::percent_of;
use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Scene;
use llamatron_model::schema::tables::file_format::{SceneSetting, RAMP_WAYS, TEMPO_RAMP_SETTINGS};
use llamatron_model::schema::tables::limits::{
    MAX_RAMP_BARS, MAX_TEMPO_PERCENT, MIN_RAMP_BARS, MIN_TEMPO_PERCENT,
};
#[cfg(test)]
use llamatron_names::words;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, messages, named};

use crate::fields::field::{self, NumberField};
use crate::fields::owner::{Holder, SceneRef};
use crate::fields::pickers::{percent_shown, AS_WRITTEN};
use crate::fields::presented::scene::{
    percent_and_tempo, percent_text, played_tempo, rational, scene_name,
};
use crate::fields::{Column, Field, Layout, Name, SettingsPage, Tab};
use crate::keybindings::{KeyClass, ScenePage as Keys};
use crate::music::lengths::{problem_line, Lengths};
use crate::pages::arrange::arrange_tabs::{self, bars_shown, labeled};
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::page::{clock, Duration, Identity, Named};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::panels::tab_box::{self, columns_of_sections};

pub struct ScenePage {
    pub index: usize,
}

impl ScenePage {
    fn scene<'a>(&self, app: &'a App) -> Option<&'a Scene> {
        app.document.song().scenes().get(self.index)
    }

    fn scene_name(&self, app: &App) -> String {
        scene_name(app, &self.owner())
    }

    /// The Tempo ramps tab: a section for each way the scene's tempo ramps, in and out.
    fn tempo_ramps_tab(&self, app: &App, scene: &Scene) -> tab_box::Tab {
        let played = played_tempo(app, scene);
        let mut fields = Vec::new();
        for way in RAMP_WAYS {
            fields.extend(ramp_fields(scene, way, played));
        }
        tab_box::Tab::new(labels::MSG_TEMPO_RAMPS_TAB, columns_of_sections(fields))
    }
}

/// One way's section of the Tempo ramps tab: its heading, marked where the ramp is set, the tempo it starts and ends
/// at, and the bars it takes.
fn ramp_fields(scene: &Scene, way: &str, played: Rational) -> Vec<field::Field> {
    let over_setting = labeled(TEMPO_RAMP_SETTINGS, way, file_format::RampPart::OVER);
    let over = scene.get_written(over_setting).and_then(Data::as_i64);
    let ends = [file_format::RampPart::START, file_format::RampPart::END];
    let mut has_an_end = false;
    for part in ends {
        let written = scene.get_written(labeled(TEMPO_RAMP_SETTINGS, way, part));
        has_an_end = has_an_end || rational(written).is_some();
    }
    let heading = named_in(labels::MSG_RAMP_HEADINGS, way);
    let mut fields = vec![field::Field::heading(
        &heading,
        over.is_some() && has_an_end,
    )];
    for part in ends {
        fields.push(ramp_end_field(scene, way, part, played));
    }
    fields.push(ramp_bars_field(way, over));
    fields
}

/// The tempo a ramp starts or ends at: a percent of the tempo the scene plays at, shown with the tempo it makes.
fn ramp_end_field(scene: &Scene, way: &str, part: &str, played: Rational) -> field::Field {
    let setting = labeled(TEMPO_RAMP_SETTINGS, way, part);
    let number = rational(scene.get_written(setting));
    let blank = percent_and_tempo(&percent_shown(AS_WRITTEN), played);
    let shown = match number {
        None => blank.clone(),
        Some(percent) => percent_and_tempo(&percent_text(percent), percent_of(played, percent)),
    };
    let made = NumberField {
        label: labeled(labels::MSG_TEMPO_RAMP_LABELS, way, part),
        number: number.map(|percent| percent.to_float().round() as i64),
        lowest: Some(MIN_TEMPO_PERCENT),
        highest: Some(MAX_TEMPO_PERCENT),
        start: AS_WRITTEN,
        shown: Some(shown),
    };
    field::Field::number(made)
        .with_clear(&blank)
        .with_shown_label(&named_in(labels::MSG_RAMP_PART_LABELS, part))
        .writing(setting)
}

/// The bars a ramp takes, or none.
fn ramp_bars_field(way: &str, over: Option<i64>) -> field::Field {
    let part = file_format::RampPart::OVER;
    let made = NumberField {
        label: labeled(labels::MSG_TEMPO_RAMP_LABELS, way, part),
        number: over,
        lowest: Some(MIN_RAMP_BARS),
        highest: Some(MAX_RAMP_BARS),
        start: MIN_RAMP_BARS,
        shown: Some(over.map_or(marks::MSG_NONE_SHOWN.to_string(), bars_shown)),
    };
    field::Field::number(made)
        .with_clear(marks::MSG_NONE_SHOWN)
        .with_shown_label(&named_in(labels::MSG_RAMP_PART_LABELS, part))
        .writing(labeled(TEMPO_RAMP_SETTINGS, way, part))
}

impl Named for ScenePage {
    fn name(&self) -> &'static str {
        "ScenePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ScenePage {
    fn crumbs(&self, app: &App) -> Vec<String> {
        vec![
            labels::Crumb::ARRANGE.to_string(),
            named(
                labels::MSG_SCENE_CRUMB,
                &[(fill::NAME, self.scene_name(app).as_str().into())],
            ),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = labels::MSG_SCENE_CAPTION_WORD.to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.scene_name(app).as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }

    fn duration(&self, app: &App) -> Duration {
        Duration::Seconds(
            Lengths::of(app.document.get_setlist(), app.document.song()).scene_seconds(self.index),
        )
    }
}

impl SettingsPage for ScenePage {
    type Owner = SceneRef;

    fn owner(&self) -> SceneRef {
        SceneRef { index: self.index }
    }

    fn layout(&self, app: &App) -> Layout<SceneRef> {
        let Some(scene) = self.scene(app) else {
            return Layout::default();
        };
        let data = scene.to_data();
        let own = |name: &str| scene.get_written(name).and_then(Data::as_i64);
        let above = |_: &str| None;
        let holder = Holder::Scene(self.owner());
        let settings = Tab::Columns {
            label: labels::MSG_SETTINGS_TAB,
            columns: vec![playing_column()],
        };
        let crumbs = self.crumbs(app);
        let tabs = vec![
            settings,
            Tab::Made(arrange_tabs::velocity_tab(&own, &above)),
            Tab::Made(self.tempo_ramps_tab(app, scene)),
            Tab::Made(arrange_tabs::shapes_tab(app, &data)),
            Tab::Made(arrange_tabs::reset_draws_tab(app.document.song(), &holder)),
            Tab::Made(arrange_tabs::generators_tab(app, &holder, crumbs)),
        ];
        Layout {
            name: Some(Name::Setting(SceneSetting::NAME)),
            tabs,
            ..Layout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
        let length = clock(lengths.scene_seconds(self.index));
        let words = [(fill::LENGTH, length.as_str().into())];
        let length_note = named(messages::MSG_SCENE_LENGTH_NOTE, &words);
        let mut lines = vec![Text::styled(&length_note, Style::DIM)];
        lines.extend(problem_line(&lengths, self.index, width));
        lines
    }
}

/// The Playing column: the scene's section, how often it repeats, whether its clips launch together, and its scale,
/// groove and tempo.
fn playing_column() -> Column {
    let fields = vec![
        Field::of(SceneSetting::SECTION),
        Field::of(SceneSetting::REPEAT),
        Field::of(SceneSetting::LAUNCH_TOGETHER),
        Field::of(SceneSetting::SCALE),
        Field::of(SceneSetting::GROOVE),
        Field::of(SceneSetting::TEMPO),
    ];
    Column {
        heading: Some(labels::MSG_PLAYING_HEADING),
        fields,
    }
}

#[cfg(test)]
mod tests;
