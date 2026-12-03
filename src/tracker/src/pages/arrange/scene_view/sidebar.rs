// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws Scene View's sidebar, and describes the notes under its cursor.

use llamatron_math::Rational;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_names::characters::SPACE;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{fill, style_names};
use llamatron_strings::{marks, named};

use super::roll::color_style;
use super::{row_of, sixteenth, SceneView, COLUMNS_PER_WHOLE, SIDEBAR_COLUMNS};
use crate::document::settings::shown_octave;
use crate::music::scene_notes::SceneNotes;
use crate::page_core::app::App;
use crate::pages::arrange::details::{clip_lines, or_stock, track_lines, ADD_CHAIN};
use crate::screen::style::Style;
use crate::screen::text::Text;
use crate::screen::themes::text_style;
use crate::widgets::panels::inset_window::cut_line;

pub(super) fn track_label(name: &str, place: usize) -> String {
    named(
        marks::MSG_SCENE_VIEW_TRACK,
        &[
            (fill::NAME, name.into()),
            (fill::NUMBER, (place + 1).into()),
        ],
    )
}

pub(super) fn cut_text(text: &str, width: usize) -> String {
    text.chars().take(width).collect()
}

fn length_text(length: Rational) -> String {
    if length.denominator() == 1 {
        length.numerator().to_string()
    } else {
        format!("{}/{}", length.numerator(), length.denominator())
    }
}

impl SceneView {
    pub(super) fn sidebar_lines(&self, app: &App) -> Vec<Text> {
        let song = app.document.song();
        let setlist = app.document.setlist();
        let scene = &song.scenes()[self.index];
        let mut lines = Vec::new();
        for (place, (name, track)) in song.tracks().iter().enumerate() {
            let Some(clip) = scene.clip_slot(name) else {
                continue;
            };
            let heading = color_style(self.track_color(app, place), None)
                .and(&Style::parse(style_names::BOLD));
            lines.push(Text::with_style(&track_label(name, place), heading));
            let mut details = clip_lines(setlist, song, clip);
            details.extend(track_lines(track));
            // Scene View cannot add a chain.
            details.retain(|detail| {
                detail
                    .target
                    .as_ref()
                    .is_none_or(|target| target.kind != ADD_CHAIN)
            });
            if details.is_empty() {
                details = or_stock(Vec::new());
            }
            for detail in details {
                let style = detail
                    .color()
                    .map_or_else(|| detail.kind.style().to_string(), text_style);
                lines.push(Text::styled(&format!("{SPACE}{}", detail.text), &style));
            }
            lines.push(Text::default());
        }
        lines
    }

    pub(super) fn sidebar(&self, app: &App, height: usize) -> Vec<Text> {
        let lines = self.sidebar_lines(app);
        let top = self.sidebar_top.min(lines.len().saturating_sub(height));
        let mut shown: Vec<Text> = lines.into_iter().skip(top).take(height).collect();
        while shown.len() < height {
            shown.push(Text::default());
        }
        let pad = true;
        shown
            .iter()
            .map(|line| cut_line(line, SIDEBAR_COLUMNS, pad))
            .collect()
    }

    pub(super) fn text_under_cursor(&self, app: &App, notes: &SceneNotes) -> String {
        let rows = self.rows(app);
        let key = rows.get(self.row).copied();
        let time = Rational::new(self.column as i128, COLUMNS_PER_WHOLE);
        let mut found = Vec::new();
        for note in &notes.notes {
            if Some(row_of(note)) == key && note.start <= time && time < note.end {
                let mut text = named(
                    marks::MSG_SCENE_VIEW_NOTE,
                    &[
                        (fill::TRACK, notes.names[note.track].as_str().into()),
                        (fill::NUMBER, (note.track + 1).into()),
                        (fill::NOTE, self.note_name(app, note.pitch).as_str().into()),
                        (
                            fill::LENGTH,
                            length_text(note.end - note.start).as_str().into(),
                        ),
                    ],
                );
                if note.marked {
                    text.push_str(marks::MSG_SCENE_VIEW_NOTE_READS);
                }
                found.push(text);
            }
        }
        if !found.is_empty() {
            return found.join(marks::MSG_SCENE_VIEW_NOTE_SEPARATOR);
        }
        let bar_columns = sixteenth(notes.bar).max(1);
        let (bar, within) = (
            self.column.div_euclid(bar_columns),
            self.column.rem_euclid(bar_columns),
        );
        let beat = within / sixteenth(notes.beat).max(1);
        let place = named(
            marks::MSG_SCENE_VIEW_PLACE,
            &[
                (fill::BAR, (bar + 1).into()),
                (fill::BEAT, (beat + 1).into()),
            ],
        );
        named(
            marks::MSG_SCENE_VIEW_NOTHING_HERE,
            &[(fill::PLACE, place.as_str().into())],
        )
    }

    pub(super) fn note_name(&self, app: &App, pitch: i64) -> String {
        let octave = shown_octave(
            app.document.setlist(),
            pitch.div_euclid(HALF_STEPS_PER_OCTAVE),
        );
        format!(
            "{}{octave}",
            SHARP_NAMES[pitch.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize]
        )
    }
}
