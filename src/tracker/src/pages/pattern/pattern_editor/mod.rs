// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor: one pattern's steps in two views, the rows view, a row a setting of each step, and the piano
//! roll, a row per note of the scale across the octaves with notes as bars, each under a header of the pattern's
//! settings and over a line describing the cursor's step.
//!
//! This file holds the page itself; its cursors, its drawing, its keys, what the roll knows of the pattern, and each
//! view's edits are files beside it. The step grid and roll grid widgets draw the editor's two grids; the editor
//! says what their parts hold.

mod cursor;
mod drawing;
mod offers;
mod roll;
mod roll_edits;
mod row_edits;

use llamatron_engine::units::{seconds_at, DEFAULT_TEMPO};
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_previews;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::file_format::{Row, Section};
#[cfg(test)]
use llamatron_names::spec;
use llamatron_names::{fill, words};
use llamatron_strings::{labels, messages, named};

use self::cursor::{RollCursor, RowsCursor};
use crate::keybindings::{KeyClass, PatternEditor as Keys};
use crate::music::patterns::{
    self, pattern_scale, scale_half_steps, scale_root, scales_of_pattern, value,
};
use crate::pages::pattern::rows_view::Rows;
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::{clock_exact, Drawn, Duration, Identity, Keyed, Named, Page};
use crate::ui::themes::{self, Color};
use crate::widgets::geometry::Size;

/// The notes of a scale where none is known.
const DIATONIC_NOTES: usize = 7;

/// The lines the roll's header, rules, numbers and description take around its rows, and the fewest rows it shows.
const LINES_AROUND_ROWS: usize = 7;
const LINES_AFTER_GRID: usize = 2;
/// The legend's usual height, which the Degree gauge is fitted to, so that it keeps one height as the cursor moves.
const LEGEND_LINES: usize = 4;
const REFERENCE_OCTAVE: i64 = 5;

/// The editor's two views of a pattern, each with its own keys, cursor and drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Rows,
    Roll,
}

pub struct PatternEditor {
    pub name: String,
    step: usize,
    first_step: usize,
    /// Where the rows view's cursor is.
    rows: RowsCursor,
    /// Where the piano roll's cursor is.
    roll: RollCursor,
    /// The crumbs of the page a clip opened the editor from, Arrange or the clip page, which come first in the editor's so
    /// that they say where ESC goes back to; None when the Patterns page opened it.
    opener_crumbs: Option<Vec<String>>,
    /// The track of the clip that opened the editor, whose instrument names the keyswitches, or None.
    opened_track: Option<String>,
}

impl PatternEditor {
    pub fn new(name: &str) -> PatternEditor {
        PatternEditor {
            name: name.to_string(),
            step: 0,
            first_step: 0,
            rows: RowsCursor {
                gauge_rows: DIATONIC_NOTES,
                ..RowsCursor::default()
            },
            roll: RollCursor::default(),
            opener_crumbs: None,
            opened_track: None,
        }
    }

    /// The editor opened from a clip's page, whose crumbs come before the pattern's.
    pub fn opened_from(name: &str, opener_crumbs: Vec<String>, track: &str) -> PatternEditor {
        PatternEditor {
            opener_crumbs: Some(opener_crumbs),
            opened_track: Some(track.to_string()),
            ..PatternEditor::new(name)
        }
    }

    /// The editor opened on an instrument's preview pattern from the instrument's page, whose crumbs come before it.
    pub fn opened_for_preview(key: &str, opener_crumbs: Vec<String>) -> PatternEditor {
        PatternEditor {
            opener_crumbs: Some(opener_crumbs),
            ..PatternEditor::new(key)
        }
    }

    fn on_roll(&self, app: &App) -> bool {
        self.view(app) == View::Roll
    }

    /// The view showing: the piano roll where it was last chosen and the pattern plays notes, the rows view otherwise.
    fn view(&self, app: &App) -> View {
        let drum = app
            .document
            .get_setlist()
            .get_pattern(&self.name)
            .is_some_and(Pattern::is_drum);
        if !drum && app.session.on_roll {
            View::Roll
        } else {
            View::Rows
        }
    }

    fn step_count(&self, app: &App) -> usize {
        app.document
            .get_setlist()
            .get_pattern(&self.name)
            .map_or(1, |pattern| pattern.get_steps() as usize)
    }

    pub(super) fn rows<'a>(&self, app: &'a App) -> Rows<'a> {
        let setlist = app.document.get_setlist();
        let song = app.document.song();
        #[expect(
            clippy::expect_used,
            reason = "the tracker closes the editor when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist
            .get_pattern(&self.name)
            .expect("the editor's pattern is in the set");
        let default_octave = if pattern.is_drum() {
            setlist.get_default_drum_octave()
        } else {
            setlist.get_default_octave()
        };
        let (keyswitch_slots, keyswitch_hint) =
            crate::music::keyswitches::slot_rows(app, &self.name, self.opened_track.as_deref());
        let (instrument, _) = crate::music::keyswitches::keyswitch_instrument(
            app,
            &self.name,
            self.opened_track.as_deref(),
        );
        let keyswitches = crate::music::keyswitches::keyswitches_of(app, instrument.as_deref());
        let slot_names = (0..keyswitches.len())
            .map(|slot| crate::music::keyswitches::slot_name(&keyswitches, slot))
            .collect();
        Rows {
            setlist,
            song,
            pattern,
            name: self.name.clone(),
            scale: pattern_scale(setlist, song, &self.name),
            open: &app.session.open_sections,
            gauge_rows: self.rows.gauge_rows,
            default_octave,
            keyswitch_slots,
            slot_names,
            keyswitch_hint,
        }
    }

    /// Change the editor's pattern through one of its methods, as one change, saying why where it refused.
    fn change_pattern(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut Pattern) -> Result<(), String>,
    ) {
        let name = self.name.clone();
        let mut refusal = None;
        app.document.change_set(|setlist| {
            if let Some(pattern) = setlist.get_pattern_mut(&name) {
                if let Err(problem) = change(pattern) {
                    refusal = Some(problem);
                }
            }
        });
        if let Some(refusal) = refusal {
            app.refuse(&refusal);
        }
    }

    /// Where the editor is, for a whole-pattern dialog: the pattern, the cursor's step, and what its notes are measured
    /// against, the scale the pattern is known to play under, none for a drum pattern.
    fn whole_pattern_place(&self, app: &App) -> super::whole_pattern::Place {
        let step = self.cursor_step(app);
        let setlist = app.document.get_setlist();
        #[expect(
            clippy::expect_used,
            reason = "the tracker closes the editor when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist
            .get_pattern(&self.name)
            .expect("the editor's pattern is in the set");
        let drum = pattern.is_drum();
        let default_octave = if drum {
            setlist.get_default_drum_octave()
        } else {
            setlist.get_default_octave()
        };
        let scale_size = (!drum)
            .then(|| {
                scales_of_pattern(setlist, app.document.song(), &self.name)
                    .first()
                    .cloned()
            })
            .flatten()
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64);
        super::whole_pattern::Place {
            name: self.name.clone(),
            step,
            steps: pattern.get_steps() as usize,
            drum,
            default_octave,
            scale_size,
            step_size: setlist.pattern_step_size(pattern),
        }
    }
}

impl Named for PatternEditor {
    fn name(&self) -> &'static str {
        "PatternEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for PatternEditor {
    fn lay_out(&mut self, app: &App, screen: Size) {
        let room = crate::ui::page::body_room(&*self, app, screen.width, screen.height);
        self.settle(app, screen.width, room);
    }

    /// The editor's own keys, the view's, and in the rows view the keys of the row the cursor is on.
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let view = self.view(app);
        let mut keys = view.keys().keys(self, app);
        if view == View::Rows {
            keys.extend(self.cursor_row_keys(app));
        }
        keys
    }

    /// Do what the key does: one of the editor's or the view's own, or, in the rows view, the row's under the cursor.
    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let view = self.view(app);
        if let Some(act) = view.keys().act_of(item) {
            act(self, app, item, key);
        } else if view == View::Rows {
            self.press_cursor_row(app, item, key);
        }
    }
}

impl Identity for PatternEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::PATTERNS;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        if instrument_previews::is_preview(&self.name) {
            return app.document.get_setlist().get_pattern(&self.name).is_some();
        }
        crate::ui::page::named_exists(app, Section::PATTERNS, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        let Some(opener) = &self.opener_crumbs else {
            return vec![
                labels::Crumb::PATTERNS.to_string(),
                named(
                    labels::MSG_ITEM_CRUMB,
                    &[(fill::NAME, self.name.as_str().into())],
                ),
            ];
        };
        let mut crumbs = opener.clone();
        if instrument_previews::is_preview(&self.name) {
            crumbs.push(labels::MSG_PREVIEW_PATTERN_CRUMB.to_string());
            return crumbs;
        }
        crumbs.push(named(
            labels::MSG_PATTERN_CRUMB,
            &[(fill::NAME, self.name.as_str().into())],
        ));
        crumbs
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::PATTERNS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (
                    fill::NAME,
                    patterns::shown_pattern_name(&self.name).as_str().into(),
                ),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::PATTERNS)
    }

    fn duration(&self, app: &App) -> Duration {
        let setlist = app.document.get_setlist();
        let song = app.document.song();
        let Some(pattern) = setlist.get_pattern(&self.name) else {
            return Duration::Nothing;
        };
        let tempo = llamatron_model::schema::checking::number(&song.get_tempo())
            .unwrap_or(Rational::whole(DEFAULT_TEMPO));
        let seconds = seconds_at(setlist.pattern_length(pattern), tempo);
        Duration::Clock(clock_exact(seconds))
    }
}

impl Page for PatternEditor {
    /// A whole-pattern dialog's answer puts the cursor on a step, or the rows view at its top.
    fn go_to_row(&mut self, _app: &App, row: &str) {
        if row == words::TOP {
            self.rows.row = 0;
            self.rows.first_row = 0;
        } else if let Ok(step) = row.parse() {
            self.step = step;
        }
    }

    /// Say the chord under the cursor, in the scale the pattern is known to play under, while the cursor rests on a step
    /// that holds one; nothing for a drum pattern, a single note, or a step that grabs its note.
    fn resting_status(&self, app: &App) -> String {
        let step = self.cursor_step(app);
        let setlist = app.document.get_setlist();
        let Some(pattern) = setlist.get_pattern(&self.name) else {
            return String::new();
        };
        let Some(Data::Whole(degree)) = value(pattern, Row::DEGREE, step) else {
            return String::new();
        };
        let text = |row: &str| match value(pattern, row, step) {
            Some(Data::Text(text)) => Some(text.clone()),
            Some(Data::Whole(whole)) => Some(whole.to_string()),
            _ => None,
        };
        let Some(symbol) = text(Row::CHORD) else {
            return String::new();
        };
        if pattern.is_drum() {
            return String::new();
        }
        let song = app.document.song();
        let scale = scales_of_pattern(setlist, song, &self.name)
            .first()
            .and_then(|name| {
                let held = setlist.get_named_scale(name)?;
                crate::music::chord_text::ChordScale::new(
                    &scale_root(setlist, name),
                    held.get_kind().as_str()?,
                )
            });
        let tensions = value(pattern, Row::TENSION, step)
            .and_then(Data::as_list)
            .map(|tensions| {
                tensions
                    .iter()
                    .filter_map(|tension| tension.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let chord = crate::music::chord_text::ChordInWords {
            scale,
            degree: *degree as i64,
            accidental: text(Row::ACCIDENTAL),
            kind: text(Row::CHORD_SCALE),
            symbol: Some(symbol),
            tensions,
            own_degree: None,
            single_note: true,
            doubling: None,
        };
        chord.resting(&named(
            messages::MSG_RESTING_STEP,
            &[(fill::STEP, (step + 1).into())],
        ))
    }

    /// The rows view or the piano roll, with the map of the grid drawn, the cursor's cell among it.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        match self.view(app) {
            View::Rows => self.rows_body(app, width, height),
            View::Roll => self.roll_body(app, width, height),
        }
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}

#[cfg(test)]
mod tests;
