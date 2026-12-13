// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shows a visualizer over Arrange's clips, and steps through the visualizers.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::{setlist, song};
use llamatron_strings::messages;

use super::{ArrangePage, CLIP_AREA_LEFT};
use crate::keys::stepping::StepWay;
use crate::prelude::*;
use crate::visualizers;
use crate::visualizers::area::VisualizerArea;
use crate::visualizers::showing::RunningVisualizer;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::inset_window::overlay;
use crate::widgets::Widget;

impl ArrangePage {
    pub(super) fn visible_modes(app: &App) -> Vec<&'static str> {
        let hidden =
            app.session.document.setlist().own(&setlist::HIDDEN_VISUALIZERS).unwrap_or_default();
        visualizers::ported_modes()
            .into_iter()
            .filter(|mode| !hidden.iter().any(|each| each == mode))
            .collect()
    }

    pub(super) fn first_mode(app: &App, shown: &[&'static str]) -> Option<&'static str> {
        let song = app.session.document.song();
        let set = app.session.document.setlist();
        let chosen = song
            .own(&song::VISUALIZER)
            .or_else(|| set.own(&setlist::VISUALIZER))
            .map(ClosedSet::word)
            .and_then(|name| shown.iter().find(|mode| **mode == name).copied());
        chosen.or_else(|| shown.first().copied())
    }

    pub(crate) fn show_visualizer(&self, app: &App, mode: &str) {
        let hidden =
            app.session.document.setlist().own(&setlist::HIDDEN_VISUALIZERS).unwrap_or_default();
        *self.visualizer.borrow_mut() = RunningVisualizer::of(mode, &hidden);
    }

    pub(super) fn next_visualizer(&self, app: &mut App) {
        let shown = Self::visible_modes(app);
        if shown.is_empty() {
            app.say(messages::MSG_EVERY_VISUALIZER_HIDDEN);
            return;
        }
        let showing = self.visualizer.borrow().as_ref().map(RunningVisualizer::option);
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

    pub(super) fn step_visualizer(&self, app: &App, step: StepWay) {
        let shown = Self::visible_modes(app);
        if shown.is_empty() {
            return;
        }
        let showing = self.visualizer.borrow().as_ref().map(RunningVisualizer::option);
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
        if !self.shows_visualizer() || app.view.visualizer_fills_screen {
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

    /// The visualizer's frame over the whole window, in a take whose visualizer fills it, while the visualizer has the
    /// screen; None while Arrange has it, or where no visualizer shows.
    pub(super) fn take_frame(&self, app: &App, size: Size) -> Option<Vec<Text>> {
        let has_screen =
            self.visualizer.borrow().as_ref().is_some_and(RunningVisualizer::has_screen);
        if !(app.view.visualizer_fills_screen && has_screen) {
            return None;
        }
        let area = VisualizerArea { app, showing: &self.visualizer, height: size.height };
        Some(area.draw(size.width, &mut Map::default()))
    }
}

#[derive(Clone, Copy)]
pub(super) struct PageSize {
    pub(crate) header: usize,
    pub(crate) width: usize,
    pub(crate) height: usize,
}
