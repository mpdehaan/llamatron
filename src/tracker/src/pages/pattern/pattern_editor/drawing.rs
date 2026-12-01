// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's drawing: the header of the pattern's settings, the piano roll's and the rows view's bodies, and
//! the line describing the cursor's step.

use std::collections::BTreeMap;

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::same_name;
use llamatron_model::schema::tables::file_format::{PatternSetting, Row};
use llamatron_model::schema::tables::limits::{MAX_GATE, MIN_DEGREE};
use llamatron_model::values::note::Note;
use llamatron_names::file_format::LIVE_OCTAVE_OFFSET;
use llamatron_names::units::{HALF_STEPS_PER_OCTAVE, HALVES, PAIR};
use llamatron_names::{file_format, fill, words};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{labels, marks, messages, named, names};

use super::cursor::PitchSpan;
use super::roll::Roll;
use super::roll_edits::switches_keys;
use super::{PatternEditor, LINES_AFTER_GRID, LINES_AROUND_ROWS, REFERENCE_OCTAVE};
use crate::music::patterns::{
    self, note_span, partial_cell, scale_half_steps, scale_root, scales_of_pattern, value,
};
use crate::pages::listening::sounding_step;
use crate::pages::pattern::pattern_grid::{
    self as grid, CellKind, Edge, LabelKind, RollCell, RollRow, Rule, RuleKind, CELL_WIDTH,
};
use crate::pages::pattern::rows_view::GridView;
use crate::settings::{named_in, octave_labels};
use crate::ui::app::App;
use crate::ui::drawing::{fit, Style, SPACE};
use crate::ui::page::Drawn;
use crate::ui::text::{cell_width, Text};
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::geometry::Size;
use crate::widgets::grids::roll_grid::{RollGrid, RollPart};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// What the header above a grid shows besides the pattern's own settings: the roll it reads them from, the width it
/// fits, the first step shown and the one after the last, and the cells the view adds to its second line.
struct Header<'a> {
    roll: &'a Roll<'a>,
    width: usize,
    steps: (usize, usize),
    extra: Vec<String>,
}

/// A step on a pitch's row of the roll: the pitch, the step, the cursor's step where the cursor is on the row, and
/// whether the pitch is one the instrument plays.
#[derive(Clone, Copy)]
struct RollStep {
    pitch: i64,
    step: usize,
    cursor_step: Option<usize>,
    in_range: bool,
}

/// The part of the roll on screen: its first and last steps (the last excluded), the steps that start a beat, and the
/// pitch the cursor is on.
struct Window {
    first: usize,
    last: usize,
    beats: Vec<usize>,
    cursor_pitch: i64,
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
    pub(super) fn label_width(&self, app: &App, roll: &Roll<'_>) -> usize {
        let rows_width = self.rows(app).widest_label();
        if roll.pattern.is_drum() {
            return rows_width;
        }
        rows_width.max(roll.widest_row_label() + LABEL_GAP)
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

    /// The two lines above the grid: the pattern's steps, step size, kind and direction, then its time signature and
    /// what the view adds, with the steps shown at the right where not all are.
    fn header_lines(&self, app: &App, header: Header<'_>) -> Vec<Text> {
        let Header {
            roll,
            width,
            steps: (first, last),
            extra,
        } = header;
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
        let step = self.step;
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
            let at = RollStep {
                pitch,
                step: each,
                cursor_step,
                in_range,
            };
            let (edge, cell) = Self::step_shown(roll, &at);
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

    /// The edge before a step on a pitch's row and the step's cell: a note that starts or lasts there, a ghost of a
    /// chord's other notes, or nothing.
    fn step_shown(roll: &Roll<'_>, at: &RollStep) -> (Edge, RollCell) {
        let RollStep {
            pitch,
            step,
            cursor_step,
            in_range,
        } = *at;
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
        let step = self.step;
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
            match Self::note_name(app, roll, scale_name.as_deref(), step) {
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
    fn note_name(app: &App, roll: &Roll<'_>, scale: Option<&str>, step: usize) -> Option<String> {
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
        let glide = false;
        let root = scale_root(setlist, scale);
        let note = Note::new(&root, REFERENCE_OCTAVE, None, None, glide)
            .ok()?
            .half_step(moved)
            .ok()?;
        Some(format!(
            "{}{}",
            note.get_name(),
            note.get_octave_number() - REFERENCE_OCTAVE + octave - offset
        ))
    }

    pub(super) fn roll_body(&self, app: &App, width: usize, height: usize) -> Drawn {
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.cursor_pitch(&roll, &rows);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.get_steps() as usize;
        let (first, last) = self.window_of_steps(count, self.steps_shown(width, label_width));
        let span = PitchSpan {
            rows: &rows,
            pitch,
            room: height.saturating_sub(LINES_AROUND_ROWS).max(1),
        };
        let pitches = self.roll.pitches_shown(&roll, &span);
        let beats = self.beats(app, &roll);
        let boxed_beside = |pitches: &[i64]| pitches.contains(&pitch).then_some(self.step);
        let header = Header {
            roll: &roll,
            width,
            steps: (first, last),
            extra: self.roll_extra(app, &roll),
        };
        let mut lines = self.header_lines(app, header);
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
            lines: Self::with_description(
                lines,
                &self.describe(app, &roll),
                Size { width, height },
            ),
            map: map.below(above),
        }
    }

    /// The header and grid lines with the description after them, set apart by a blank line where there's room.
    fn with_description(mut lines: Vec<Text>, said: &str, room: Size) -> Vec<Text> {
        let fitted = fit(said, room.width.saturating_sub(1));
        let description = Text::styled(&format!("{SPACE}{fitted}"), Style::BOLD);
        if lines.len() + LINES_AFTER_GRID <= room.height {
            lines.push(Text::default());
        }
        lines.push(description);
        lines
    }

    pub(super) fn rows_body(&self, app: &App, width: usize, height: usize) -> Drawn {
        let roll = Roll::of(app, &self.name);
        let rows = self.rows(app);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.get_steps() as usize;
        let (first, last) = self.window_of_steps(count, self.steps_shown(width, label_width));
        let (_, cursor) = self.row_cursor(&rows);
        let shown = rows.shown_from(height, self.rows.first_row);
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
        let header = Header {
            roll: &roll,
            width,
            steps: (first, last),
            extra,
        };
        let mut lines = self.header_lines(app, header);
        let beats = self.beats(app, &roll);
        let label_width = self.label_width(app, &roll).max(rows.widest_label());
        let sounding = sounding_step(app, &self.name);
        let view = GridView {
            span: grid::StepSpan {
                first,
                last,
                beats: &beats,
            },
            step: self.step,
            label_width,
            sounding,
        };
        let grid = rows.grid(&shown, &cursor, &view);
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(width, &mut map));
        Drawn {
            lines: Self::with_description(
                lines,
                &self.describe(app, &roll),
                Size { width, height },
            ),
            map: map.below(above),
        }
    }
}
