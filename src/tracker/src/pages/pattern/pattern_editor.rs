// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor: one pattern's steps on the piano roll, a row per note of the scale across the octaves with notes
//! as bars, under a header of the pattern's settings and over a line describing the cursor's step. The rows view is not
//! ported yet, and the page says so while it shows.
//!
//! The step grid and roll grid widgets draw the editor's two grids; the editor says what their parts hold.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use llamatron_engine::units::{seconds_at, DEFAULT_TEMPO};
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_previews;
use llamatron_model::objects::naming::same_name;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::file_format::{PatternSetting, Row, Section};
use llamatron_model::schema::tables::limits::MAX_GATE;
use llamatron_model::schema::tables::limits::MAX_STATEMENT_NUMBER;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_DEGREE, MIN_OCTAVE};
use llamatron_model::values::note::Note;
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_names::characters;
use llamatron_names::file_format::LIVE_OCTAVE_OFFSET;
#[cfg(test)]
use llamatron_names::spec;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::units::{HALVES, PAIR};
use llamatron_names::words;
use llamatron_names::{file_format, fill};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{errors, labels, marks, messages, named, names};

use crate::dialogs::chord::QUALITY_LIST;
use crate::dialogs::keyswitch::KeyswitchDialog;
use crate::dialogs::ChoiceDialog;
use crate::dialogs::{typed_integer, typed_length, Answer, PromptDialog, Then};
use crate::keybindings::{
    KeyClass, PatternEditor as Keys, PatternRows as RowsKeys, PianoRoll as RollKeys,
};
use crate::music::patterns::{
    self, covering_notes, note_span, partial_cell, pattern_octave_range, pattern_scale,
    scale_half_steps, scale_root, scales_of_pattern, value,
};
use crate::pages::listening::listen_to_pattern;
use crate::pages::listening::pattern_listen_key;
use crate::pages::listening::sounding_step;
use crate::pages::listening::stop_listening_to_pattern;
use crate::pages::listening::ListenKey;
use crate::pages::pattern::pattern_grid::{
    self as grid, CellKind, Edge, LabelKind, RollCell, RollRow, Rule, RuleKind, CELL_WIDTH,
};
use crate::pages::pattern::rows_view::{GridView, RowEdit, RowKey};
use crate::pages::pattern::rows_view::{RowName, Rows};
use crate::pages::set::scale_page::SPELLING_OCTAVE;
use crate::settings::{named_in, octave_labels, shown_octave};
use crate::ui::app::App;
use crate::ui::drawing::{fit, Style, SPACE};
use crate::ui::keys::{in_order, KeyItem};
use crate::ui::page::{clock_exact, Drawn, Duration, Keyed, Page};
use crate::ui::stepping::{stepped_place, Direction, Step};
use crate::ui::text::cell_width;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::grids::roll_grid::{RollGrid, RollPart};
use crate::widgets::map::Map;
use crate::widgets::panels::tree_view::heading_from;
use crate::widgets::viewport::{self, Follow};
use crate::widgets::Widget;

/// The notes of a scale where none is known.
const DIATONIC_NOTES: usize = 7;

/// The lines the roll's header, rules, numbers and description take around its rows, and the fewest rows it shows.
const LINES_AROUND_ROWS: usize = 7;
const LINES_AFTER_GRID: usize = 2;
/// The legend's usual height, which the Degree gauge is fitted to, so that it keeps one height as the cursor moves.
const LEGEND_LINES: usize = 4;
const REFERENCE_OCTAVE: i64 = 5;

/// The part of the roll on screen: its first and last steps (the last excluded), the steps that start a beat, and the
/// pitch the cursor is on.
struct Window {
    first: usize,
    last: usize,
    beats: Vec<usize>,
    cursor_pitch: i64,
}

pub struct PatternEditor {
    pub name: String,
    step: Cell<usize>,
    first_step: Cell<usize>,
    pitch: Cell<Option<i64>>,
    top_pitch: Cell<Option<i64>>,
    /// Whether the roll showed when the page last answered, which names the page for the screen tour.
    on_roll_now: Cell<bool>,
    /// The rows view's cursor, by its place among the rows it can reach, and the first scrolled row shown.
    row: Cell<usize>,
    first_row: Cell<usize>,
    gauge_rows: Cell<usize>,
    /// The digits typed into the cursor's cell, so that a second digit makes a number with the first.
    typed: std::cell::RefCell<String>,
    /// The crumbs of the page a clip opened the editor from, Arrange or the clip page, which come first in the editor's so
    /// that they say where ESC goes back to; None when the Patterns page opened it.
    opener_crumbs: Option<Vec<String>>,
    /// The track of the clip that opened the editor, whose instrument names the keyswitches, or None.
    opened_track: Option<String>,
}

/// What the roll needs to know of the pattern and its scale, gathered once a key or a drawing.
struct Roll<'a> {
    setlist: &'a Setlist,
    pattern: &'a Pattern,
    scale: Option<String>,
    size: i64,
    per_octave: i64,
    scale_steps: Vec<i64>,
    step_size: Rational,
    covering: BTreeMap<usize, usize>,
    default_octave: i64,
    octaves: Option<(i64, i64)>,
}

impl<'a> Roll<'a> {
    fn of(app: &'a App, name: &str) -> Roll<'a> {
        let setlist = app.document.get_setlist();
        let song = app.document.song();
        #[expect(
            clippy::expect_used,
            reason = "the tracker closes the editor when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist
            .get_pattern(name)
            .expect("the editor's pattern is in the set");
        let scale = pattern_scale(setlist, song, name);
        let size = match &scale {
            Some(scale) => scale_half_steps(setlist, scale).len() as i64,
            None => patterns::degree_limit(setlist, song, name).max(DIATONIC_NOTES) as i64,
        };
        let per_octave = if scale.is_some() {
            HALF_STEPS_PER_OCTAVE
        } else {
            size
        };
        let scale_steps = match &scale {
            Some(scale) => scale_half_steps(setlist, scale),
            None => (0..size).collect(),
        };
        let step_size = setlist.pattern_step_size(pattern);
        let default_octave = if pattern.is_drum() {
            setlist.get_default_drum_octave()
        } else {
            setlist.get_default_octave()
        };
        Roll {
            setlist,
            pattern,
            scale,
            size,
            per_octave,
            scale_steps,
            step_size,
            covering: covering_notes(pattern, step_size),
            default_octave,
            octaves: pattern_octave_range(setlist, name),
        }
    }

    /// The rows of the notes a note's chord adds above its own, for the thin lines the roll draws them as; a step that grabs
    /// has none, since its chord is built on whatever note the grab takes.
    fn ghost_pitches(&self, start: usize) -> BTreeSet<i64> {
        let mut ghosts = BTreeSet::new();
        if self.grabs(start) {
            return ghosts;
        }
        let scale = self.scale.as_ref().and_then(|name| {
            let held = self.setlist.get_named_scale(name)?;
            crate::music::chord_text::ChordScale::new(
                &scale_root(self.setlist, name),
                held.get_kind().as_str()?,
            )
        });
        for (degree, octave, accidental) in crate::music::chord_tones::chord_tones(
            self.pattern,
            start,
            self.step_octave(start),
            scale.as_ref(),
        ) {
            let (octaves_up, place) = (
                (degree - MIN_DEGREE).div_euclid(self.size),
                (degree - MIN_DEGREE).rem_euclid(self.size),
            );
            let mut pitch =
                (octave + octaves_up) * self.per_octave + self.scale_steps[place as usize];
            if self.scale.is_some() {
                pitch += match accidental.as_deref() {
                    Some("#") => 1,
                    Some(file_format::Accidental::FLAT) => -1,
                    _ => 0,
                };
            }
            if (0..=self.highest_pitch()).contains(&pitch) {
                ghosts.insert(pitch);
            }
        }
        ghosts
    }

    /// Whether a note doesn't sound where it is written: its chord has an inversion, which plays the root an octave up, or
    /// its Omit row leaves the root out.
    fn root_is_lifted(&self, start: usize) -> bool {
        if value(self.pattern, Row::CHORD, start).is_none() {
            return false;
        }
        if value(self.pattern, Row::INVERSION, start)
            .and_then(Data::as_whole)
            .is_some_and(|inversion| inversion != 0)
        {
            return true;
        }
        let omit = value(self.pattern, Row::OMIT, start).and_then(Data::as_str);
        file_format::OMITTED_ROLES.iter().any(|(name, roles)| {
            Some(*name) == omit && roles.contains(&file_format::ScaleSetting::ROOT)
        })
    }

    fn highest_pitch(&self) -> i64 {
        (MAX_OCTAVE + 1) * self.per_octave - 1
    }

    fn clamped(&self, pitch: i64) -> i64 {
        pitch.clamp(0, self.highest_pitch())
    }

    fn accidental_symbol(&self, step: usize) -> Option<&'a str> {
        value(self.pattern, Row::ACCIDENTAL, step)
            .and_then(Data::as_str)
            .filter(|symbol| *symbol == "#" || *symbol == file_format::Accidental::FLAT)
    }

    fn step_octave(&self, step: usize) -> i64 {
        value(self.pattern, Row::OCTAVE, step)
            .and_then(Data::as_whole)
            .map_or(self.default_octave, |whole| whole as i64)
    }

    fn grabs(&self, step: usize) -> bool {
        value(self.pattern, Row::GRAB, step).is_some_and(Data::is_true)
    }

    fn pitch_of(&self, step: usize) -> Option<i64> {
        let degree = match value(self.pattern, Row::DEGREE, step).and_then(Data::as_whole) {
            Some(degree) => degree as i64,
            None if self.grabs(step) => MIN_DEGREE,
            None => return None,
        };
        let (octaves_up, place) = (
            (degree - MIN_DEGREE).div_euclid(self.size),
            (degree - MIN_DEGREE).rem_euclid(self.size),
        );
        let mut pitch = (self.step_octave(step) + octaves_up) * self.per_octave
            + self.scale_steps[place as usize];
        if self.scale.is_some() {
            pitch += match self.accidental_symbol(step) {
                Some("#") => 1,
                Some(file_format::Accidental::FLAT) => -1,
                _ => 0,
            };
        }
        Some(self.clamped(pitch))
    }

    fn is_degree(&self, pitch: i64) -> bool {
        self.scale_steps
            .contains(&pitch.rem_euclid(self.per_octave))
    }

    /// The degree, octave and accidental a row writes.
    fn note_at(&self, pitch: i64) -> (i64, i64, Option<&'static str>) {
        let (octave, within) = (
            pitch.div_euclid(self.per_octave),
            pitch.rem_euclid(self.per_octave),
        );
        if let Some(place) = self.scale_steps.iter().position(|step| *step == within) {
            return (place as i64 + MIN_DEGREE, octave, None);
        }
        let below = self
            .scale_steps
            .iter()
            .rposition(|step| *step < within)
            .unwrap_or(0);
        let above = self
            .scale_steps
            .get(below + 1)
            .copied()
            .unwrap_or(self.per_octave);
        let flats = self
            .scale
            .as_ref()
            .is_some_and(|scale| scale_root(self.setlist, scale).ends_with(characters::FLAT_MARK));
        if within - self.scale_steps[below] == 1 && !(flats && above - within == 1) {
            return (below as i64 + MIN_DEGREE, octave, Some("#"));
        }
        let length = self.scale_steps.len();
        (
            (below + 1) as i64 % length as i64 + MIN_DEGREE,
            octave + ((below + 1) / length) as i64,
            Some(file_format::Accidental::FLAT),
        )
    }

    /// Every row the roll has, highest first: a row per degree of every octave, and a row between two degrees where a note is
    /// sharp or flat.
    fn rows(&self) -> Vec<i64> {
        let mut pitches: BTreeSet<i64> = BTreeSet::new();
        for octave in 0..=MAX_OCTAVE {
            for step in &self.scale_steps {
                pitches.insert(octave * self.per_octave + step);
            }
        }
        for start in patterns::note_steps(self.pattern) {
            if let Some(pitch) = self.pitch_of(start) {
                pitches.insert(pitch);
            }
            pitches.extend(self.ghost_pitches(start));
        }
        pitches.into_iter().rev().collect()
    }

    fn snapped(&self, pitch: i64, rows: &[i64]) -> i64 {
        rows.iter()
            .find(|row| **row <= pitch)
            .copied()
            .or_else(|| rows.last().copied())
            .unwrap_or(pitch)
    }

    fn row_label(&self, pitch: i64) -> String {
        let (degree, octave, accidental) = self.note_at(pitch);
        let shown = |octave: i64| shown_octave(self.setlist, octave).to_string();
        let label = |note: String, degree: String| {
            named(
                labels::MSG_ROLL_ROW_LABEL,
                &[
                    (fill::NOTE, note.as_str().into()),
                    (fill::DEGREE, degree.as_str().into()),
                ],
            )
        };
        let Some(scale) = &self.scale else {
            return label(
                named(
                    marks::MSG_ROLL_OCTAVE_ONLY,
                    &[(fill::OCTAVE, shown(octave).as_str().into())],
                ),
                degree.to_string(),
            );
        };
        let root = scale_root(self.setlist, scale);
        let Ok(at) = Note::new(&root, octave, None, None, false) else {
            return String::new();
        };
        if accidental.is_some() {
            let (name, sounding) = at.spelled_half_step(pitch.rem_euclid(self.per_octave));
            return label(format!("{name}{}", shown(sounding)), String::new())
                .trim_end()
                .to_string();
        }
        let place = (degree - MIN_DEGREE) as usize;
        let Ok(spelling) = Note::new(&root, SPELLING_OCTAVE, None, None, false) else {
            return String::new();
        };
        let sounding = octave
            + (spelling.get_midi_number() + self.scale_steps[place])
                .div_euclid(HALF_STEPS_PER_OCTAVE)
            - SPELLING_OCTAVE;
        let name = spelling
            .half_step(self.scale_steps[place])
            .map(|note| note.get_name())
            .unwrap_or("");
        label(format!("{name}{}", shown(sounding)), degree.to_string())
    }

    fn widest_row_label(&self) -> usize {
        let octave = [MIN_OCTAVE, MAX_OCTAVE]
            .iter()
            .map(|number| shown_octave(self.setlist, *number).to_string())
            .max_by_key(|text| text.len())
            .unwrap_or_default();
        let mut notes = vec![named(
            marks::MSG_ROLL_OCTAVE_ONLY,
            &[(fill::OCTAVE, octave.as_str().into())],
        )];
        notes.extend(ROOT_NAMES.iter().map(|name| format!("{name}{octave}")));
        notes
            .iter()
            .map(|note| {
                let label = named(
                    labels::MSG_ROLL_ROW_LABEL,
                    &[
                        (fill::NOTE, note.as_str().into()),
                        (fill::DEGREE, self.size.to_string().as_str().into()),
                    ],
                );
                cell_width(&label)
            })
            .max()
            .unwrap_or(0)
    }

    fn starts_an_octave(&self, pitch: i64) -> bool {
        pitch.rem_euclid(self.per_octave) == 0
    }

    fn in_range(&self, pitch: i64) -> bool {
        match self.octaves {
            None => true,
            Some((lowest, highest)) => {
                (lowest..=highest).contains(&pitch.div_euclid(self.per_octave))
            }
        }
    }
}

impl PatternEditor {
    pub fn new(name: &str) -> PatternEditor {
        PatternEditor {
            name: name.to_string(),
            step: Cell::new(0),
            first_step: Cell::new(0),
            pitch: Cell::new(None),
            top_pitch: Cell::new(None),
            on_roll_now: Cell::new(true),
            row: Cell::new(0),
            first_row: Cell::new(0),
            gauge_rows: Cell::new(DIATONIC_NOTES),
            opener_crumbs: None,
            opened_track: None,
            typed: std::cell::RefCell::new(String::new()),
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
        let drum = app
            .document
            .get_setlist()
            .get_pattern(&self.name)
            .is_some_and(Pattern::is_drum);
        !drum && app.session.on_roll
    }

    fn step_count(&self, app: &App) -> usize {
        app.document
            .get_setlist()
            .get_pattern(&self.name)
            .map_or(1, |pattern| pattern.get_steps() as usize)
    }

    fn keep_step(&self, app: &App) -> usize {
        let step = self.step.get().min(self.step_count(app).saturating_sub(1));
        self.step.set(step);
        step
    }

    /// Put the cursor on the pattern's first note, or on the root in the default octave, the first time, and keep it on a row.
    fn place_cursor(&self, roll: &Roll<'_>, rows: &[i64]) -> i64 {
        let pitch = match self.pitch.get() {
            Some(pitch) => pitch,
            None => patterns::note_steps(roll.pattern)
                .first()
                .and_then(|step| roll.pitch_of(*step))
                .unwrap_or(roll.default_octave * roll.per_octave),
        };
        let pitch = roll.snapped(roll.clamped(pitch), rows);
        self.pitch.set(Some(pitch));
        pitch
    }

    fn label_width(&self, app: &App, roll: &Roll<'_>) -> usize {
        let rows_width = self.rows(app).widest_label();
        if roll.pattern.is_drum() {
            return rows_width;
        }
        rows_width.max(roll.widest_row_label() + LABEL_GAP)
    }

    fn rows<'a>(&self, app: &'a App) -> Rows<'a> {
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
            gauge_rows: self.gauge_rows.get(),
            default_octave,
            keyswitch_slots,
            slot_names,
            keyswitch_hint,
        }
    }

    fn row_cursor(&self, rows: &Rows<'_>) -> (usize, RowName) {
        let reachable = rows.reachable();
        let place = self.row.get().min(reachable.len() - 1);
        self.row.set(place);
        (place, reachable[place].clone())
    }

    fn steps_shown(&self, width: usize, label_width: usize) -> usize {
        (width.saturating_sub(label_width + LABEL_GAP) / (CELL_WIDTH + 1)).max(1)
    }

    fn window_of_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let window = viewport::Window {
            count,
            room: shown,
            start: self.first_step.get(),
            important: self.step.get(),
        };
        let steps = window.shown(Follow::LeastScroll);
        self.first_step.set(steps.start);
        (steps.start, steps.end)
    }

    fn steps_shown_text(&self, count: usize, first: usize, last: usize) -> String {
        if last - first >= count {
            return String::new();
        }
        let before = if first > 0 {
            marks::MSG_MORE_BEFORE
        } else {
            ""
        };
        let after = if last < count {
            marks::MSG_MORE_AFTER
        } else {
            ""
        };
        named(
            marks::MSG_STEPS_SHOWN,
            &[
                (fill::BEFORE, before.into()),
                (fill::FIRST, (first + 1).into()),
                (fill::LAST, last.into()),
                (fill::AFTER, after.into()),
            ],
        )
    }

    fn beats(&self, app: &App, roll: &Roll<'_>) -> Vec<usize> {
        let signature = roll
            .pattern
            .get_time_signature()
            .unwrap_or_else(|| app.document.song().get_time_signature());
        (0..roll.pattern.get_steps() as usize)
            .filter(|step| signature.starts_a_beat(roll.step_size * Rational::whole(*step as i128)))
            .collect()
    }

    /// What the header says about the scale, followed by the number of notes the pattern was written for where a scale it
    /// plays under has another number.
    fn scale_said(&self, app: &App, roll: &Roll<'_>) -> String {
        let said = self.scale_named(app, roll);
        let Some(length) = roll
            .pattern
            .get_written(PatternSetting::SCALE_LENGTH)
            .and_then(Data::as_whole)
        else {
            return said;
        };
        let scales = scales_of_pattern(roll.setlist, app.document.song(), &self.name);
        let unsuited = scales
            .iter()
            .any(|scale| scale_half_steps(roll.setlist, scale).len() as i128 != length);
        if !unsuited {
            return said;
        }
        named(
            labels::MSG_WRITTEN_FOR,
            &[
                (fill::SCALE, said.as_str().into()),
                (fill::LENGTH, (length as i64).into()),
            ],
        )
    }

    /// What the header says about the scale: the one the rows are drawn in, that there are several, or that drums need
    /// none.
    fn scale_named(&self, app: &App, roll: &Roll<'_>) -> String {
        if roll.pattern.is_drum() {
            return named(
                labels::MSG_SCALE_HEADER,
                &[(fill::SCALE, labels::MSG_NO_SCALE_NEEDED.into())],
            );
        }
        let scales = scales_of_pattern(roll.setlist, app.document.song(), &self.name);
        match scales.as_slice() {
            [] => named(
                labels::MSG_SCALE_HEADER,
                &[(fill::SCALE, messages::MSG_NO_SCALE.into())],
            ),
            [scale] => {
                let root = scale_root(roll.setlist, scale);
                let kind = match roll.setlist.get_named_scale(scale) {
                    Some(found) => found.get_kind().as_str().unwrap_or("").to_string(),
                    _ => String::new(),
                };
                let default = named(
                    names::MSG_DEFAULT_SCALE_NAME,
                    &[
                        (fill::ROOT, root.as_str().into()),
                        (fill::KIND, kind.as_str().into()),
                    ],
                );
                let legacy = named(
                    names::MSG_LEGACY_SCALE_NAME,
                    &[
                        (fill::ROOT, root.as_str().into()),
                        (fill::KIND, as_title(&as_words(&kind)).as_str().into()),
                    ],
                );
                if same_name(scale, &default) || same_name(scale, &legacy) {
                    return named(
                        labels::MSG_SCALE_HEADER,
                        &[(fill::SCALE, scale.as_str().into())],
                    );
                }
                let notes = named(
                    marks::MSG_SCALE_NOTES_TEXT,
                    &[
                        (fill::ROOT, root.as_str().into()),
                        (fill::KIND, as_words(&kind).as_str().into()),
                    ],
                );
                let shown = patterns::shown_scale_name(scale);
                named(
                    labels::MSG_SCALE_HEADER,
                    &[(
                        file_format::SongSetting::SCALE,
                        named(
                            marks::MSG_SCALE_SHOWN,
                            &[
                                (fill::NAME, shown.as_str().into()),
                                (fill::NOTES, notes.as_str().into()),
                            ],
                        )
                        .as_str()
                        .into(),
                    )],
                )
            }
            _ => labels::MSG_SEVERAL_SCALES.to_string(),
        }
    }

    fn header_lines(
        &self,
        app: &App,
        roll: &Roll<'_>,
        width: usize,
        window: (usize, usize),
        extra: Vec<String>,
    ) -> Vec<Text> {
        let (first, last) = window;
        let pattern = roll.pattern;
        let drum = if pattern.is_drum() {
            marks::MSG_DRUM_ON
        } else {
            marks::MSG_DRUM_OFF
        };
        let whose = |setting: &str| {
            if pattern
                .get_written(setting)
                .is_some_and(|value| !value.is_null())
            {
                ""
            } else {
                marks::MSG_FROM_SONG_SHOWN
            }
        };
        let step_size = named(
            marks::MSG_STEP_SIZE_SHOWN,
            &[
                (fill::SIZE, fraction(roll.step_size).as_str().into()),
                (fill::WHOSE, whose(PatternSetting::STEP_SIZE).into()),
            ],
        );
        let direction_name = pattern
            .get_direction()
            .unwrap_or_else(|| file_format::Direction::FORWARD.to_string());
        let direction = as_words(&direction_name);
        let first_cells = vec![
            named(
                marks::MSG_STEPS_HEADER,
                &[(fill::STEPS, pattern.get_steps().to_string().as_str().into())],
            ),
            step_size,
            named(marks::MSG_DRUM_HEADER, &[(fill::DRUM, drum.into())]),
            named(
                marks::MSG_DIRECTION_HEADER,
                &[(fill::DIRECTION, direction.as_str().into())],
            ),
        ];
        let signature = pattern
            .get_time_signature()
            .unwrap_or_else(|| app.document.song().get_time_signature());
        let mut second_cells = vec![named(
            marks::MSG_TIME_SIGNATURE_SHOWN,
            &[
                (fill::SIGNATURE, signature.to_text().as_str().into()),
                (fill::WHOSE, whose(PatternSetting::TIME_SIGNATURE).into()),
            ],
        )];
        second_cells.extend(extra);
        let lines = header_cells(&[first_cells, second_cells]);
        let shown = self.steps_shown_text(pattern.get_steps() as usize, first, last);
        let mut second = lines[1].clone();
        if !shown.is_empty() {
            second = format!(
                "{} {shown}",
                fit(&second, width.saturating_sub(cell_width(&shown) + 1))
            );
        }
        vec![Text::plain(&lines[0]), Text::plain(&second)]
    }

    /// The second header line's cells after Time on the roll: the scale and the entry size.
    fn roll_extra(&self, app: &App, roll: &Roll<'_>) -> Vec<String> {
        let pattern = roll.pattern;
        let entry = app
            .document
            .song()
            .get_written(file_format::SongSetting::ENTRY_SIZE);
        let pattern_entry = pattern
            .get_written(PatternSetting::ENTRY_SIZE)
            .filter(|value| !value.is_null());
        let entry_size = pattern_entry
            .or(entry)
            .and_then(|value| {
                llamatron_model::schema::checking::written_length(
                    value,
                    Rational::whole(i128::from(MAX_GATE)),
                )
                .ok()
            })
            .unwrap_or(roll.step_size);
        let entry_whose = if pattern_entry.is_some() {
            ""
        } else {
            marks::MSG_FROM_SONG_SHOWN
        };
        vec![
            self.scale_said(app, roll),
            named(
                marks::MSG_ENTRY_SIZE_SHOWN,
                &[
                    (fill::SIZE, fraction(entry_size).as_str().into()),
                    (fill::WHOSE, entry_whose.into()),
                ],
            ),
        ]
    }

    fn pitches_shown(&self, roll: &Roll<'_>, rows: &[i64], pitch: i64, height: usize) -> Vec<i64> {
        let room = height.saturating_sub(LINES_AROUND_ROWS).max(1);
        let cursor = rows.iter().position(|row| *row == pitch).unwrap_or(0);
        let lines_for = |pitches: &[i64]| {
            pitches.len()
                + pitches[..pitches.len().saturating_sub(1)]
                    .iter()
                    .filter(|each| roll.starts_an_octave(**each))
                    .count()
        };
        let top_pitch = self
            .top_pitch
            .get()
            .unwrap_or_else(|| rows[cursor.saturating_sub(room / HALVES)]);
        let mut top = rows
            .iter()
            .position(|row| *row <= top_pitch)
            .unwrap_or(cursor)
            .min(cursor);
        while lines_for(&rows[top..=cursor]) > room && top < cursor {
            top += 1;
        }
        self.top_pitch.set(Some(rows[top]));
        let mut shown: Vec<i64> = Vec::new();
        for row in &rows[top..] {
            let mut trial = shown.clone();
            trial.push(*row);
            if lines_for(&trial) > room && !shown.is_empty() {
                break;
            }
            shown.push(*row);
        }
        shown
    }

    /// A rule across the roll of a kind, boxing the cursor's step where the cursor's pitch stands beside it.
    fn rule(&self, kind: RuleKind, window: &Window, boxed: Option<usize>) -> RollPart {
        RollPart::Rule(Rule {
            kind,
            first: window.first,
            last: window.last,
            beats: window.beats.clone(),
            boxed,
            joints: true,
        })
    }

    /// A pitch's row of the roll: its label, bold on the cursor's pitch and dim out of the scale or the range, and each
    /// step's edge and cell.
    fn pitch_row(&self, roll: &Roll<'_>, pitch: i64, window: &Window) -> RollPart {
        let (first, last, beats) = (window.first, window.last, &window.beats);
        let on_row = pitch == window.cursor_pitch;
        let in_range = roll.in_range(pitch);
        let step = self.step.get();
        let label_kind = if on_row {
            LabelKind::Bold
        } else if in_range && roll.is_degree(pitch) {
            LabelKind::Plain
        } else {
            LabelKind::Dim
        };
        let cursor_step = on_row.then_some(step);
        let mut steps = Vec::new();
        for each in first..last {
            let (edge, cell) = self.step_shown(roll, pitch, each, cursor_step, in_range);
            steps.push((each, edge, cell));
        }
        let last_edge = if on_row && (last == step || last == step + 1) {
            Edge::Cursor
        } else {
            Edge::Divider
        };
        RollPart::Pitch(RollRow {
            label: roll.row_label(pitch),
            label_kind,
            steps,
            beats: beats.to_vec(),
            last_edge,
        })
    }

    fn step_shown(
        &self,
        roll: &Roll<'_>,
        pitch: i64,
        step: usize,
        cursor_step: Option<usize>,
        in_range: bool,
    ) -> (Edge, RollCell) {
        let start = roll.covering.get(&step).copied();
        let pitch_of_start = start.and_then(|start| roll.pitch_of(start));
        let plain_edge = if cursor_step.is_some_and(|cursor| step == cursor || step == cursor + 1) {
            Edge::Cursor
        } else {
            Edge::Divider
        };
        let selected = cursor_step == Some(step);
        let note_here = start.is_some() && pitch_of_start == Some(pitch);
        let hollow = start.is_some_and(|start| roll.root_is_lifted(start));
        let columns_of = |start: usize| {
            if step == start + note_span(roll.pattern, start, roll.step_size) - 1 {
                partial_cell(roll.pattern, start, roll.step_size).map_or(CELL_WIDTH, filled_columns)
            } else {
                CELL_WIDTH
            }
        };
        if !note_here {
            if let Some(start) = start.filter(|start| roll.ghost_pitches(*start).contains(&pitch)) {
                let edge = if start == step {
                    plain_edge
                } else {
                    Edge::Ghost
                };
                return (
                    edge,
                    RollCell {
                        kind: CellKind::Ghost,
                        mark: None,
                        hollow: false,
                        columns: columns_of(start),
                        selected,
                    },
                );
            }
        }
        if let (true, Some(start)) = (note_here, start) {
            let edge = if start == step {
                plain_edge
            } else {
                if hollow {
                    Edge::Hollow
                } else {
                    Edge::Note
                }
            };
            let mark = if start != step {
                None
            } else if roll.grabs(start) {
                Some(marks::MSG_GRAB_NOTE_MARK.to_string())
            } else if roll.scale.is_none() {
                roll.accidental_symbol(start).map(str::to_string)
            } else {
                None
            };
            let columns = if step == start + note_span(roll.pattern, start, roll.step_size) - 1 {
                partial_cell(roll.pattern, start, roll.step_size).map_or(CELL_WIDTH, filled_columns)
            } else {
                CELL_WIDTH
            };
            return (
                edge,
                RollCell {
                    kind: CellKind::Note,
                    mark,
                    hollow,
                    columns,
                    selected,
                },
            );
        }
        let kind = if selected || in_range {
            CellKind::Empty
        } else {
            CellKind::OutOfRange
        };
        (plain_edge, RollCell::of(kind, selected))
    }

    fn describe(&self, app: &App, roll: &Roll<'_>) -> String {
        let step = self.step.get();
        let number = step + 1;
        if !patterns::has_sound(roll.pattern, step) {
            let tied = value(roll.pattern, Row::TIE, step).is_some_and(Data::is_true);
            return named(
                if tied {
                    messages::MSG_DESCRIBE_TIED
                } else {
                    messages::MSG_DESCRIBE_EMPTY
                },
                &[(fill::STEP, number.into())],
            );
        }
        let song = app.document.song();
        let scale_name = roll.scale.clone().or_else(|| song.get_scale_name());
        let where_ = if roll.pattern.is_drum() {
            String::new()
        } else {
            named(
                messages::MSG_IN_SCALE,
                &[(
                    file_format::SongSetting::SCALE,
                    scale_name
                        .clone()
                        .unwrap_or_else(|| messages::MSG_NO_SCALE.to_string())
                        .as_str()
                        .into(),
                )],
            )
        };
        let sound = if value(roll.pattern, Row::GRAB, step).is_some_and(Data::is_true) {
            messages::MSG_GRABBED_SOUND.to_string()
        } else {
            match self.note_name(app, roll, scale_name.as_deref(), step) {
                Some(played) => format!("{played}{where_}"),
                None => named(
                    messages::MSG_DEGREE_WITHOUT_SCALE,
                    &[(
                        Row::DEGREE,
                        value(roll.pattern, Row::DEGREE, step)
                            .and_then(Data::as_whole)
                            .unwrap_or(0)
                            .to_string()
                            .as_str()
                            .into(),
                    )],
                ),
            }
        };
        let chord =
            value(roll.pattern, Row::CHORD, step)
                .map(data_text)
                .map_or(String::new(), |chord| {
                    named(
                        messages::MSG_DESCRIBE_CHORD,
                        &[(fill::CHORD, chord.as_str().into())],
                    )
                });
        let gate_now = value(roll.pattern, Row::GATE, step)
            .and_then(|gate| {
                llamatron_model::schema::checking::written_length(
                    gate,
                    Rational::whole(i128::from(MAX_GATE)),
                )
                .ok()
            })
            .unwrap_or(roll.step_size);
        let dot = value(roll.pattern, Row::DOT, step)
            .and_then(Data::as_str)
            .map_or(String::new(), |dot| named_in(labels::MSG_DOT_NAMES, dot));
        let dot = if labels::MSG_DOT_NAMES.iter().any(|(found, _)| {
            Some(*found) == value(roll.pattern, Row::DOT, step).and_then(Data::as_str)
        }) {
            dot
        } else {
            String::new()
        };
        let mut gate = format!("{}{dot}", fraction(gate_now));
        let tied_after = step + 1 < roll.pattern.get_steps() as usize
            && matches!(
                value(roll.pattern, Row::TIE, step + 1),
                Some(Data::Bool(true))
            );
        if value(roll.pattern, Row::GATE, step).is_some() && tied_after {
            gate.push_str(messages::MSG_DESCRIBE_GATE_OVERRIDDEN);
        }
        named(
            messages::MSG_DESCRIBE_NOTE,
            &[
                (fill::STEP, number.into()),
                (fill::SOUND, sound.as_str().into()),
                (fill::GATE, gate.as_str().into()),
                (fill::CHORD, chord.as_str().into()),
            ],
        )
    }

    /// The name of the note a step plays, with its octave as the set labels octaves, or None for a degree with no scale.
    fn note_name(
        &self,
        app: &App,
        roll: &Roll<'_>,
        scale: Option<&str>,
        step: usize,
    ) -> Option<String> {
        let degree = value(roll.pattern, Row::DEGREE, step)?;
        let accidental = value(roll.pattern, Row::ACCIDENTAL, step)
            .and_then(Data::as_str)
            .unwrap_or("");
        let octave = value(roll.pattern, Row::OCTAVE, step).and_then(Data::as_i64);
        let setlist = app.document.get_setlist();
        let offset = if octave_labels(setlist) == file_format::OctaveLabels::LIVE {
            LIVE_OCTAVE_OFFSET
        } else {
            0
        };
        if roll.pattern.is_drum() {
            let octave = octave.unwrap_or(setlist.get_default_drum_octave());
            return Some(format!(
                "{}{accidental}{}",
                data_text(degree),
                octave - offset
            ));
        }
        let scale = scale?;
        let octave = octave.unwrap_or(setlist.get_default_octave());
        let half_steps = scale_half_steps(setlist, scale);
        let degree = degree.as_i64()?;
        let (octaves_up, place) = (
            (degree - MIN_DEGREE).div_euclid(half_steps.len() as i64),
            (degree - MIN_DEGREE).rem_euclid(half_steps.len() as i64),
        );
        let shift = match accidental {
            "#" => 1,
            file_format::Accidental::FLAT => -1,
            _ => 0,
        };
        let moved = half_steps[place as usize] + octaves_up * HALF_STEPS_PER_OCTAVE + shift;
        let note = Note::new(
            &scale_root(setlist, scale),
            REFERENCE_OCTAVE,
            None,
            None,
            false,
        )
        .ok()?
        .half_step(moved)
        .ok()?;
        Some(format!(
            "{}{}",
            note.get_name(),
            note.get_octave_number() - REFERENCE_OCTAVE + octave - offset
        ))
    }

    fn roll_body(&self, app: &App, width: usize, height: usize) -> Drawn {
        self.keep_step(app);
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.place_cursor(&roll, &rows);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.get_steps() as usize;
        let (first, last) = self.window_of_steps(count, self.steps_shown(width, label_width));
        let pitches = self.pitches_shown(&roll, &rows, pitch, height);
        let beats = self.beats(app, &roll);
        let boxed_beside = |pitches: &[i64]| pitches.contains(&pitch).then_some(self.step.get());
        let mut lines = self.header_lines(
            app,
            &roll,
            width,
            (first, last),
            self.roll_extra(app, &roll),
        );
        let window = Window {
            first,
            last,
            beats: beats.clone(),
            cursor_pitch: pitch,
        };
        let mut parts = vec![
            self.rule(RuleKind::Top, &window, None),
            RollPart::StepNumbers,
            self.rule(RuleKind::Heading, &window, boxed_beside(&pitches[..1])),
        ];
        for (place, each) in pitches.iter().enumerate() {
            parts.push(self.pitch_row(&roll, *each, &window));
            if roll.starts_an_octave(*each) && place + 1 < pitches.len() {
                let beside = boxed_beside(&pitches[place..place + PAIR]);
                parts.push(self.rule(RuleKind::Inner, &window, beside));
            }
        }
        let beside_last = boxed_beside(&pitches[pitches.len() - 1..]);
        parts.push(self.rule(RuleKind::Bottom, &window, beside_last));
        let keyswitched = (first..last)
            .filter(|step| switches_keys(&roll, *step))
            .collect();
        let grid = RollGrid {
            parts,
            first,
            last,
            beats,
            sounding: sounding_step(app, &self.name),
            keyswitched,
            label_width,
        };
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(width, &mut map));
        Drawn {
            lines: self.with_description(app, &roll, lines, width, height),
            map: map.below(above),
        }
    }

    /// The header and grid lines with the description after them, set apart by a blank line where there's room.
    fn with_description(
        &self,
        app: &App,
        roll: &Roll<'_>,
        mut lines: Vec<Text>,
        width: usize,
        height: usize,
    ) -> Vec<Text> {
        let description = Text::styled(
            &format!(
                "{SPACE}{}",
                fit(&self.describe(app, roll), width.saturating_sub(1))
            ),
            Style::BOLD,
        );
        if lines.len() + LINES_AFTER_GRID <= height {
            lines.push(Text::default());
        }
        lines.push(description);
        lines
    }

    fn rows_body(&self, app: &App, width: usize, height: usize) -> Drawn {
        self.keep_step(app);
        let roll = Roll::of(app, &self.name);
        let mut rows = self.rows(app);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.get_steps() as usize;
        let (first, last) = self.window_of_steps(count, self.steps_shown(width, label_width));
        let screen_height = app.screen_height.get();
        rows.fit_gauge(
            screen_height,
            crate::ui::page::header_lines(self, screen_height),
            LEGEND_LINES,
        );
        self.gauge_rows.set(rows.gauge_rows);
        let (place, cursor) = self.row_cursor(&rows);
        let shown = rows.scrolled_shown(height, place, &self.first_row);
        let section = rows.section_of(&cursor);
        let hint = match section {
            Some(section) if section == words::KEYSWITCH_SECTION => {
                Some(rows.keyswitch_hint.clone())
            }
            _ => section
                .and_then(|section| {
                    labels::MSG_SECTION_HINTS
                        .iter()
                        .find(|(found, _)| *found == section)
                })
                .map(|(_, hint)| hint.to_string()),
        };
        let extra = vec![hint.unwrap_or_else(|| self.scale_said(app, &roll))];
        let mut lines = self.header_lines(app, &roll, width, (first, last), extra);
        let beats = self.beats(app, &roll);
        let label_width = self.label_width(app, &roll).max(rows.widest_label());
        let sounding = sounding_step(app, &self.name);
        let view = GridView {
            span: grid::StepSpan {
                first,
                last,
                beats: &beats,
            },
            step: self.step.get(),
            label_width,
            sounding,
        };
        let grid = rows.grid(&shown, &cursor, &view);
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(width, &mut map));
        Drawn {
            lines: self.with_description(app, &roll, lines, width, height),
            map: map.below(above),
        }
    }

    /// An arrow in the rows view: Left and Right to the step beside, Up and Down to the row above or below.
    fn move_rows(&self, app: &App, key: &str) {
        let Some(direction) = Direction::of_key(key) else {
            return;
        };
        if direction.is_vertical() {
            let count = self.rows(app).reachable().len();
            let row = stepped_place(self.row.get(), count, direction.step());
            self.row.set(row);
        } else {
            let step = stepped_place(self.step.get(), self.step_count(app), direction.step());
            self.step.set(step);
        }
    }

    /// The keys that act on the whole pattern, size, rename, reconfigure and munge, and whether the key was one; an
    /// instrument's preview pattern goes by its instrument's name, so it keeps it.
    fn press_whole_pattern(&self, app: &mut App, item: &KeyItem) -> bool {
        let whole = [
            &Keys::RESIZE,
            &Keys::RENAME,
            &Keys::RECONFIGURE,
            &Keys::MUNGE,
        ];
        if !whole.into_iter().any(|binding| item.is(binding)) {
            return false;
        }
        let place = self.whole_pattern_place(app);
        if item.is(&Keys::RESIZE) {
            super::whole_pattern::ask_steps(app, &place);
        } else if item.is(&Keys::RENAME) && instrument_previews::is_preview(&self.name) {
            app.refuse(errors::ERR_PREVIEW_KEEPS_ITS_NAME);
        } else if item.is(&Keys::RENAME) {
            super::whole_pattern::rename(app, &self.name);
        } else if item.is(&Keys::RECONFIGURE) {
            super::whole_pattern::reconfigure(app, &place);
        } else {
            super::whole_pattern::munge(app, &place);
        }
        true
    }

    /// Home or End: the cursor to the pattern's first step, or its last.
    fn jump_to_end(&self, app: &App, step: Step) {
        let last = self.step_count(app).saturating_sub(1);
        let end = match step {
            Step::Back => 0,
            Step::Forward => last,
        };
        self.step.set(end);
    }

    /// Move the cursor to the next section's heading, or the one before, stopping at the first and the last.
    fn jump_section(&self, app: &App, step: Step) {
        let rows = self.rows(app);
        let headings: Vec<usize> = rows
            .reachable()
            .iter()
            .enumerate()
            .filter(|(_, row)| matches!(row, RowName::Section(_)))
            .map(|(place, _)| place)
            .collect();
        if let Some(found) = heading_from(&headings, self.row.get(), step) {
            self.row.set(found);
        }
    }

    /// An arrow on the piano roll: Up and Down to the pitch above or below, Left and Right to the step beside.
    fn move_roll(&self, app: &App, key: &str) {
        let Some(direction) = Direction::of_key(key) else {
            return;
        };
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.place_cursor(&roll, &rows);
        if direction.is_vertical() {
            let place = rows.iter().position(|row| *row == pitch).unwrap_or(0);
            let moved = stepped_place(place, rows.len(), direction.step());
            self.pitch.set(rows.get(moved).copied());
        } else {
            let step = stepped_place(self.step.get(), self.step_count(app), direction.step());
            self.step.set(step);
        }
    }
}

/// How many of a cell's columns a part of a step fills, rounded to the nearest, never none or all.
fn filled_columns(part: Rational) -> usize {
    // Rounded to the nearest column: twice the columns plus one, halved.
    let twice = HALVES as i128;
    let columns = (part.numerator() * CELL_WIDTH as i128 * twice + part.denominator())
        .div_euclid(part.denominator() * twice);
    (columns as usize).clamp(1, CELL_WIDTH - 1)
}

/// An exact length as a file writes it: a whole number, or a fraction like 3/16.
fn fraction(length: Rational) -> String {
    if length.denominator() == 1 {
        length.numerator().to_string()
    } else {
        format!("{}/{}", length.numerator(), length.denominator())
    }
}

fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        other => format!("{other:?}"),
    }
}

/// The header lines laid out as columns of cells, each column as wide as its widest cell, a line's last cell as it is.
fn header_cells(lines: &[Vec<String>]) -> Vec<String> {
    let mut widths: BTreeMap<usize, usize> = BTreeMap::new();
    for cells in lines {
        for (column, cell) in cells[..cells.len() - 1].iter().enumerate() {
            let width = widths.entry(column).or_insert(0);
            *width = (*width).max(cell_width(cell));
        }
    }
    lines
        .iter()
        .map(|cells| {
            let mut padded: Vec<String> = cells[..cells.len() - 1]
                .iter()
                .enumerate()
                .map(|(column, cell)| fit(cell, widths[&column]))
                .collect();
            padded.push(cells[cells.len() - 1].clone());
            format!(
                "{}{}",
                marks::MSG_HEADER_INDENT,
                padded.join(marks::MSG_HEADER_CELL_GAP)
            )
        })
        .collect()
}

impl PatternEditor {
    /// The rows view's keys: ESC, the arrows, the ends and the jump between sections, Tab to the roll, the keys that insert and
    /// remove a step, the editor's own, then the keys of the row the cursor is on.
    fn rows_keys(&self, app: &App) -> Vec<KeyItem> {
        let editor = |binding| KeyItem::of(&Keys::CLASS, binding);
        let view = |binding| KeyItem::of(&RowsKeys::CLASS, binding);
        let rows = self.rows(app);
        let (_, cursor) = self.row_cursor(&rows);
        let mut keys = vec![
            editor(&Keys::BACK),
            view(&RowsKeys::MOVE).wanting_key(),
            view(&RowsKeys::ENDS),
            view(&RowsKeys::SECTION),
        ];
        if !rows.pattern.is_drum() {
            keys.push(editor(&Keys::TO_ROLL));
        }
        let takes_letters = rows.pattern.is_drum() && cursor == RowName::Row(Row::DEGREE);
        keys.push(view(&RowsKeys::INSERT_STEP));
        if self.step_count(app) > 1 && !takes_letters {
            keys.push(view(&RowsKeys::REMOVE_STEP));
        }
        keys.extend([
            editor(&Keys::RESIZE),
            editor(&Keys::MUNGE),
            editor(&Keys::RECONFIGURE),
            editor(&Keys::RENAME),
        ]);
        match pattern_listen_key(app, &self.name) {
            Some(ListenKey::Listen) => keys.push(editor(&Keys::LISTEN)),
            Some(ListenKey::Stop) => {
                keys.push(editor(&Keys::STOP_LISTENING));
            }
            None => {}
        }
        keys.extend(rows.keys(&cursor, self.keep_step(app)));
        keys
    }
}

impl Keyed for PatternEditor {
    fn name(&self) -> &'static str {
        "PatternEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.on_roll_now.set(self.on_roll(app));
        let editor = |binding| KeyItem::of(&Keys::CLASS, binding);
        let roll = |binding| KeyItem::of(&RollKeys::CLASS, binding);
        if !self.on_roll(app) {
            return self.rows_keys(app);
        }
        let mut keys = vec![
            editor(&Keys::BACK),
            roll(&RollKeys::MOVE).wanting_key(),
            roll(&RollKeys::ENDS),
        ];
        keys.push(editor(if self.on_roll(app) {
            &Keys::TO_EDITOR
        } else {
            &Keys::TO_ROLL
        }));
        keys.extend([
            editor(&Keys::RESIZE),
            editor(&Keys::MUNGE),
            editor(&Keys::RECONFIGURE),
            editor(&Keys::RENAME),
        ]);
        match pattern_listen_key(app, &self.name) {
            Some(ListenKey::Listen) => keys.push(editor(&Keys::LISTEN)),
            Some(ListenKey::Stop) => {
                keys.push(editor(&Keys::STOP_LISTENING));
            }
            None => {}
        }
        for binding in [
            &RollKeys::PLACE,
            &RollKeys::CHORD,
            &RollKeys::KEYSWITCH,
            &RollKeys::SHORTER,
            &RollKeys::LONGER,
            &RollKeys::KNIFE,
            &RollKeys::ACCIDENTAL,
            &RollKeys::ERASE,
            &RollKeys::GRAB,
            &RollKeys::ENTRY_SIZE,
        ] {
            keys.push(roll(binding));
        }
        keys
    }

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        self.on_roll_now.set(self.on_roll(app));
        in_order(&Keys::CLASS, self.keys(app))
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::LISTEN) {
            let name = self.name.clone();
            listen_to_pattern(app, &name);
            return;
        }
        if item.is(&Keys::STOP_LISTENING) {
            stop_listening_to_pattern(app);
            return;
        }
        if self.press_whole_pattern(app, item) {
            return;
        }
        if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&RollKeys::MOVE) && self.on_roll(app) {
            // The arrows are one shared entry, answered by the view the cursor is in.
            self.move_roll(app, key);
        } else if item.is(&RollKeys::ENDS) && self.on_roll(app) {
            self.jump_to_end(app, item.step_of(key));
        } else if item.is(&Keys::TO_EDITOR) || item.is(&Keys::TO_ROLL) {
            app.session.on_roll = !app.session.on_roll;
        } else if item.is(&RowsKeys::MOVE) {
            self.typed.borrow_mut().clear();
            self.move_rows(app, key);
        } else if item.is(&RowsKeys::INSERT_STEP) {
            let step = self.keep_step(app);
            self.change_pattern(app, |pattern| {
                pattern.insert_step(step).map_err(|problem| problem.message)
            });
        } else if item.is(&RowsKeys::REMOVE_STEP) {
            let step = self.keep_step(app);
            self.change_pattern(app, |pattern| {
                pattern.remove_step(step).map_err(|problem| problem.message)
            });
            self.keep_step(app);
        } else if item.is(&RowsKeys::ENDS) {
            self.jump_to_end(app, item.step_of(key));
        } else if item.is(&RowsKeys::SECTION) {
            self.jump_section(app, item.step_of(key));
        } else if item.is(&crate::keybindings::SectionRow::OPEN)
            || item.is(&crate::keybindings::SectionRow::CLOSE)
        {
            let rows = self.rows(app);
            if let (_, RowName::Section(section)) = self.row_cursor(&rows) {
                app.session.open_sections.toggle(section);
            }
        }
        if self.on_roll(app) {
            self.press_roll(app, item);
        } else {
            self.press_row(app, item, key);
        }
        self.on_roll_now.set(self.on_roll(app));
    }
}

impl Page for PatternEditor {
    /// A whole-pattern dialog's answer puts the cursor on a step, or the rows view at its top.
    fn go_to_row(&mut self, _app: &App, row: &str) {
        if row == words::TOP {
            self.row.set(0);
            self.first_row.set(0);
        } else if let Ok(step) = row.parse() {
            self.step.set(step);
        }
    }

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

    fn stack_name(&self) -> &str {
        "PatternEditor"
    }

    /// Say the chord under the cursor, in the scale the pattern is known to play under, while the cursor rests on a step
    /// that holds one; nothing for a drum pattern, a single note, or a step that grabs its note.
    fn resting_status(&self, app: &App) -> String {
        let step = self.keep_step(app);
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

    fn body(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        self.drawn(app, width, height).lines
    }

    /// The rows view or the piano roll, with the map of the grid drawn, the cursor's cell among it.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        self.on_roll_now.set(self.on_roll(app));
        if !self.on_roll(app) {
            return self.rows_body(app, width, height);
        }
        self.roll_body(app, width, height)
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

    fn caption(&self, _app: &App) -> String {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::PATTERNS).to_uppercase();
        named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (
                    fill::NAME,
                    patterns::shown_pattern_name(&self.name).as_str().into(),
                ),
            ],
        )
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

impl PatternEditor {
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

    /// Do what a key of the row under the cursor does to the cursor's step, where it is one of the row's own keys.
    fn press_row(&self, app: &mut App, item: &KeyItem, key: &str) {
        let step = self.keep_step(app);
        let edit = {
            let rows = self.rows(app);
            let (_, row) = self.row_cursor(&rows);
            let RowName::Row(name) = row else {
                return;
            };
            if !rows
                .keys(&RowName::Row(name), step)
                .iter()
                .any(|own| own.binding == item.binding)
            {
                return;
            }
            let typed = self.typed.borrow().clone();
            rows.edit(
                name,
                step,
                &RowKey {
                    item,
                    key,
                    typed: &typed,
                },
            )
        };
        self.apply_row_edit(app, step, edit);
    }

    /// Make a row's edit of a step as one change, or ask in its dialog.
    fn apply_row_edit(&self, app: &mut App, step: usize, edit: RowEdit) {
        if let Some(typed) = edit.typed.clone() {
            *self.typed.borrow_mut() = typed;
        }
        if let Some(asking) = edit.asking {
            self.ask_row(app, step, asking);
            return;
        }
        if edit.continues {
            app.document.continue_edit();
        }
        if !edit.writes.is_empty() || edit.clear_sound || edit.statement.is_some() {
            let (writes, clear, statement) = (edit.writes, edit.clear_sound, edit.statement);
            self.change_pattern(app, |pattern| {
                if clear {
                    pattern
                        .clear_sound(step)
                        .map_err(|problem| problem.message)?;
                }
                for (row, value) in writes {
                    pattern
                        .set_value(&row, step, value)
                        .map_err(|problem| problem.message)?;
                }
                if let Some((kind, statement)) = statement {
                    pattern
                        .set_statement(kind, step, statement.as_ref())
                        .map_err(|problem| problem.message)?;
                }
                Ok(())
            });
        }
        if let Some(refusal) = edit.refusal {
            app.refuse(&refusal);
        }
    }

    /// Ask for a row's number or length in a prompt, and write what was typed where it is in range.
    fn ask_row(
        &self,
        app: &mut App,
        step: usize,
        asking: crate::pages::pattern::rows_view::RowAsking,
    ) {
        use crate::pages::pattern::rows_view::RowAsking;
        let name = self.name.clone();
        if let RowAsking::Chord { opens_on } = asking {
            self.pick_chord(app, step, opens_on);
            return;
        }
        if let RowAsking::Statement(statement) = asking {
            self.ask_statement(app, step, &statement);
            return;
        }
        let (title, shown, then): (String, String, Then) = match asking {
            RowAsking::Chord { .. } | RowAsking::Statement(_) => return,
            RowAsking::Number {
                row,
                title,
                value,
                lowest,
                highest,
            } => {
                let label = named_in(labels::MSG_ROW_LABELS, &row);
                let then: Then = Box::new(move |app: &mut App, answer: &Answer| {
                    let Answer::Typed(text) = answer else {
                        return;
                    };
                    let Some(number) = typed_integer(app, text) else {
                        return;
                    };
                    if !(lowest..=highest).contains(&number) {
                        let words = [
                            (fill::ROW, label.as_str().into()),
                            (fill::LOW, lowest.into()),
                            (fill::HIGH, highest.into()),
                        ];
                        app.refuse(&named(errors::ERR_ROW_OUT_OF_RANGE, &words));
                        return;
                    }
                    write_value(app, &name, &row, step, Some(Data::whole(number)));
                });
                (title, value.to_string(), then)
            }
            RowAsking::Length {
                row,
                title,
                value,
                most,
            } => {
                let then: Then = Box::new(move |app: &mut App, answer: &Answer| {
                    let Answer::Typed(text) = answer else {
                        return;
                    };
                    let Some(length) = typed_length(app, text, most) else {
                        return;
                    };
                    write_value(
                        app,
                        &name,
                        &row,
                        step,
                        Some(Data::text(&length.to_string())),
                    );
                });
                (title, value, then)
            }
        };
        let prompt = PromptDialog::new(&title, &shown).then(then);
        app.show_dialog(Box::new(prompt));
    }

    /// Ask for a statement's part: a picker of its choices on the one held now, or a prompt for its number within the
    /// statements' bounds; the answer is given to the step's statement as stepping the part would give it.
    fn ask_statement(
        &self,
        app: &mut App,
        step: usize,
        asking: &crate::pages::pattern::rows_view::StatementAsking,
    ) {
        let name = self.name.clone();
        let change = asking.change.clone();
        let Some(choices) = asking.choices.clone() else {
            let label = asking.title.clone();
            let then: Then = Box::new(move |app: &mut App, answer: &Answer| {
                let Answer::Typed(text) = answer else {
                    return;
                };
                let Some(number) = typed_integer(app, text) else {
                    return;
                };
                if number.abs() > MAX_STATEMENT_NUMBER {
                    let words = [
                        (fill::ROW, label.as_str().into()),
                        (fill::LOW, (-MAX_STATEMENT_NUMBER).into()),
                        (fill::HIGH, MAX_STATEMENT_NUMBER.into()),
                    ];
                    app.refuse(&named(errors::ERR_ROW_OUT_OF_RANGE, &words));
                    return;
                }
                let edit = change.given(Some(Data::whole(number)));
                write_statement(app, &name, step, edit);
            });
            let prompt = PromptDialog::new(&asking.title, &asking.current_text()).then(then);
            app.show_dialog(Box::new(prompt));
            return;
        };
        let mut picker = ChoiceDialog::new(
            &asking.title,
            asking.shown_choices(),
            asking.current_place(),
        );
        picker.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
            let Answer::Chosen(place) = answer else {
                return;
            };
            let Some(chosen) = choices.get(*place) else {
                return;
            };
            write_statement(app, &name, step, change.given(chosen.clone()));
        }));
        app.show_dialog(Box::new(picker));
    }
}

/// Give a step the statement an edit holds, as one change, or say why it was refused.
fn write_statement(app: &mut App, name: &str, step: usize, edit: RowEdit) {
    if let Some(refusal) = edit.refusal {
        app.refuse(&refusal);
        return;
    }
    let Some((kind, statement)) = edit.statement else {
        return;
    };
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(pattern) = setlist.get_pattern_mut(name) {
            if let Err(problem) = pattern.set_statement(kind, step, statement.as_ref()) {
                refusal = Some(problem.message);
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

/// Whether a step switches keys: it sounds, and its Keyswitch row holds a slot.
fn switches_keys(roll: &Roll<'_>, step: usize) -> bool {
    let holds_slot = value(roll.pattern, Row::KEYSWITCH, step)
        .is_some_and(|slots| !matches!(slots, Data::List(items) if items.is_empty()));
    holds_slot && patterns::has_sound(roll.pattern, step)
}

/// Write one value of a pattern's step, as one change, saying why where the pattern refused it.
fn write_value(app: &mut App, name: &str, row: &str, step: usize, value: Option<Data>) {
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(pattern) = setlist.get_pattern_mut(name) {
            if let Err(problem) = pattern.set_value(row, step, value) {
                refusal = Some(problem.message);
            }
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

impl PatternEditor {
    /// Where the editor is, for a whole-pattern dialog: the pattern, the cursor's step, and what its notes are measured
    /// against, the scale the pattern is known to play under, none for a drum pattern.
    fn whole_pattern_place(&self, app: &App) -> super::whole_pattern::Place {
        let step = self.keep_step(app);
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

/// What a key of the roll works on: the step, the note under the cursor at its pitch, the note covering the step at any
/// pitch, the note the cursor's row writes, the step's length and the length a drawn note lasts.
struct RollPlace {
    step: usize,
    here: Option<usize>,
    covering: Option<usize>,
    note: (Data, i64, Option<&'static str>),
    step_size: Rational,
    entry_size: Rational,
    grabs: bool,
}

impl PatternEditor {
    /// What a key of the roll works on, as the roll stands.
    fn roll_place(&self, app: &App) -> RollPlace {
        let step = self.keep_step(app);
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.place_cursor(&roll, &rows);
        let covering = roll.covering.get(&step).copied();
        let here = covering.filter(|start| roll.pitch_of(*start) == Some(pitch));
        let (degree, octave, accidental) = roll.note_at(pitch);
        let written = |data: Option<&Data>| {
            data.and_then(Data::as_str)
                .and_then(|text| Rational::parse(text).ok())
        };
        let entry_size = written(roll.pattern.get_written(PatternSetting::ENTRY_SIZE))
            .or_else(|| {
                written(
                    app.document
                        .song()
                        .get_written(file_format::SongSetting::ENTRY_SIZE),
                )
            })
            .unwrap_or(roll.step_size);
        let grabs = here.is_some_and(|start| {
            value(roll.pattern, Row::GRAB, start).is_some_and(|grab| grab.is_true())
        });
        RollPlace {
            step,
            here,
            covering,
            note: (Data::whole(degree), octave, accidental),
            step_size: roll.step_size,
            entry_size,
            grabs,
        }
    }

    /// Do what a key of the piano roll does to the note under the cursor, or at the cursor.
    fn press_roll(&self, app: &mut App, item: &KeyItem) {
        let place = self.roll_place(app);
        if item.is(&RollKeys::PLACE) {
            self.place_or_take_out(app, &place);
        } else if item.is(&RollKeys::ERASE) {
            self.take_out(app, &place);
        } else if item.is(&RollKeys::LONGER) {
            self.lengthen(app, &place);
        } else if item.is(&RollKeys::SHORTER) {
            self.shorten(app, &place);
        } else if item.is(&RollKeys::KNIFE) {
            self.split(app, &place);
        } else if item.is(&RollKeys::ACCIDENTAL) {
            self.cycle_accidental(app, &place);
        } else if item.is(&RollKeys::GRAB) {
            self.toggle_grab(app, &place);
        } else if item.is(&RollKeys::ENTRY_SIZE) {
            self.pick_entry_size(app);
        } else if item.is(&RollKeys::CHORD) {
            self.chord_here(app, &place);
        } else if item.is(&RollKeys::KEYSWITCH) {
            self.keyswitches_here(app, &place);
        }
    }

    /// The note the roll's cursor is on, or None with the status line saying there is none.
    fn note_here(app: &mut App, place: &RollPlace) -> Option<usize> {
        if place.here.is_none() {
            app.refuse(errors::ERR_NO_NOTE_HERE);
        }
        place.here
    }

    /// Place a note where the cursor is, or take out the note it is on.
    fn place_or_take_out(&self, app: &mut App, place: &RollPlace) {
        match place.here {
            Some(start) => self.clear_note(app, start),
            None => self.draw_here(app, place),
        }
    }

    /// Take out the note the cursor is on.
    fn take_out(&self, app: &mut App, place: &RollPlace) {
        if let Some(start) = Self::note_here(app, place) {
            self.clear_note(app, start);
        }
    }

    /// Clear the note starting on a step.
    fn clear_note(&self, app: &mut App, start: usize) {
        self.change_pattern(app, |pattern| {
            pattern
                .clear_sound(start)
                .map_err(|problem| problem.message)
        });
    }

    /// Make the note the cursor is on a step longer.
    fn lengthen(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        let step_size = place.step_size;
        self.reshape(app, errors::ERR_NO_ROOM_AFTER, |pattern| {
            patterns::lengthen_note(pattern, start, step_size)
        });
    }

    /// Make the note the cursor is on a step shorter.
    fn shorten(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        let step_size = place.step_size;
        self.reshape(app, errors::ERR_NOTE_IS_ONE_STEP, |pattern| {
            patterns::shorten_note(pattern, start, step_size)
        });
    }

    /// Split the note the cursor is inside at the cursor's step.
    fn split(&self, app: &mut App, place: &RollPlace) {
        let inside = place.here.is_some_and(|start| start != place.step);
        if !inside {
            app.refuse(errors::ERR_NOTHING_TO_SPLIT);
            return;
        }
        let step = place.step;
        self.reshape(app, errors::ERR_NOTHING_TO_SPLIT, |pattern| {
            patterns::split_note(pattern, step)
        });
    }

    /// Cycle the accidental of the note the cursor is on, the cursor following the note to its new row, which may be a
    /// row of its own between two degrees.
    fn cycle_accidental(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        self.change_pattern(app, |pattern| patterns::cycle_accidental(pattern, start));
        let roll = Roll::of(app, &self.name);
        if let Some(pitch) = roll.pitch_of(start) {
            self.pitch.set(Some(pitch));
        }
    }

    /// Turn the grab of the note the cursor is on, on or off.
    fn toggle_grab(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        let grabs = place.grabs;
        self.change_pattern(app, |pattern| {
            pattern
                .set_value(Row::GRAB, start, Some(Data::Bool(!grabs)))
                .map_err(|problem| problem.message)
        });
    }

    /// Pick a chord for the note covering the cursor's step, a note drawn there first where none covers it.
    fn chord_here(&self, app: &mut App, place: &RollPlace) {
        if place.covering.is_none() {
            self.draw_here(app, place);
        }
        let roll = Roll::of(app, &self.name);
        if let Some(start) = roll.covering.get(&place.step).copied() {
            self.pick_chord(app, start, QUALITY_LIST);
        }
    }

    /// Pick the keyswitches of the note covering the cursor's step, refused where no note covers it.
    fn keyswitches_here(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = place.covering else {
            app.refuse(errors::ERR_NO_NOTE_ON_STEP);
            return;
        };
        self.pick_keyswitches(app, start);
    }

    /// Open the Chord dialog on a step, a single note among the qualities, and store what it answers on the step's Chord,
    /// Tension, Inversion, Scale and Double rows; the editor underneath shows the chord as the choice moves.
    fn pick_chord(&self, app: &mut App, step: usize, opens_on: usize) {
        use llamatron_model::schema::tables::file_format::{CHORD_SYMBOLS, DOUBLINGS};
        use llamatron_model::schema::tables::limits::INVERSIONS;

        use crate::dialogs::chord::{ChordChoice, ChordDialog, ChordOffer};
        let Some(pattern) = app.document.get_setlist().get_pattern(&self.name) else {
            return;
        };
        let text_of = |row: &str| match value(pattern, row, step) {
            Some(Data::Text(text)) => Some(text.clone()),
            Some(Data::Whole(whole)) => Some(whole.to_string()),
            _ => None,
        };
        let current = ChordChoice {
            quality: text_of(Row::CHORD),
            inversion: value(pattern, Row::INVERSION, step).and_then(Data::as_i64),
            tensions: value(pattern, Row::TENSION, step)
                .and_then(Data::as_list)
                .map(|tensions| {
                    tensions
                        .iter()
                        .filter_map(|tension| tension.as_str().map(str::to_string))
                        .collect()
                }),
            kind: text_of(Row::CHORD_SCALE),
            doubling: text_of(Row::DOUBLE),
        };
        let mut qualities = vec![None];
        qualities.extend(CHORD_SYMBOLS.iter().map(|symbol| Some(symbol.to_string())));
        let mut quality_names = vec![messages::MSG_QUALITY_SINGLE_NOTE.to_string()];
        quality_names.extend(CHORD_SYMBOLS.iter().map(|symbol| {
            let said = labels::MSG_CHORD_NAMES
                .iter()
                .find(|(each, _)| each == symbol)
                .map_or("", |(_, said)| *said);
            named(
                marks::MSG_CHORD_SYMBOL_NAMED,
                &[(fill::SYMBOL, (*symbol).into()), (fill::NAME, said.into())],
            )
        }));
        let mut inversions = vec![None];
        inversions.extend(INVERSIONS.iter().map(|inversion| Some(*inversion)));
        let mut doublings = vec![None];
        doublings.extend(DOUBLINGS.iter().map(|doubling| Some(doubling.to_string())));
        let where_ = named(
            messages::MSG_CHORD_OF_STEP,
            &[
                (fill::STEP, (step + 1).into()),
                (fill::PATTERN, self.name.as_str().into()),
            ],
        );
        let name = self.name.clone();
        let in_words =
            move |app: &App, choice: &ChordChoice| chord_in_words(app, &name, step, choice);
        let said_words = in_words.clone();
        let keyboard_words = in_words;
        let name = self.name.clone();
        let keyboard = move |app: &App, choice: &ChordChoice| {
            step_keyboard(app, &name, &keyboard_words(app, choice), choice)
        };
        let name = self.name.clone();
        let written =
            move |app: &mut App, choice: &ChordChoice| write_chord(app, &name, step, choice);
        let offer = ChordOffer {
            title: named(
                messages::MSG_CHORD_DIALOG_TITLE,
                &[(fill::WHERE, where_.as_str().into())],
            ),
            qualities,
            quality_names,
            inversions,
            doublings: Some(doublings),
            current,
            opens_on,
            said: Box::new(move |app: &App, choice: &ChordChoice| {
                said_words(app, choice).sentences()
            }),
            keyboard: Some(Box::new(keyboard)),
            moved: Some(Box::new(written.clone())),
            then: Box::new(written),
        };
        app.show_dialog(Box::new(ChordDialog::new(offer)));
    }

    /// Open the dialog that picks the keyswitches of the note starting on a step, and store what it answers on the step's
    /// Keyswitch row.
    fn pick_keyswitches(&self, app: &mut App, step: usize) {
        let (instrument, said) = crate::music::keyswitches::keyswitch_instrument(
            app,
            &self.name,
            self.opened_track.as_deref(),
        );
        let keyswitches = crate::music::keyswitches::keyswitches_of(app, instrument.as_deref());
        let names = keyswitches
            .iter()
            .map(|keyswitch| {
                keyswitch
                    .name
                    .clone()
                    .unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string())
            })
            .collect();
        let notes = keyswitches
            .iter()
            .map(|keyswitch| {
                keyswitch.note.map_or(String::new(), |note| {
                    crate::music::keyswitches::note_text(app, note)
                })
            })
            .collect();
        let picked = app
            .document
            .get_setlist()
            .get_pattern(&self.name)
            .and_then(|pattern| value(pattern, Row::KEYSWITCH, step))
            .and_then(Data::as_list)
            .map_or(Vec::new(), |slots| {
                slots
                    .iter()
                    .filter_map(|slot| slot.as_whole().map(|slot| slot as usize))
                    .collect()
            });
        let title = named(
            messages::MSG_KEYSWITCH_DIALOG_TITLE,
            &[(fill::STEP, (step + 1).into())],
        );
        let name = self.name.clone();
        let then = Box::new(move |app: &mut App, slots: Vec<usize>| {
            let written = (!slots.is_empty()).then(|| {
                Data::List(
                    slots
                        .into_iter()
                        .map(|slot| Data::Whole(slot as i128))
                        .collect(),
                )
            });
            super::whole_pattern::change_pattern(app, &name, |pattern| {
                pattern
                    .set_value(Row::KEYSWITCH, step, written)
                    .map_err(|problem| problem.message)
            });
        });
        app.show_dialog(Box::new(KeyswitchDialog::new(
            &title, &said, names, notes, picked, then,
        )));
    }

    /// Draw a note of the entry size at the cursor.
    fn draw_here(&self, app: &mut App, place: &RollPlace) {
        let (step, note, entry_size, step_size) = (
            place.step,
            place.note.clone(),
            place.entry_size,
            place.step_size,
        );
        self.change_pattern(app, |pattern| {
            patterns::draw_note(pattern, step, note, entry_size, step_size)
        });
    }

    /// Change a note through an edit that says whether it could, noting a change only where it did and saying why not
    /// otherwise.
    fn reshape(
        &self,
        app: &mut App,
        refusal: &str,
        change: impl FnOnce(&mut Pattern) -> Result<bool, String>,
    ) {
        let mut pattern = match app.document.get_setlist().get_pattern(&self.name) {
            Some(pattern) => pattern.clone(),
            None => return,
        };
        match change(&mut pattern) {
            Ok(true) => self.change_pattern(app, |held| {
                *held = pattern;
                Ok(())
            }),
            Ok(false) => app.refuse(refusal),
            Err(problem) => app.refuse(&problem),
        }
    }

    /// Ask for the pattern's entry size: the song's first, then the step sizes, opening on what the pattern has now.
    fn pick_entry_size(&self, app: &mut App) {
        use llamatron_model::schema::tables::file_format::STEP_SIZE_CHOICES;
        let written = app
            .document
            .get_setlist()
            .get_pattern(&self.name)
            .and_then(|pattern| pattern.get_written(PatternSetting::ENTRY_SIZE))
            .and_then(Data::as_str)
            .map(str::to_string);
        let mut options = vec![labels::MSG_SONG_ENTRY_SIZE_CHOICE.to_string()];
        options.extend(STEP_SIZE_CHOICES.iter().map(|choice| choice.to_string()));
        let current = written
            .as_ref()
            .and_then(|written| {
                STEP_SIZE_CHOICES
                    .iter()
                    .position(|choice| choice == written)
            })
            .map_or(0, |place| place + 1);
        let name = self.name.clone();
        let mut dialog = ChoiceDialog::new(labels::MSG_ENTRY_SIZE_LABEL, options, current);
        dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
            let Answer::Chosen(place) = answer else {
                return;
            };
            let chosen = place
                .checked_sub(1)
                .map(|place| Data::text(STEP_SIZE_CHOICES[place]));
            let name = name.clone();
            app.document.change_set(|setlist| {
                if let Some(pattern) = setlist.get_pattern_mut(&name) {
                    pattern.set_written(PatternSetting::ENTRY_SIZE, chosen);
                }
            });
        }));
        app.show_dialog(Box::new(dialog));
    }
}

/// A step's chord in words with a choice in place of the step's own, in the scale the pattern is known to play under; a
/// step that grabs its note has no degree of its own, so its chord has no name.
fn chord_in_words(
    app: &App,
    name: &str,
    step: usize,
    choice: &crate::dialogs::chord::ChordChoice,
) -> crate::music::chord_text::ChordInWords {
    let setlist = app.document.get_setlist();
    let pattern = setlist.get_pattern(name);
    let degree = pattern
        .and_then(|pattern| value(pattern, Row::DEGREE, step))
        .and_then(Data::as_whole);
    let accidental = pattern
        .and_then(|pattern| value(pattern, Row::ACCIDENTAL, step))
        .and_then(Data::as_str)
        .map(str::to_string);
    let known = known_scale(app, name).filter(|_| degree.is_some());
    crate::music::chord_text::ChordInWords {
        scale: known,
        degree: degree.unwrap_or(1) as i64,
        accidental,
        kind: choice.kind.clone(),
        symbol: choice.quality.clone(),
        tensions: choice.tensions.clone().unwrap_or_default(),
        own_degree: None,
        single_note: true,
        doubling: choice.doubling.clone(),
    }
}

/// The scale the pattern is known to play under, the first of its uses' scales, or None for a drum pattern or none.
fn known_scale(app: &App, name: &str) -> Option<crate::music::chord_text::ChordScale> {
    let setlist = app.document.get_setlist();
    if setlist.get_pattern(name).is_none_or(Pattern::is_drum) {
        return None;
    }
    let scale = scales_of_pattern(setlist, app.document.song(), name)
        .first()
        .cloned()?;
    let held = setlist.get_named_scale(&scale)?;
    crate::music::chord_text::ChordScale::new(
        &scale_root(setlist, &scale),
        held.get_kind().as_str()?,
    )
}

/// The lines of a keyboard showing a step's chord in the pattern's scale, for the Chord dialog: the scale's keys in an
/// outline's color and the chord's filled; None where the scale isn't known for certain.
fn step_keyboard(
    app: &App,
    name: &str,
    words: &crate::music::chord_text::ChordInWords,
    choice: &crate::dialogs::chord::ChordChoice,
) -> Option<Vec<Text>> {
    use crate::widgets::grids::keyboard::{chord_keys, Keyboard, KeyboardView};
    use crate::widgets::map::Map;
    use crate::widgets::Widget;
    let setlist = app.document.get_setlist();
    if setlist.get_pattern(name).is_none_or(Pattern::is_drum)
        || scales_of_pattern(setlist, app.document.song(), name).len() != 1
    {
        return None;
    }
    let names = words.note_names();
    if names.is_empty() {
        return None;
    }
    let scale = scales_of_pattern(setlist, app.document.song(), name)[0].clone();
    let inversion = choice
        .quality
        .as_ref()
        .and(choice.inversion)
        .map(|inversion| inversion as usize);
    let keyboard = Keyboard {
        root: scale_root(setlist, &scale),
        half_steps: scale_half_steps(setlist, &scale),
        chord: chord_keys(&names, inversion, choice.doubling.as_deref()),
    };
    let view = KeyboardView {
        rows: keyboard.rows(),
    };
    let any_width = 0;
    Some(view.draw(any_width, &mut Map::default()))
}

/// Write a chord choice on a step's Chord, Tension, Inversion, Scale and Double rows; a single note takes no tensions and
/// no inversion.
fn write_chord(
    app: &mut App,
    name: &str,
    step: usize,
    choice: &crate::dialogs::chord::ChordChoice,
) {
    let symbol = choice.quality.as_ref().map(|symbol| {
        symbol
            .parse::<i128>()
            .map_or_else(|_| Data::text(symbol), Data::Whole)
    });
    let tensions = choice
        .quality
        .as_ref()
        .and(choice.tensions.as_ref())
        .map(|tensions| Data::List(tensions.iter().map(|tension| Data::text(tension)).collect()));
    let inversion = choice
        .quality
        .as_ref()
        .and(choice.inversion)
        .map(Data::whole);
    let kind = choice.kind.as_ref().map(|kind| Data::text(kind));
    let doubling = choice
        .doubling
        .as_ref()
        .map(|doubling| Data::text(doubling));
    super::whole_pattern::change_pattern(app, name, |pattern| {
        for (row, value) in [
            (Row::CHORD, symbol),
            (Row::TENSION, tensions),
            (Row::INVERSION, inversion),
            (Row::CHORD_SCALE, kind),
            (Row::DOUBLE, doubling),
        ] {
            pattern
                .set_value(row, step, value)
                .map_err(|problem| problem.message)?;
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::pattern::open_clip_pattern;
    use crate::testing::screen_reader::Screen;

    /// A pattern written for a scale of five notes, played under one of seven, says so in its header.
    #[test]
    fn a_pattern_under_a_scale_of_another_size_says_what_it_was_written_for() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/pentatonic_pattern_under_major.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
        let mut tracker =
            crate::ui::app::Tracker::new(crate::document::Document::new(setlist, None));
        tracker
            .app
            .show_page(open_clip_pattern(spec::TUNE, Vec::new(), words::LEAD));
        tracker.settle();
        let scale_length = 5;
        let written_for = named(
            labels::MSG_WRITTEN_FOR,
            &[
                (fill::SCALE, "".into()),
                (fill::LENGTH, scale_length.into()),
            ],
        );
        let screen = Screen::of(&tracker);
        let written = written_for
            .trim_start_matches(messages::MSG_LIST_JOIN)
            .trim();
        assert!(screen.shows(written), "{:#?}", screen.lines());
    }

    /// The pattern editor reports where its grid draws the cursor, and Right moves the reported cell along its line to
    /// the step after.
    #[test]
    fn the_grid_reports_its_cursor_and_right_moves_it_along_the_line() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/one_clip_set.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
        let mut tracker =
            crate::ui::app::Tracker::new(crate::document::Document::new(setlist, None));
        tracker
            .app
            .show_page(open_clip_pattern(spec::TUNE, Vec::new(), words::LEAD));
        tracker.settle();
        let before = Screen::of(&tracker)
            .cursor_area()
            .expect("the cursor is reported");
        tracker.press(llamatron_names::keys::RIGHT);
        let after = Screen::of(&tracker)
            .cursor_area()
            .expect("the cursor is reported");
        assert_eq!(after.top, before.top);
        assert!(after.left > before.left, "{before:?} then {after:?}");
    }
}
