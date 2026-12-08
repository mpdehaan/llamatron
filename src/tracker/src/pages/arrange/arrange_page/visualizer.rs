// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shows a visualizer over Arrange's clips, and steps through the visualizers.

use llamatron_strings::messages;

use super::{ArrangePage, CLIP_AREA_LEFT};
use crate::document::settings::hidden_visualizers;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::screen::text::Text;
use crate::visualizers;
use crate::visualizers::area::VisualizerArea;
use crate::visualizers::showing::Showing;
use crate::widgets::map::Map;
use crate::widgets::panels::inset_window::overlay;
use crate::widgets::Widget;

impl ArrangePage {
    pub(super) fn visible_modes(app: &App) -> Vec<&'static str> {
        let hidden = hidden_visualizers(app.document.setlist());
        visualizers::ported_modes()
            .into_iter()
            .filter(|mode| !hidden.iter().any(|each| each == mode))
            .collect()
    }

    pub(super) fn first_mode(app: &App, shown: &[&'static str]) -> Option<&'static str> {
        use llamatron_names::file_format::SetlistSetting;
        let song = app.document.song();
        let set = app.document.setlist();
        let set_visualizer = || {
            set.stored_value(SetlistSetting::VISUALIZER)
                .and_then(|value| value.as_text())
        };
        let chosen = song
            .visualizer()
            .or_else(set_visualizer)
            .and_then(|name| shown.iter().find(|mode| **mode == name).copied());
        chosen.or_else(|| shown.first().copied())
    }

    pub fn show_visualizer(&self, app: &App, mode: &str) {
        let hidden = hidden_visualizers(app.document.setlist());
        *self.visualizer.borrow_mut() = Showing::of(mode, &hidden);
    }

    pub(super) fn next_visualizer(&self, app: &mut App) {
        let shown = Self::visible_modes(app);
        if shown.is_empty() {
            app.say(messages::MSG_EVERY_VISUALIZER_HIDDEN);
            return;
        }
        let showing = self.visualizer.borrow().as_ref().map(Showing::option);
        let next = match showing {
            None => Self::first_mode(app, &shown),
            Some(option) => shown
                .iter()
                .position(|mode| *mode == option)
                .and_then(|place| shown.get(place + 1))
                .copied(),
        };
        match next {
            Some(mode) => self.show_visualizer(app, mode),
            None => *self.visualizer.borrow_mut() = None,
        }
    }

    pub(super) fn step_visualizer(&self, app: &App, step: Step) {
        let shown = Self::visible_modes(app);
        if shown.is_empty() {
            return;
        }
        let showing = self.visualizer.borrow().as_ref().map(Showing::option);
        let place = showing
            .and_then(|option| shown.iter().position(|mode| *mode == option))
            .unwrap_or(0) as i64;
        let next = (place + step.offset()).rem_euclid(shown.len() as i64) as usize;
        self.show_visualizer(app, shown[next]);
    }

    pub(super) fn shows_visualizer(&self) -> bool {
        self.visualizer.borrow().is_some()
    }

    pub(super) fn draw_visualizer(
        &self,
        app: &App,
        mut lines: Vec<Text>,
        page: PageSize,
    ) -> Vec<Text> {
        if !self.shows_visualizer() {
            return lines;
        }
        while lines.len() < page.height {
            lines.push(Text::default());
        }
        let area = VisualizerArea {
            app,
            showing: &self.visualizer,
            height: lines.len().saturating_sub(page.header),
        };
        let area_width = page.width.saturating_sub(CLIP_AREA_LEFT);
        let frame = area.draw(area_width, &mut Map::default());
        for (row, piece) in frame.iter().enumerate() {
            if let Some(line) = lines.get_mut(page.header + row) {
                *line = overlay(line, CLIP_AREA_LEFT, piece);
            }
        }
        lines
    }
}

#[derive(Clone, Copy)]
pub(super) struct PageSize {
    pub header: usize,
    pub width: usize,
    pub height: usize,
}
