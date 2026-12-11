// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a scene.

use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::scene::{self, Scene};
use llamatron_strings::messages;

use crate::document::history::Renames;
use crate::fields::setting_specs::scene::scene_name;
use crate::fields::settings_target::{GeneratorOwner, SceneRef};
use crate::fields::{NameLayout, PageLayout, SettingsPage, TabLayout};
use crate::keybindings::{KeyClass, ScenePage as Keys};
use crate::music::lengths::{problem_line, Lengths};
use crate::page_core::page::{clock, editing_caption, HasKeyClass, Identity, ReportedTime};
use crate::pages::arrange::arrange_tabs;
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
        if self.scene(app).is_none() {
            return PageLayout::default();
        }
        let target = self.target();
        let holder = GeneratorOwner::Scene(target);
        let crumbs = self.crumbs(app);
        let mut tabs: Vec<TabLayout<SettingId>> =
            Scene::placed().into_iter().map(TabLayout::placed).collect();
        tabs.push(TabLayout::Custom(arrange_tabs::generators_tab(app, &holder, crumbs)));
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
