// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a scene.

use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_core::editing::word::ClosedSet;
use llamatron_engine::units::percent_of;
use llamatron_math::rational::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::RAMP_WAYS;
use llamatron_model::objects::choices::ramp::{RampPart, RampWay};
use llamatron_model::objects::scene::{self, Scene, SceneContext};
use llamatron_model::schema::tables::limits::{
    MAX_RAMP_BARS, MAX_TEMPO_PERCENT, MIN_RAMP_BARS, MIN_TEMPO_PERCENT,
};
use llamatron_strings::{messages, shown};

use crate::document::history::Renames;
use crate::fields::field::{self, Clearing, NumberField};
use crate::fields::pickers::AS_WRITTEN;
use crate::fields::setting_specs::scene::{
    percent_and_tempo, percent_text, played_tempo, scene_name,
};
use crate::fields::settings_target::{GeneratorOwner, SceneRef};
use crate::fields::tab_box::{self, columns_of_sections};
use crate::fields::{NameLayout, PageLayout, SettingsPage, TabLayout};
use crate::keybindings::{KeyClass, ScenePage as Keys};
use crate::music::lengths::{problem_line, Lengths};
use crate::page_core::page::{clock, editing_caption, HasKeyClass, Identity, ReportedTime};
use crate::pages::arrange::arrange_tabs::{self, bars_text, VelocityTab};
use crate::prelude::*;
use crate::screen::drawing::Styles;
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

    fn tempo_ramps_tab(&self, app: &App, scene: &Scene) -> tab_box::FieldTab {
        let ramps = TempoRamps { scene, target: self.target(), played: played_tempo(app, scene) };
        let mut fields = Vec::new();
        for way in RAMP_WAYS {
            fields.extend(ramps.fields(way));
        }
        tab_box::FieldTab::new(labels::MSG_TEMPO_RAMPS_TAB, columns_of_sections(fields))
    }
}

struct TempoRamps<'a> {
    scene: &'a Scene,
    target: SceneRef,
    played: Rational,
}

impl TempoRamps<'_> {
    fn fields(&self, way: &str) -> Vec<field::Field> {
        let over = self.whole(way, file_format::RampPartWords::OVER);
        let ends = [file_format::RampPartWords::START, file_format::RampPartWords::END];
        let has_an_end = ends.iter().any(|part| self.percent(way, part).is_some());
        let heading = RampWay::from_word(way).map_or(way, |value| value.shown_name());
        vec![
            field::Field::heading(heading, over.is_some() && has_an_end),
            self.end_field(way, file_format::RampPartWords::START),
            self.end_field(way, file_format::RampPartWords::END),
            self.bars_field(way, over),
        ]
    }

    /// The row of one part of the scene's tempo ramp.
    fn row(&self, way: &str, part: &str) -> Option<SettingRow<Scene, SceneContext<'static>>> {
        Scene::row(scene::tempo_ramp_key(way, part)?)
    }

    /// One part of the scene's tempo ramp, as the scene holds it.
    fn own(&self, way: &str, part: &str) -> PlainValue {
        self.row(way, part).map_or(PlainValue::Nothing, |row| row.value.own(self.scene))
    }

    /// The label of one part of the scene's tempo ramp.
    fn label(&self, way: &str, part: &str) -> &'static str {
        self.row(way, part).map_or("", |row| row.label)
    }

    fn percent(&self, way: &str, part: &str) -> Option<Rational> {
        Rational::from_plain(&self.own(way, part))
    }

    fn whole(&self, way: &str, part: &str) -> Option<i64> {
        i64::from_plain(&self.own(way, part))
    }

    /// A tempo ramp's field stored through the scene's own key for its part.
    fn stored(&self, field: field::Field, way: &str, part: &str) -> field::Field {
        match scene::tempo_ramp_key(way, part) {
            Some(key) => field.store_in_setting(&self.target, key),
            None => field,
        }
    }

    fn end_field(&self, way: &str, part: &str) -> field::Field {
        let number = self.percent(way, part);
        let blank = percent_and_tempo(&shown::percent(AS_WRITTEN), self.played);
        let shown = match number {
            None => blank,
            Some(percent) => {
                percent_and_tempo(&percent_text(percent), percent_of(self.played, percent))
            }
        };
        let field = field::Field::number(NumberField {
            label: self.label(way, part),
            number: number.map(|percent| percent.to_float().round() as i64),
            lowest: Some(MIN_TEMPO_PERCENT),
            highest: Some(MAX_TEMPO_PERCENT),
            start: AS_WRITTEN,
            shown: Some(shown),
            ..NumberField::default()
        })
        .with_clear(Clearing::Reset)
        .with_label_override(RampPart::from_word(part).map_or(part, |value| value.shown_name()));
        self.stored(field, way, part)
    }

    fn bars_field(&self, way: &str, over: Option<i64>) -> field::Field {
        let part = file_format::RampPartWords::OVER;
        let field = field::Field::number(NumberField {
            label: self.label(way, part),
            number: over,
            lowest: Some(MIN_RAMP_BARS),
            highest: Some(MAX_RAMP_BARS),
            start: MIN_RAMP_BARS,
            shown: Some(over.map_or(marks::MSG_NONE_SHOWN.to_string(), bars_text)),
            ..NumberField::default()
        })
        .with_clear(Clearing::Clear)
        .with_label_override(RampPart::from_word(part).map_or(part, |value| value.shown_name()));
        self.stored(field, way, part)
    }
}

impl HasKeyClass for ScenePage {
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
            named(labels::MSG_SCENE_CRUMB, &[(fill::NAME, self.scene_name(app).as_str().into())]),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = labels::MSG_SCENE_CAPTION_WORD.to_uppercase();
        Some(editing_caption(&what, self.scene_name(app).as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }

    fn duration(&self, app: &App) -> ReportedTime {
        ReportedTime::Seconds(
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
        let target = self.target();
        let velocity = VelocityTab { document: &app.document, target: &target, above: None };
        let holder = GeneratorOwner::Scene(target);
        let crumbs = self.crumbs(app);
        let mut tabs: Vec<TabLayout<SettingId>> =
            Scene::placed().into_iter().map(TabLayout::placed).collect();
        tabs.extend([
            TabLayout::Custom(velocity.build()),
            TabLayout::Custom(self.tempo_ramps_tab(app, scene)),
            TabLayout::Custom(arrange_tabs::shapes_tab(app, &target)),
            TabLayout::Custom(arrange_tabs::reset_draws_tab(&app.document, &holder)),
            TabLayout::Custom(arrange_tabs::generators_tab(app, &holder, crumbs)),
        ]);
        PageLayout {
            name: Some(NameLayout::Setting(scene::NAME.id())),
            tabs,
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let lengths = Lengths::estimate(app.document.setlist(), app.document.song());
        let length = clock(lengths.scene_seconds(self.index));
        let words = [(fill::LENGTH, length.as_str().into())];
        let length_note = named(messages::MSG_SCENE_LENGTH_NOTE, &words);
        let mut lines = vec![Text::styled(&length_note, Styles::DIM)];
        lines.extend(problem_line(&lengths, self.index, width));
        lines
    }
}

#[cfg(test)]
mod tests;
