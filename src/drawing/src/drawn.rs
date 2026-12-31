// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a drawing is made of, for every front end: its text a character a cell, the role each run of text plays, and
//! the lines, boxes and paths drawn over it, placed in dots.

use llamatron_math::constants::units::PAIR;
use llamatron_strings::text::marks::MSG_BLOCKED_CELL;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::clip_picture::PictureBox;
use crate::style::Style;
use crate::text::Text;
use crate::theme::style_of;
use crate::{Styles, SPACE};

/// What a thing a drawing shows is, for text and primitives alike, never how it looks: each front end gives each role
/// its look in one place.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    Label,
    Chosen,
    Value,
    Heading,
    /// Text drawn dim, such as a slot's "(none)" or a grid's rules.
    Remark,
    Key,
    Edge,
    DimEdge,
    ChosenEdge,
    ValueError,
    /// The drawing's own cursor, shown while the page's cursor is in the drawing.
    Cursor,
    /// The glass left clear just inside the cursor's frame, so that the frame is seen on a note longer than its cell.
    CursorGap,
    /// The name of the cursor's row and the number of its step, lit.
    CursorLabel,
    /// A key of a keyboard, and one of those chosen on it.
    PianoKey,
    ChosenPianoKey,
    /// The name of a scale's root under a keyboard.
    RootName,
    Sounding,
    Stock,
    GridFrame,
    GridLine,
    /// A cell that can hold no value there.
    Blocked,
    /// A note of the piano roll, as long as it sounds, or a kit's hit.
    Note,
    /// One of a chord's other notes.
    ChordNote,
    /// A note whose chord's root is moved or left out.
    HollowNote,
    /// Text standing on a note, such as its accidental.
    OnNote,
    /// The bar at a note's right edge, shown while the pointer is over the area a drag changes its length from.
    DragHandle,
    /// The line between two steps where neither a beat nor a bar starts.
    StepLine,
    /// The line at the left of a step that starts a beat.
    BeatLine,
    /// The line at the left of a step that starts a group of beats.
    GroupLine,
    /// The line at the left of a step that starts a bar, and at the right of a bar's last step.
    BarLine,
    /// The line under the lowest pitch of an octave.
    OctaveBoundary,
    /// The line under a pitch's row, where no octave's boundary stands.
    PitchLine,
    /// A row of a drum voice's piano roll outside the octave its drum is played in.
    OutsideRow,
    /// A step's cell on a row whose pitch is a note of the chord that sounds under the pattern there.
    ChordCell,
    /// The name of a chord in the row over a roll's steps, or over a keyboard with its notes.
    ChordName,
    /// The number of a step that starts a beat, over a grid's steps.
    BeatNumber,
    /// The other text over a grid's steps: the other steps' numbers, a bar's number, a chord's notes, and the chords'
    /// names over a whole pattern drawn small.
    OverSteps,
    /// A note of another pattern compared with the one drawn, behind its notes.
    NoteBehind,
    /// The part of a small map that is on screen, the part that is not, and a line across the map.
    PartOnScreen,
    OffScreen,
    MapLine,
    /// A gauge's bar, rising from its zero line or falling below it.
    Gauge,
    /// The line from the end of a note to the start of the one it glides into.
    Glide,
    /// A sign in a circle at a corner of a note's bar, for one of the note's settings.
    CornerMark,
    /// The notes of a track of a scene and its name, in the track's color.
    TrackNote,
    TrackName,
    /// Where more tracks of a scene play one note than can be told apart in its row.
    ManyTracks,
    /// The row of a pitch that a black key plays.
    BlackKeyRow,
}

/// Which of the colors of a scene's tracks one has: whether it is of those of the melodic tracks or of the drum
/// tracks, and its number among them, from 0.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TrackColor {
    pub sound: TrackSound,
    pub number: u32,
}

#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackSound {
    Melodic,
    Drum,
}

/// Which side of the dot it is at a name is on.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameSide {
    Left,
    Right,
}

/// The dots a character cell holds across and down, the grid primitives are placed on.
pub const DOTS_ACROSS: u32 = 4;
pub const DOTS_DOWN: u32 = 8;
/// The parts of a dot, across and down, that the notes of a scene's tracks are placed in, so that several of them share
/// a row a few dots high and a short note is as short as it sounds.
pub const PARTS_OF_A_DOT: u32 = 16;

/// What every line of a drawing is, which each front end gives its height: a line of text; a row notes stand on as
/// bars, such as the piano roll's, taller than a line of text to the shape of a note a step long (3316 A); or a line of
/// the row a setting is edited as, such as a groove's cells, in type as large as a setting's value.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Text,
    NoteRow,
    EditedRow,
}

/// A drawing: its lines, each character one cell, and what kind of line each is; the role each run of text plays; the
/// cells whose values are centered across them, such as a grid's steps; the primitives drawn with the text; where the
/// line of the moment playing can be, in a drawing of steps that shows one, and in the whole pattern drawn small over
/// it, where it is; and the map of its rows, in a drawing whose rows scroll by themselves.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub lines: Vec<String>,
    pub line_kind: LineKind,
    pub runs: Vec<RoleRun>,
    pub centered: Vec<CellSpan>,
    pub primitives: Vec<Primitive>,
    pub play_head: Option<PlayHeadSpan>,
    pub overview_play_head: Option<PlayHeadSpan>,
    pub rows_map: Option<RowsMap>,
}

/// The map of all the rows a drawing can scroll to, beside those it shows: the first on screen, counted from 0, how many
/// are on screen and how many there are; the dots down the rows on screen are drawn between, which the map is as tall as;
/// the dot across the map starts at and its width; its shapes, in dots of its own, every row as tall as a line of the
/// drawing; and the names beside it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RowsMap {
    pub first: u32,
    pub shown: u32,
    pub count: u32,
    pub top: u32,
    pub bottom: u32,
    pub left: u32,
    pub width: u32,
    pub shapes: Vec<Primitive>,
    pub names: Vec<RowName>,
}

/// A name beside the map of a drawing's rows, over the line under a row, counted from 0.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RowName {
    pub row: u32,
    pub name: String,
}

/// Where the line of the moment playing can be, in dots: the steps drawn, from the first to before the last; the dot
/// where the first step's time starts and the width of all of them; and the dots the line runs down between.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PlayHeadSpan {
    pub first_step: u32,
    pub last_step: u32,
    pub left: u32,
    pub width: u32,
    pub top: u32,
    pub bottom: u32,
}

impl PlayHeadSpan {
    /// The dot across where the line stands a fraction of the way across a step, from its left, a part of a dot
    /// carried so that the line moves smoothly between dots; none for a step off screen.
    pub fn dot(&self, step: u32, fraction: f64) -> Option<f64> {
        if !(self.first_step..self.last_step).contains(&step) {
            return None;
        }
        let steps = f64::from(step - self.first_step) + fraction.clamp(0.0, 1.0);
        let all = f64::from(self.last_step - self.first_step);
        Some(f64::from(self.left) + steps * f64::from(self.width) / all)
    }
}

/// Cells of one line of a drawing, from a column, counted from 0, for a width, and the role they play.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RoleRun {
    pub line: u32,
    pub column: u32,
    pub width: u32,
    pub role: Role,
}

/// Cells of one line of a drawing, from a column, counted from 0, for a width.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CellSpan {
    pub line: u32,
    pub column: u32,
    pub width: u32,
}

/// The slanted lines, solid or dashed, that cut a note's bar into even parts, from the bar's left over a width in dots.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BarCuts {
    pub count: u32,
    pub width: u32,
    pub is_dashed: bool,
}

/// How a note's bar is drawn: how dark it is, from 0, the glass, to 100, the ink; whether it is filled with dots; and
/// its cuts.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BarLook {
    pub darkness: u32,
    pub is_dotted: bool,
    pub cuts: BarCuts,
}

/// The sign in a circle at a corner of a note's bar, by the setting it stands for.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerSign {
    Accent,
    Keyswitch,
    Draw,
}

/// A line, a box or a path drawn over a drawing's text, in dots, with the role it plays.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind")]
pub enum Primitive {
    Line {
        from: Dot,
        to: Dot,
        role: Role,
    },
    Box {
        area: DotArea,
        role: Role,
    },
    Path {
        points: Vec<Dot>,
        role: Role,
    },
    /// A drag handle: the area the pointer starts a drag from, drawn as nothing.
    Handle {
        area: DotArea,
    },
    /// Notes drawn small in an area, each a box at a share of its width and its height, as in a clip's picture.
    Notes {
        area: DotArea,
        boxes: Vec<PictureBox>,
        role: Role,
    },
    /// A note's bar, or a hit's.
    Bar {
        area: DotArea,
        look: BarLook,
        role: Role,
    },
    /// A smooth curve from a dot to a dot, leaving the first toward its first control and reaching the last from its
    /// second.
    Curve {
        from: Dot,
        controls: [Dot; PAIR],
        to: Dot,
        role: Role,
    },
    /// A sign in a circle, as large as fits an area.
    Corner {
        area: DotArea,
        sign: CornerSign,
    },
    /// Notes of a scene's track in an area, each a box in parts of a dot from the area's left and top.
    TrackNotes {
        area: DotArea,
        boxes: Vec<PictureBox>,
        color: TrackColor,
    },
    /// The parts of notes in an area that too many tracks play to be told apart, each a box in parts of a dot from the
    /// area's left and top.
    ManyTracks {
        area: DotArea,
        boxes: Vec<PictureBox>,
    },
    /// A name on one line of text at a side of a dot, the middle of the line at the dot; in a track's color where it is
    /// a track's.
    Name {
        at: Dot,
        side: NameSide,
        text: String,
        role: Role,
        color: Option<TrackColor>,
    },
}

impl Primitive {
    pub fn role(&self) -> Role {
        match self {
            Primitive::Line { role, .. }
            | Primitive::Box { role, .. }
            | Primitive::Path { role, .. }
            | Primitive::Notes { role, .. }
            | Primitive::Bar { role, .. }
            | Primitive::Curve { role, .. }
            | Primitive::Name { role, .. } => *role,
            Primitive::Handle { .. } => Role::DragHandle,
            Primitive::Corner { .. } => Role::CornerMark,
            Primitive::TrackNotes { .. } => Role::TrackNote,
            Primitive::ManyTracks { .. } => Role::ManyTracks,
        }
    }

    /// The area of a box or of a note's bar; none of another primitive.
    pub fn filled_area(&self) -> Option<DotArea> {
        match self {
            Primitive::Box { area, .. } | Primitive::Bar { area, .. } => Some(*area),
            _ => None,
        }
    }

    /// The rightmost dot across that the primitive gives its drawing room for: a curve or a sign may reach past the
    /// drawing's side.
    fn right_dot(&self) -> u32 {
        match self {
            Primitive::Line { from, to, .. } => from.x.max(to.x),
            Primitive::Path { points, .. } => points.iter().map(|dot| dot.x).max().unwrap_or(0),
            Primitive::Handle { area }
            | Primitive::Notes { area, .. }
            | Primitive::TrackNotes { area, .. }
            | Primitive::ManyTracks { area, .. } => area.left + area.width,
            _ => self.filled_area().map_or(0, |area| area.left + area.width),
        }
    }
}

impl Drawing {
    /// Each line widened with blanks to the last column a primitive reaches, so that the text, which leaves blanks
    /// off its lines' ends, spans every shape and every cell under one.
    pub fn widen_to_shapes(&mut self) {
        let Some(right) = self.primitives.iter().map(Primitive::right_dot).max() else { return };
        self.widen_to((right / DOTS_ACROSS + 1) as usize);
    }

    /// Each line widened with blanks to a number of columns.
    pub fn widen_to(&mut self, columns: usize) {
        for line in &mut self.lines {
            let short = columns.saturating_sub(line.chars().count());
            line.push_str(&SPACE.repeat(short));
        }
    }

    /// The lines of a role, each from its first dot to its last.
    #[cfg(test)]
    pub(crate) fn lines_of(&self, wanted: Role) -> Vec<(Dot, Dot)> {
        let lines = self.primitives.iter().filter_map(|primitive| match primitive {
            Primitive::Line { from, to, role } if *role == wanted => Some((*from, *to)),
            _ => None,
        });
        lines.collect()
    }

    /// The boxes and the notes' bars of a role, as areas.
    #[cfg(test)]
    pub(crate) fn boxes_of(&self, wanted: Role) -> Vec<DotArea> {
        let of_role = self.primitives.iter().filter(|primitive| primitive.role() == wanted);
        of_role.filter_map(Primitive::filled_area).collect()
    }
}

/// A dot, counted across and down from the drawing's top left.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Dot {
    pub x: u32,
    pub y: u32,
}

/// An area of dots: its left and top dots, its width and height.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DotArea {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

impl Drawing {
    /// Drawn lines as the glass shows them, a character a cell, each line's trailing blanks left out but those its
    /// cursor covers or fills; the cells drawn reversed, the drawing's cursor; those drawn in the read head's color,
    /// playing; a cell the drawing marks blocked, its mark left out, blocked; and text drawn dim, a remark. Each line is
    /// a line of text.
    pub fn from_lines(lines: &[Text]) -> Drawing {
        let mut drawing = Drawing {
            lines: Vec::new(),
            line_kind: LineKind::Text,
            runs: Vec::new(),
            centered: Vec::new(),
            primitives: Vec::new(),
            play_head: None,
            overview_play_head: None,
            rows_map: None,
        };
        for (line, text) in (0..).zip(lines) {
            drawing.push_line(line, text);
        }
        drawing
    }

    /// The runs of text playing a role.
    pub fn runs_of(&self, role: Role) -> impl Iterator<Item = &RoleRun> {
        self.runs.iter().filter(move |run| run.role == role)
    }

    /// Whether the drawing draws its own cursor, as a run of text or as an outline.
    pub fn has_cursor(&self) -> bool {
        self.runs_of(Role::Cursor).next().is_some()
            || self.primitives.iter().any(|primitive| primitive.role() == Role::Cursor)
    }

    /// A line added at the foot, with the roles of its runs and the cells its values are centered across.
    fn push_line(&mut self, line: u32, text: &Text) {
        let cells = text.cells().iter().map(|(start, end)| CellSpan {
            line,
            column: *start as u32,
            width: (end - start) as u32,
        });
        self.centered.extend(cells);
        let mut column = 0;
        let mut shown = String::new();
        for segment in text.segments() {
            let width = segment.text.chars().count() as u32;
            let is_blocked = is_blocked_mark(&segment.style, &segment.text);
            let role = role_of(&segment.style, &segment.text, is_blocked);
            self.runs.extend(role.map(|role| RoleRun { line, column, width, role }));
            let drawn = if is_blocked { SPACE.repeat(width as usize) } else { segment.text };
            shown.push_str(&drawn);
            column += width;
        }
        let filled = self.runs_of(Role::Cursor).chain(self.runs_of(Role::Blocked));
        let filled_end = filled
            .filter(|run| run.line == line)
            .map(|run| (run.column + run.width) as usize)
            .max()
            .unwrap_or(0);
        let kept = shown.trim_end().chars().count().max(filled_end);
        self.lines.push(shown.chars().take(kept).collect());
    }
}

/// Whether a run of text is a blocked cell's mark, drawn reversed under the cursor or dim, which the glass shows as the
/// cell filled rather than as the mark.
fn is_blocked_mark(style: &Style, text: &str) -> bool {
    (style.is_on(Styles::REVERSE) || *style == Style::parse(Styles::DIM))
        && text.trim() == MSG_BLOCKED_CELL
}

/// The roles whose text is drawn in a style of their own.
const STYLED_ROLES: [Role; 5] =
    [Role::ChordName, Role::RootName, Role::BeatNumber, Role::OverSteps, Role::Label];

/// The role a run of text drawn in a style plays: reversed, the cursor; a blocked cell's mark, blocked;
/// in a style of one role's own, that role; dim and not blank, a remark; else none.
fn role_of(style: &Style, text: &str, is_blocked: bool) -> Option<Role> {
    let dim = Style::parse(Styles::DIM);
    let is_styled_as = |role: &Role| *style == Style::parse(style_of(*role));
    if style.is_on(Styles::REVERSE) {
        Some(Role::Cursor)
    } else if is_blocked {
        Some(Role::Blocked)
    } else if let Some(role) = STYLED_ROLES.into_iter().find(is_styled_as) {
        Some(role)
    } else {
        (*style == dim && !text.trim().is_empty()).then_some(Role::Remark)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LABEL: &str = "vel ";

    /// A line of a label followed by a run of text in a style.
    fn drawn_line(text: &str, style: &str) -> Drawing {
        let mut line = Text::plain(LABEL);
        line.append(text, style);
        Drawing::from_lines(&[line])
    }

    fn roles(drawing: &Drawing) -> Vec<Role> {
        drawing.runs.iter().map(|run| run.role).collect()
    }

    #[test]
    fn a_dim_blocked_mark_is_a_blocked_cell_drawn_blank() {
        let drawing = drawn_line(MSG_BLOCKED_CELL, Styles::DIM);
        assert_eq!(roles(&drawing), [Role::Blocked]);
        assert_eq!(drawing.lines, [format!("{LABEL}{}", SPACE.repeat(MSG_BLOCKED_CELL.len()))]);
    }

    #[test]
    fn a_blocked_mark_under_the_cursor_is_the_cursor_drawn_blank() {
        let drawing = drawn_line(MSG_BLOCKED_CELL, Styles::REVERSE);
        assert_eq!(roles(&drawing), [Role::Cursor]);
        let run = drawing.runs[0];
        assert_eq!((run.column, run.width), (LABEL.len() as u32, MSG_BLOCKED_CELL.len() as u32));
        assert_eq!(drawing.lines, [format!("{LABEL}{}", SPACE.repeat(MSG_BLOCKED_CELL.len()))]);
    }

    #[test]
    fn a_value_appended_as_a_cell_names_the_cells_span_for_the_front_end_to_center_it_across() {
        let (value, width) = (96, 5);
        let value = value.to_string();
        let mut line = Text::plain(LABEL);
        line.append_cell(&value, width, Styles::PLAIN);
        let drawing = Drawing::from_lines(&[Text::plain(LABEL), line]);
        let span = CellSpan { line: 1, column: LABEL.len() as u32, width: width as u32 };
        assert_eq!(drawing.centered, [span]);
        assert!(drawing.lines[1].contains(&value));
        assert!(drawn_line(&value, Styles::PLAIN).centered.is_empty(), "text alone names no cell");
    }

    #[test]
    fn dim_blanks_play_no_role_and_trailing_blanks_are_left_out() {
        let blanks = "   ";
        let drawing = drawn_line(blanks, Styles::DIM);
        assert!(drawing.runs.is_empty());
        assert_eq!(drawing.lines, [LABEL.trim_end()]);
    }
}
