// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's page: its settings in tabs:
//! its name and what it plays, its velocity, its tempo ramps, its shapes, the draws it resets and its other generators; under them,
//! how long it plays.

use llamatron_engine::units::percent_of;
use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Scene;
use llamatron_model::schema::tables::limits::{
    MAX_RAMP_BARS, MAX_TEMPO_PERCENT, MIN_RAMP_BARS, MIN_TEMPO_PERCENT,
};
use llamatron_names::file_format::{SceneSetting, RAMP_WAYS, TEMPO_RAMP_SETTINGS};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, messages, named, shown};

use crate::document::history::Renames;
use crate::document::settings::named_in;
use crate::fields::field::{self, NumberField};
use crate::fields::pickers::AS_WRITTEN;
use crate::fields::setting_specs::scene::{
    percent_and_tempo, percent_text, played_tempo, rational, scene_name,
};
use crate::fields::settings_target::{GeneratorHolder, SceneRef};
use crate::fields::tab_box::{self, columns_of_sections};
use crate::fields::{ColumnLayout, FieldLayout, NameLayout, PageLayout, SettingsPage, TabLayout};
use crate::keybindings::{KeyClass, ScenePage as Keys};
use crate::music::lengths::{problem_line, Lengths};
use crate::page_core::app::App;
use crate::page_core::page::{clock, editing_caption, Duration, Identity, Named};
use crate::pages::arrange::arrange_tabs::{self, bars_text, labeled, VelocityTab};
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

pub struct ScenePage {
    pub index: usize,
}

impl ScenePage {
    fn scene<'a>(&self, app: &'a App) -> Option<&'a Scene> {
        app.document.song().scenes().get(self.index)
    }

    fn scene_name(&self, app: &App) -> String {
        scene_name(app, &self.target())
    }

    /// The Tempo ramps tab: a section for each way the scene's tempo ramps, in and out.
    fn tempo_ramps_tab(&self, app: &App, scene: &Scene) -> tab_box::Tab {
        let ramps = TempoRamps {
            scene,
            target: self.target(),
            played: played_tempo(app, scene),
        };
        let mut fields = Vec::new();
        for way in RAMP_WAYS {
            fields.extend(ramps.fields(way));
        }
        tab_box::Tab::new(labels::MSG_TEMPO_RAMPS_TAB, columns_of_sections(fields))
    }
}

/// A scene's tempo ramps as the page's tab shows them: the scene, where their settings are stored, and the tempo the
/// scene plays at.
struct TempoRamps<'a> {
    scene: &'a Scene,
    target: SceneRef,
    played: Rational,
}

impl TempoRamps<'_> {
    /// One way's section of the Tempo ramps tab: its heading, marked where the ramp is set, the tempo it starts and
    /// ends at, and the bars it takes.
    fn fields(&self, way: &str) -> Vec<field::Field> {
        let over_setting = labeled(TEMPO_RAMP_SETTINGS, way, file_format::RampPart::OVER);
        let over = self.scene.stored_value(over_setting).and_then(Data::as_i64);
        let ends = [file_format::RampPart::START, file_format::RampPart::END];
        let has_an_end = ends.iter().any(|part| self.percent(way, part).is_some());
        let heading = named_in(labels::MSG_RAMP_HEADINGS, way);
        vec![
            field::Field::heading(&heading, over.is_some() && has_an_end),
            self.end_field(way, file_format::RampPart::START),
            self.end_field(way, file_format::RampPart::END),
            self.bars_field(way, over),
        ]
    }

    /// The percent of the scene's tempo a ramp starts or ends at, where it is set.
    fn percent(&self, way: &str, part: &str) -> Option<Rational> {
        rational(
            self.scene
                .stored_value(labeled(TEMPO_RAMP_SETTINGS, way, part)),
        )
    }

    /// The tempo a ramp starts or ends at: a percent of the tempo the scene plays at, shown with the tempo it makes.
    fn end_field(&self, way: &str, part: &str) -> field::Field {
        let number = self.percent(way, part);
        let blank = percent_and_tempo(&shown::percent(AS_WRITTEN), self.played);
        let shown = match number {
            None => blank.clone(),
            Some(percent) => {
                percent_and_tempo(&percent_text(percent), percent_of(self.played, percent))
            }
        };
        field::Field::number(NumberField {
            label: labeled(labels::MSG_TEMPO_RAMP_LABELS, way, part),
            number: number.map(|percent| percent.to_float().round() as i64),
            lowest: Some(MIN_TEMPO_PERCENT),
            highest: Some(MAX_TEMPO_PERCENT),
            start: AS_WRITTEN,
            shown: Some(shown),
            ..NumberField::default()
        })
        .with_clear(&blank)
        .with_label_override(&named_in(labels::MSG_RAMP_PART_LABELS, part))
        .store_in_setting(&self.target, labeled(TEMPO_RAMP_SETTINGS, way, part))
    }

    /// The bars a ramp takes, or none.
    fn bars_field(&self, way: &str, over: Option<i64>) -> field::Field {
        let part = file_format::RampPart::OVER;
        field::Field::number(NumberField {
            label: labeled(labels::MSG_TEMPO_RAMP_LABELS, way, part),
            number: over,
            lowest: Some(MIN_RAMP_BARS),
            highest: Some(MAX_RAMP_BARS),
            start: MIN_RAMP_BARS,
            shown: Some(over.map_or(marks::MSG_NONE_SHOWN.to_string(), bars_text)),
            ..NumberField::default()
        })
        .with_clear(marks::MSG_NONE_SHOWN)
        .with_label_override(&named_in(labels::MSG_RAMP_PART_LABELS, part))
        .store_in_setting(&self.target, labeled(TEMPO_RAMP_SETTINGS, way, part))
    }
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
    fn follow_renames(&mut self, renames: &Renames) {
        self.index = renames.scene_index(self.index);
    }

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
        Some(editing_caption(&what, self.scene_name(app).as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }

    fn duration(&self, app: &App) -> Duration {
        Duration::Seconds(
            Lengths::estimate(app.document.setlist(), app.document.song())
                .scene_seconds(self.index),
        )
    }
}

impl SettingsPage for ScenePage {
    type Target = SceneRef;

    fn target(&self) -> SceneRef {
        SceneRef { index: self.index }
    }

    fn layout(&self, app: &App) -> PageLayout<SceneRef> {
        let Some(scene) = self.scene(app) else {
            return PageLayout::default();
        };
        let data = scene.to_data();
        let target = self.target();
        let velocity = VelocityTab {
            document: &app.document,
            target: &target,
            above: None,
        };
        let holder = GeneratorHolder::Scene(target);
        let settings = TabLayout::Columns {
            label: labels::MSG_SETTINGS_TAB,
            columns: vec![playing_column()],
        };
        let crumbs = self.crumbs(app);
        let tabs = vec![
            settings,
            TabLayout::Custom(velocity.build()),
            TabLayout::Custom(self.tempo_ramps_tab(app, scene)),
            TabLayout::Custom(arrange_tabs::shapes_tab(app, &data, &target)),
            TabLayout::Custom(arrange_tabs::reset_draws_tab(app.document.song(), &holder)),
            TabLayout::Custom(arrange_tabs::generators_tab(app, &holder, crumbs)),
        ];
        PageLayout {
            name: Some(NameLayout::Setting(SceneSetting::NAME)),
            tabs,
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let lengths = Lengths::estimate(app.document.setlist(), app.document.song());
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
fn playing_column() -> ColumnLayout {
    let fields = vec![
        FieldLayout::new(SceneSetting::SECTION),
        FieldLayout::new(SceneSetting::REPEAT),
        FieldLayout::new(SceneSetting::LAUNCH_TOGETHER),
        FieldLayout::new(SceneSetting::SCALE),
        FieldLayout::new(SceneSetting::GROOVE),
        FieldLayout::new(SceneSetting::TEMPO),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_PLAYING_HEADING),
        fields,
    }
}

#[cfg(test)]
mod tests;
