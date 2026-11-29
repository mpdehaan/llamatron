// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's visualizers: the modes it can show, and stepping and showing one.

use super::{
    messages, visualizers, App, ArrangePage, Showing, Text, CLIP_AREA_LEFT, HALVES, NAME_ROWS_UP,
};
use crate::stepping::Step;

impl ArrangePage {
    /// The visualizer modes the key steps through, every mode built but those the set hides, in order.
    pub(super) fn shown_modes(app: &App) -> Vec<&'static str> {
        let hidden = crate::settings::hidden_visualizers(app.document.get_setlist());
        visualizers::ported_modes()
            .into_iter()
            .filter(|mode| !hidden.iter().any(|each| each == mode))
            .collect()
    }

    /// The mode the visualizer key shows first: the song's choice, else the set's, when it is shown, and otherwise the first
    /// shown.
    pub(super) fn first_mode(app: &App, shown: &[&'static str]) -> Option<&'static str> {
        use llamatron_model::schema::tables::file_format::{SetlistSetting, SongSetting};
        let song = app.document.song();
        let set = app.document.get_setlist();
        let chosen = song
            .get_written(SongSetting::VISUALIZER)
            .or_else(|| set.get_written(SetlistSetting::VISUALIZER))
            .and_then(|value| value.as_str())
            .and_then(|name| shown.iter().find(|mode| **mode == name).copied());
        chosen.or_else(|| shown.first().copied())
    }

    /// Show a visualizer mode over the clip area, fresh.
    pub fn show_visualizer(&self, app: &App, mode: &str) {
        let hidden = crate::settings::hidden_visualizers(app.document.get_setlist());
        *self.visualizer.borrow_mut() = Showing::of(mode, &hidden);
    }

    /// Show the first mode, or the next one shown, or the clips again after the last.
    pub(super) fn next_visualizer(&self, app: &mut App) {
        let shown = Self::shown_modes(app);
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

    /// Show the mode before or after the one showing among those shown, going round, as [ and ] step through a cycle.
    pub(super) fn step_visualizer(&self, app: &App, step: Step) {
        let shown = Self::shown_modes(app);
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

    /// Whether a visualizer shows over the clip area.
    pub(super) fn shows_visualizer(&self) -> bool {
        self.visualizer.borrow().is_some()
    }

    /// The page's lines with the visualizer's frame over the clip area, from below the track names to the last line, and
    /// the mode's name over it for a while when it changes.
    pub(super) fn visualized(
        &self,
        app: &App,
        mut lines: Vec<Text>,
        header: usize,
        width: usize,
        height: usize,
    ) -> Vec<Text> {
        let mut held = self.visualizer.borrow_mut();
        let Some(showing) = held.as_mut() else {
            return lines;
        };
        while lines.len() < height {
            lines.push(Text::default());
        }
        let area_height = lines.len().saturating_sub(header);
        let frame = showing.frame(app, width.saturating_sub(CLIP_AREA_LEFT), area_height);
        for (row, piece) in frame.iter().enumerate() {
            if let Some(line) = lines.get_mut(header + row) {
                *line = crate::screens::arrange::scene_view::laid_over(line, CLIP_AREA_LEFT, piece);
            }
        }
        if let Some(name) = showing.name_to_show() {
            if lines.len() > header + NAME_ROWS_UP {
                let row = lines.len() - 1 - NAME_ROWS_UP;
                let start = CLIP_AREA_LEFT
                    + width.saturating_sub(CLIP_AREA_LEFT + name.cell_len()) / HALVES;
                lines[row] =
                    crate::screens::arrange::scene_view::laid_over(&lines[row], start, &name);
            }
        }
        lines
    }
}
