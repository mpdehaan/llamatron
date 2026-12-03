// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scene View's drawing of its roll: the window's lines, the line of tracks in their colors, the chords heard, and
//! each column of the roll with its keys' labels.

use llamatron_names::characters::{DECIMAL_RADIX, SPACE};
use llamatron_names::units::{HALF_STEPS_PER_OCTAVE, PAIR};
use llamatron_names::{fill, style_names};
use llamatron_strings::texts::visualizers;
use llamatron_strings::{marks, named};

use super::sidebar::{cut_text, track_label};
use super::{
    row_of, sixteenth, InsetDrawn, RollRoom, SceneRollCell, SceneRollRow, SceneView, CAPTION_STYLE,
    COOL_COLORS, COUNT_COLOR, CURSOR_STYLE, LABEL_COLOR, LABEL_COLUMNS, LINE_COLOR,
    MANY_TRACKS_MARK, NOTE_CHARACTER, NOTE_LABEL_COLOR, NOTE_LABEL_COLUMN, OVERLAP_CHARACTER,
    PLAYED_COLOR, READING_CHARACTER, SIDEBAR_COLUMNS, WARM_COLORS, WRITTEN_COLOR,
};
use crate::document::settings::shown_octave;
use crate::music::chord_text::ChordScale;
use crate::music::heard_chords::{beat_chords, SoundingNote};
use crate::music::scene_notes::{chord_scale, effective_values, Effective, SceneNote, SceneNotes};
use crate::page_core::app::App;
use crate::screen::drawing::{fit, BoxCharacters, Style as Styles, DASHED_BAR, LINE_CHARACTER};
use crate::screen::style::Style;
use crate::screen::text::{cell_width, Text};
use crate::widgets::geometry::Size;
use crate::widgets::grids::scene_roll::{DrawnColumn, Fill, RollLine, SceneRoll};
use crate::widgets::map::Map;
use crate::widgets::panels::inset_window::{cut_line, InsetWindow};
use crate::widgets::Widget;

/// The style that draws a color, on a background color or the terminal's own.
pub(super) fn color_style(color: (u8, u8, u8), background: Option<(u8, u8, u8)>) -> Style {
    let mut written = Style::rgb(color);
    if let Some(background) = background {
        written = Style::words_of(&[&written, style_names::ON, &Style::rgb(background)]);
    }
    Style::parse(&written)
}

/// Each track's color by its place: the drum tracks warm and the others cool, in order, a group that needs more taking
/// the other group's that are left, and past every color going round.
fn colored(drums: &[usize], others: &[usize]) -> Vec<(usize, (u8, u8, u8))> {
    let every: Vec<(u8, u8, u8)> = COOL_COLORS
        .iter()
        .chain(WARM_COLORS.iter())
        .copied()
        .collect();
    let mut warm: Vec<(u8, u8, u8)> = WARM_COLORS.to_vec();
    let mut cool: Vec<(u8, u8, u8)> = COOL_COLORS.to_vec();
    let mut colors = Vec::new();
    for (places, drum) in [(others, false), (drums, true)] {
        for (count, place) in places.iter().enumerate() {
            let (own, other) = if drum {
                (&mut warm, &mut cool)
            } else {
                (&mut cool, &mut warm)
            };
            let pool = if own.is_empty() { other } else { own };
            let color = if pool.is_empty() {
                every[count % every.len()]
            } else {
                pool.remove(0)
            };
            colors.push((*place, color));
        }
    }
    colors
}

/// A cell where no note sounds: the line of each C, a bar's line, or blank.
fn ruled_cell(key: SceneRollRow, column: i64, bar_columns: i64) -> (char, Option<Style>) {
    if matches!(key, SceneRollRow::Key(pitch) if pitch % HALF_STEPS_PER_OCTAVE == 0) {
        return (LINE_CHARACTER, Some(color_style(LINE_COLOR, None)));
    }
    if column % bar_columns == 0 {
        return (DASHED_BAR, Some(color_style(LINE_COLOR, None)));
    }
    (SPACE, None)
}

/// The width the roll and the chords take beside the sidebar.
pub(super) fn body_width(width: usize) -> usize {
    width
        .saturating_sub(SIDEBAR_COLUMNS + 1)
        .max(LABEL_COLUMNS + 1)
}

impl SceneView {
    /// The window's band color, which says which view shows.
    fn border_color(&self) -> (u8, u8, u8) {
        if self.written {
            WRITTEN_COLOR
        } else {
            PLAYED_COLOR
        }
    }

    /// A track's color, each track keeping its color from scene to scene, unless the song has more tracks than there are
    /// colors, when only the tracks that play in the scene take them.
    pub(super) fn track_color(&self, app: &App, place: usize) -> (u8, u8, u8) {
        let song = app.document.song();
        let tracks = song.tracks();
        let every = COOL_COLORS.len() + WARM_COLORS.len();
        let mut places: Vec<usize> = (0..tracks.len()).collect();
        if tracks.len() > every {
            let scene = &song.scenes()[self.index];
            places.retain(|each| scene.clip_slot(&tracks[*each].0).is_some());
        }
        let drums: Vec<usize> = places
            .iter()
            .copied()
            .filter(|each| tracks[*each].1.is_drum())
            .collect();
        let others: Vec<usize> = places
            .iter()
            .copied()
            .filter(|each| !drums.contains(each))
            .collect();
        let colors = colored(&drums, &others);
        let fallback: Vec<(u8, u8, u8)> = COOL_COLORS
            .iter()
            .chain(WARM_COLORS.iter())
            .copied()
            .collect();
        colors
            .iter()
            .find(|(found, _)| *found == place)
            .map_or(fallback[place % every], |(_, color)| *color)
    }

    /// The line that says which view shows.
    fn caption(&self) -> &'static str {
        if self.written {
            marks::MSG_SCENE_VIEW_WRITTEN
        } else {
            marks::MSG_SCENE_VIEW_PLAYED
        }
    }

    /// The window's lines: the caption, the effective values and the legend across, then the chords and the roll beside
    /// the sidebar, then the line under the cursor.
    fn lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let mut lines = vec![Text::styled(
            &cut_text(&format!("{:<width$}", self.caption()), width),
            CAPTION_STYLE,
        )];
        let notes = match self.notes(app) {
            Ok(notes) => notes,
            Err(problem) => {
                let said = named(
                    marks::MSG_SCENE_VIEW_CANT_SHOW,
                    &[(fill::PROBLEM, problem.as_str().into())],
                );
                lines.push(Text::plain(&cut_text(&said, width)));
                return lines;
            }
        };
        let song = app.document.song();
        let Some(effective) = effective_values(song, self.index) else {
            return lines;
        };
        let signature = song.time_signature();
        let shown_signature = named(
            marks::MSG_SCENE_VIEW_SIGNATURE,
            &[
                (fill::BEATS, signature.beats().into()),
                (fill::UNIT, signature.unit().into()),
            ],
        );
        let values = named(
            marks::MSG_SCENE_VIEW_EFFECTIVE,
            &[
                (fill::TEMPO, effective.tempo.as_str().into()),
                (fill::TEMPO_SOURCE, effective.tempo_source.into()),
                (fill::SIGNATURE, shown_signature.as_str().into()),
                (
                    fill::SCALE,
                    effective.scale.clone().unwrap_or_default().as_str().into(),
                ),
                (fill::SCALE_SOURCE, effective.scale_source.into()),
                (fill::GROOVE, effective.groove.as_str().into()),
                (fill::GROOVE_SOURCE, effective.groove_source.into()),
            ],
        );
        lines.push(Text::styled(&cut_text(&values, width), Styles::DIM));
        let unpadded = false;
        let legend = self.legend(app, &notes, &effective);
        lines.push(cut_line(&legend, width, unpadded));
        let body_width = body_width(width);
        let room = self.roll_room(Size { width, height });
        let scale = effective
            .scale
            .as_deref()
            .and_then(|name| chord_scale(app.document.setlist(), name));
        let mut body = self.chord_lines(&notes, scale.as_ref(), room.columns);
        body.extend(self.roll_lines(app, &notes, room));
        let sidebar = self.sidebar(app, body.len());
        let pad = true;
        for (line, side) in body.iter_mut().zip(sidebar) {
            let mut joined = cut_line(line, body_width, pad);
            joined.append(BoxCharacters::BAR, Styles::DIM);
            joined.append_text(&side);
            *line = joined;
        }
        lines.extend(body);
        lines.push(Text::plain(&cut_text(
            &self.under_cursor(app, &notes),
            width,
        )));
        lines
    }

    /// The legend: each track that plays in the scene in its color with its number, a clip's own scale after it, and the
    /// mark of the clips that read the draws.
    fn legend(&self, app: &App, notes: &SceneNotes, effective: &Effective) -> Text {
        let mut text = Text::default();
        let mut tracks: Vec<usize> = notes.notes.iter().map(|note| note.track).collect();
        tracks.sort_unstable();
        tracks.dedup();
        for track in tracks {
            let name = &notes.names[track];
            let mut entry = format!(
                "{}{}",
                marks::MSG_SCENE_VIEW_LEGEND_MARK,
                track_label(name, track)
            );
            if let Some((_, scale)) = effective
                .clip_scales
                .iter()
                .find(|(found, _)| found == name)
            {
                entry.push_str(&named(
                    marks::MSG_SCENE_VIEW_CLIP_SCALE,
                    &[(fill::SCALE, scale.as_str().into())],
                ));
            }
            text.append_style(&entry, color_style(self.track_color(app, track), None));
            text.append(marks::MSG_SCENE_VIEW_LEGEND_GAP, Styles::PLAIN);
        }
        if !notes.tracks_reading_draws.is_empty() {
            text.append(marks::MSG_SCENE_VIEW_REGISTERS, Styles::DIM);
        }
        text
    }

    /// Where a sixteenth's column is drawn among the roll's cells.
    fn x_of(&self, column: i64) -> i64 {
        (column - self.left) * self.zoom as i64
    }

    /// The chord heard on each beat and its numeral, each written at its beat's column where it differs from the beat's
    /// before and there is room.
    fn chord_lines(
        &self,
        notes: &SceneNotes,
        scale: Option<&ChordScale>,
        sixteenths: i64,
    ) -> Vec<Text> {
        let cells = sixteenths as usize * self.zoom;
        let mut names = vec![SPACE; cells];
        let mut numerals = vec![SPACE; cells];
        let heard: Vec<SoundingNote> = notes
            .notes
            .iter()
            .map(|note| SoundingNote {
                start: note.start,
                end: note.end,
                pitch: note.pitch,
                drum: note.drum,
            })
            .collect();
        let mut last: Option<String> = None;
        let mut free: i64 = 0;
        for chord in beat_chords(&heard, notes.length, notes.beat, scale) {
            let x = self.x_of(sixteenth(chord.start));
            let same = last.as_deref() == Some(chord.name.as_str());
            last = Some(chord.name.clone());
            if same || x < 0 || x >= cells as i64 || x < free {
                continue;
            }
            free = x + cell_width(&chord.name).max(cell_width(&chord.numeral)) as i64 + 1;
            for (place, character) in chord.name.chars().enumerate() {
                if let Some(cell) = names.get_mut(x as usize + place) {
                    *cell = character;
                }
            }
            for (place, character) in chord.numeral.chars().enumerate() {
                if let Some(cell) = numerals.get_mut(x as usize + place) {
                    *cell = character;
                }
            }
        }
        let names: String = names.into_iter().collect();
        let numerals: String = numerals.into_iter().collect();
        vec![
            Text::plain(&format!(
                "{:<LABEL_COLUMNS$}{names}",
                marks::MSG_SCENE_VIEW_CHORD_LABEL
            )),
            Text::styled(
                &format!(
                    "{:<LABEL_COLUMNS$}{numerals}",
                    marks::MSG_SCENE_VIEW_NUMERAL_LABEL
                ),
                Styles::DIM,
            ),
        ]
    }

    /// The roll's rows that show: the labels, then each sixteenth's cells, the cursor's cells reversed.
    fn roll_lines(&self, app: &App, notes: &SceneNotes, room: RollRoom) -> Vec<Text> {
        let rows = self.rows(app);
        let lanes = self.lanes(app);
        let keys = &rows[..rows.len() - lanes.len()];
        let top = self.top;
        let key_rows = room.rows.saturating_sub(lanes.len()).max(1);
        let mut shown: Vec<SceneRollRow> = keys.iter().skip(top).take(key_rows).copied().collect();
        shown.extend(lanes.iter().copied());
        let first = self.left;
        let played: Vec<i64> = notes
            .notes
            .iter()
            .filter(|note| !note.drum)
            .map(|note| note.pitch)
            .collect();
        let bar_columns = sixteenth(notes.bar).max(1);
        let cursor_row = rows.get(self.row).copied();
        let mut lines = Vec::new();
        for key in &shown {
            let mut columns = Vec::new();
            for column in first..first + room.columns {
                let place = SceneRollCell {
                    key: *key,
                    column,
                    bar_columns,
                    on_cursor_row: Some(*key) == cursor_row,
                };
                columns.push(self.drawn_column(app, notes, place));
            }
            let label = self.row_label(app, *key, &played);
            lines.push(RollLine { label, columns });
        }
        let cursor_line = shown.iter().position(|key| Some(*key) == cursor_row);
        let cursor_column = usize::try_from(self.column - first).ok();
        let roll = SceneRoll {
            lines,
            zoom: self.zoom,
            cursor: cursor_line.zip(cursor_column),
        };
        roll.draw(room.columns as usize * self.zoom, &mut Map::default())
    }

    /// What one column of a row shows: the notes sounding there or the row's ruled lines, the cursor's cell reversed.
    fn drawn_column(&self, app: &App, notes: &SceneNotes, place: SceneRollCell) -> DrawnColumn {
        let SceneRollCell {
            key,
            column,
            bar_columns,
            on_cursor_row,
        } = place;
        let found: Vec<(&SceneNote, bool)> = notes
            .notes
            .iter()
            .filter(|note| row_of(note) == key)
            .filter_map(|note| {
                let start = sixteenth(note.start);
                let end = sixteenth(note.end).max(start + 1);
                (start <= column && column < end).then_some((note, column == end - 1))
            })
            .collect();
        let (character, mut style) = self
            .notes_cell(app, &found)
            .unwrap_or_else(|| ruled_cell(key, column, bar_columns));
        if on_cursor_row && column == self.column {
            style = Some(match style {
                None => Style::parse(CURSOR_STYLE),
                Some(held) => held.and(&Style::parse(CURSOR_STYLE)),
            });
        }
        let ends = !found.is_empty() && found.iter().all(|(_, last)| *last);
        let mut tracks: Vec<usize> = found.iter().map(|(note, _)| note.track).collect();
        tracks.sort_unstable();
        tracks.dedup();
        // A bar's line, where no note sounds, stands in the column's first cell alone.
        let fill = if found.is_empty() && character == DASHED_BAR {
            Fill::First
        } else {
            Fill::Every
        };
        DrawnColumn {
            character,
            style,
            ends,
            shared: tracks.len() > 1,
            fill,
        }
    }

    /// A row's label: its octave's name along a C and the key's own name where a note plays it, or its lane's name.
    fn row_label(&self, app: &App, key: SceneRollRow, played: &[i64]) -> Text {
        let label = color_style(LABEL_COLOR, None);
        let pitch = match key {
            SceneRollRow::Lane(lane) => {
                let name: String = visualizers::MSG_PIANO_ROLL_DRUM_LANES[lane]
                    .chars()
                    .take(LABEL_COLUMNS - 1)
                    .collect();
                return Text::with_style(&fit(&name, LABEL_COLUMNS), label);
            }
            SceneRollRow::Key(pitch) => pitch,
        };
        let mut cells: Vec<(char, Option<Style>)> = vec![(SPACE, None); LABEL_COLUMNS];
        if pitch % HALF_STEPS_PER_OCTAVE == 0 {
            let octave = shown_octave(app.document.setlist(), pitch / HALF_STEPS_PER_OCTAVE);
            let shown = named(
                visualizers::MSG_PIANO_ROLL_OCTAVE_LABEL,
                &[(fill::OCTAVE, octave.into())],
            );
            for (place, character) in shown.chars().take(NOTE_LABEL_COLUMN).enumerate() {
                cells[place] = (character, Some(label.clone()));
            }
        }
        if played.contains(&pitch) {
            let name_style = color_style(NOTE_LABEL_COLOR, None);
            for (place, character) in self
                .note_name(app, pitch)
                .chars()
                .take(LABEL_COLUMNS - NOTE_LABEL_COLUMN)
                .enumerate()
            {
                cells[NOTE_LABEL_COLUMN + place] = (character, Some(name_style.clone()));
            }
        }
        let mut line = Text::default();
        for (character, style) in cells {
            match style {
                Some(style) => line.append_style(&character.to_string(), style),
                None => line.append(&character.to_string(), Styles::PLAIN),
            };
        }
        line
    }

    /// A cell's character and style: its note's; for tracks at once the first's color behind the second's bold X, or for
    /// more the count in black; a line along a C, a mark at a bar, or a blank.
    /// Draw a row's column a cell for each step of zoom: a note's end left blank, a beat's mark once, and notes of more
    /// than one track marked in the middle alone.
    /// A cell where notes sound: one track's note in its color, shaded where it is being read; two tracks' overlap; or
    /// a count of three tracks or more. None where no note sounds.
    fn notes_cell(&self, app: &App, found: &[(&SceneNote, bool)]) -> Option<(char, Option<Style>)> {
        let (note, _) = found.first()?;
        let mut tracks: Vec<usize> = found.iter().map(|(note, _)| note.track).collect();
        tracks.sort_unstable();
        tracks.dedup();
        if tracks.len() > 1 {
            let background = self.track_color(app, tracks[0]);
            let bold = Style::parse(style_names::BOLD);
            if tracks.len() == PAIR {
                let style =
                    color_style(self.track_color(app, tracks[1]), Some(background)).and(&bold);
                return Some((OVERLAP_CHARACTER, Some(style)));
            }
            let count =
                char::from_digit(tracks.len() as u32, DECIMAL_RADIX).unwrap_or(MANY_TRACKS_MARK);
            let style = color_style(COUNT_COLOR, Some(background)).and(&bold);
            return Some((count, Some(style)));
        }
        let character = if note.marked {
            READING_CHARACTER
        } else {
            NOTE_CHARACTER
        };
        let style = color_style(self.track_color(app, note.track), None);
        Some((character, Some(style)))
    }

    /// The screen with Scene View's Inset Window laid over it: a white outline, a band of color with the closing key's
    /// name in its bottom corner, and within it, one cell in, the title in reverse video and the view's lines.
    pub fn drawn_over(&self, app: &App, screen: Vec<Text>, inset: &InsetDrawn<'_>) -> Vec<Text> {
        let window = InsetWindow {
            size: inset.size,
            title: inset.title,
            closing: inset.closing,
            band: self.border_color(),
        };
        let Some(view) = window.own_inner_size() else {
            return screen;
        };
        let held = self.lines(app, view.width, view.height);
        window.drawn_over(screen, held)
    }
}
