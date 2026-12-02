// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arrange grid widget: pieces of text laid on a line's canvas at their columns, the dividers and rules of the
//! grid, the play marks, the bars as long as a scene or a clip plays, and the double-lined frame around what the cursor
//! is on, which it reports in the map. Arrange says what each line holds, and the grid draws it.

use llamatron_names::characters;
use llamatron_strings::marks;

use crate::screen::drawing::{fit, BoxCharacters as Box, Canvas, FULL_BLOCK};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::{junction, Arms, Weight};
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// How a piece of text is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Plain,
    Name,
    Faint,
    Playing,
    Sounding,
    /// The word stock, for a cell whose details hold nothing of its own.
    Stock,
    /// A muted track's M, in the amber of a refusal, and a soloed track's S, in the green of a sounding track.
    Muted,
    Soloed,
}

impl Kind {
    /// The style a piece of this kind is drawn in, by its role in the theme table.
    pub fn style(self) -> &'static str {
        style_of(self.role())
    }

    /// The role a piece of this kind plays: a name is a heading, faint text a remark, a muted track's M a refusal.
    fn role(self) -> Role {
        match self {
            Kind::Plain => Role::Plain,
            Kind::Name => Role::Heading,
            Kind::Faint => Role::Remark,
            Kind::Playing => Role::Playing,
            Kind::Sounding | Kind::Soloed => Role::Sounding,
            Kind::Muted => Role::Refusal,
            Kind::Stock => Role::Stock,
        }
    }
}

/// What a rule across the grid stands under: the headings, where it is part of the frame, or a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleUnder {
    Headings,
    Scene,
}

/// One thing a line of the grid holds.
#[derive(Clone)]
pub enum Piece {
    Text {
        column: usize,
        text: String,
        kind: Kind,
    },
    /// The grid's dividers: the scene column's double bar and a bar before each track, the one before the drum tracks
    /// double, the two double ones in the frame's green, faint under a visualizer.
    Dividers {
        double_at: usize,
        columns: Vec<usize>,
        drums_at: Option<usize>,
        faint: bool,
    },
    /// A rule across the grid, crossing the dividers, to its end: under the headings in the frame's green, under a scene
    /// in the grid's blue, its joints with the double bars in green either way.
    Rule {
        end: usize,
        double_at: usize,
        crosses: Vec<usize>,
        drums_at: Option<usize>,
        under: RuleUnder,
    },
    /// The mark that more tracks are off to the right.
    More {
        column: usize,
    },
    PlayButton {
        column: usize,
        playing: bool,
    },
    /// A line of details at a column in its style, cut to room when given, and in brackets when it is the one picked.
    Detail {
        column: usize,
        text: String,
        style: String,
        picked: bool,
        room: Option<usize>,
    },
}

/// What frame a cell has: the cursor's.
pub struct CellFrame {
    pub left: usize,
    pub right: usize,
    pub top: usize,
    pub inside: usize,
    pub style: &'static str,
}

impl CellFrame {
    /// The area the frame stands in, its edges included.
    fn area(&self) -> Area {
        let edges = 2;
        Area {
            left: self.left,
            top: self.top,
            size: Size {
                width: self.right + 1 - self.left,
                height: self.inside + edges,
            },
        }
    }
}

/// The Arrange grid: its lines, each the pieces it holds, and the frames drawn over them, each reported in the map by
/// its place among them.
pub struct ArrangeGrid<'a> {
    pub lines: &'a [Vec<Piece>],
    pub frames: &'a [CellFrame],
}

impl Widget for ArrangeGrid<'_> {
    fn measure(&self, width: usize) -> Size {
        Size {
            width,
            height: self.lines.len(),
        }
    }

    /// Each line's pieces where they go, then the frames over them.
    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        let mut canvases: Vec<Canvas> = self
            .lines
            .iter()
            .map(|pieces| line_canvas(pieces, width))
            .collect();
        for (place, frame) in self.frames.iter().enumerate() {
            draw_frame(&mut canvases, frame);
            map.add(place, frame.area());
        }
        canvases.iter().map(Canvas::text).collect()
    }
}

/// One line's canvas at a width, each of its pieces drawn where it goes.
fn line_canvas(pieces: &[Piece], width: usize) -> Canvas {
    let mut canvas = Canvas::new(width);
    for piece in pieces {
        draw_piece(&mut canvas, piece);
    }
    canvas
}

fn draw_piece(canvas: &mut Canvas, piece: &Piece) {
    match piece {
        Piece::Text { column, text, kind } => canvas.write(*column as i64, text, kind.style()),
        Piece::Dividers {
            double_at,
            columns,
            drums_at,
            faint,
        } => {
            let (style, frame) = if *faint {
                (style_of(Role::Remark), style_of(Role::Remark))
            } else {
                (style_of(Role::GridLine), style_of(Role::GridFrame))
            };
            let (light, double) = (
                Frame::of(Weight::Light).bar(),
                Frame::of(Weight::Double).bar(),
            );
            canvas.write(
                *double_at as i64,
                if *faint { light } else { double },
                frame,
            );
            for column in columns {
                if Some(*column) == *drums_at {
                    canvas.write(*column as i64, double, frame);
                } else {
                    canvas.write(*column as i64, light, style);
                }
            }
        }
        Piece::Rule { .. } => draw_rule(canvas, piece),
        Piece::More { column } => canvas.write(*column as i64, Box::MORE, style_of(Role::Remark)),
        Piece::Detail {
            column,
            text,
            style,
            picked,
            room,
        } => {
            let text = match room {
                Some(room) if cell_width(text) > *room => fit(text, *room).trim_end().to_string(),
                _ => text.clone(),
            };
            canvas.write(*column as i64, &text, style);
            if *picked {
                canvas.write(
                    *column as i64 - 1,
                    marks::MSG_PICKED_OPEN,
                    style_of(Role::Chosen),
                );
                canvas.write(
                    (*column + cell_width(&text)) as i64,
                    marks::MSG_PICKED_CLOSE,
                    style_of(Role::Chosen),
                );
            }
        }
        Piece::PlayButton { column, playing } => {
            if *playing {
                canvas.write(
                    *column as i64,
                    marks::MSG_STOP_MARK,
                    style_of(Role::Playing),
                );
            } else {
                canvas.write(*column as i64, marks::MSG_PLAY_MARK, style_of(Role::Remark));
            }
        }
    }
}

/// A rule across the grid: light, each column's edge running through it at its own weight, ending in a tee.
fn draw_rule(canvas: &mut Canvas, piece: &Piece) {
    let Piece::Rule {
        end,
        double_at,
        crosses,
        drums_at,
        under,
    } = piece
    else {
        return;
    };
    let style = match under {
        RuleUnder::Headings => style_of(Role::GridFrame),
        RuleUnder::Scene => style_of(Role::GridLine),
    };
    // The rule is light; where it crosses a column's edge, the edge's weight runs through the joint.
    let across = Arms::across(Weight::Light);
    let crossing = |weight: Weight| junction(across.with(Arms::along(weight)));
    let ending = |weight: Weight| {
        junction(Arms {
            right: Weight::None,
            ..across.with(Arms::along(weight))
        })
    };
    canvas.write(0, &Frame::of(Weight::Light).run(*end), style);
    canvas.write(
        *double_at as i64,
        crossing(Weight::Double),
        style_of(Role::GridFrame),
    );
    for column in crosses {
        if Some(*column) == *drums_at {
            canvas.write(
                *column as i64,
                crossing(Weight::Double),
                style_of(Role::GridFrame),
            );
        } else {
            canvas.write(*column as i64, crossing(Weight::Light), style);
        }
    }
    if Some(*end) == *drums_at {
        canvas.write(
            *end as i64,
            ending(Weight::Double),
            style_of(Role::GridFrame),
        );
    } else {
        canvas.write(*end as i64, ending(Weight::Light), style);
    }
}

fn draw_frame(canvases: &mut [Canvas], frame: &CellFrame) {
    let inner = frame.right - frame.left - 1;
    let (left, right) = (frame.left as i64, frame.right as i64);
    let double = Frame::of(Weight::Double);
    canvases[frame.top].write(left, &double.edge(Edge::Top, inner), frame.style);
    for line in canvases.iter_mut().skip(frame.top + 1).take(frame.inside) {
        line.write(left, double.bar(), frame.style);
        line.write(right, double.bar(), frame.style);
    }
    let bottom = frame.top + 1 + frame.inside;
    canvases[bottom].write(left, &double.edge(Edge::Bottom, inner), frame.style);
}

const HATCHING: char = '░';
/// What of a playing bar is still to play.
const TO_PLAY: char = '▒';
const PARTIAL_BLOCKS: [char; 7] = ['▏', '▎', '▍', '▌', '▋', '▊', '▉'];
const EIGHTHS: usize = 8;

/// A horizontal bar as long as a scene or a clip lasts against the longest, in eighths of a cell.
pub struct LengthBar {
    pub width: usize,
    pub hatched: bool,
}

impl LengthBar {
    pub fn full(&self) -> String {
        FULL_BLOCK.to_string().repeat(self.width)
    }

    pub fn draw(&self, amount: Option<f64>, total: Option<f64>) -> String {
        self.draw_played(amount, total, None)
    }

    /// The bar for an amount of a total; with played, the seconds of the amount played so far, a read head: full up to
    /// where play has reached, and the rest of the amount shaded, so that a playing bar fills from the left.
    pub fn draw_played(
        &self,
        amount: Option<f64>,
        total: Option<f64>,
        played: Option<f64>,
    ) -> String {
        let (Some(amount), Some(total)) = (amount, total) else {
            return " ".repeat(self.width);
        };
        if total == 0.0 {
            return " ".repeat(self.width);
        }
        let mut bar = self.filled(amount, total);
        if let Some(played) = played {
            let head = self.filled(played.max(0.0).min(amount), total);
            let shaded = cell_width(&bar) - cell_width(&head);
            bar = format!("{head}{}", TO_PLAY.to_string().repeat(shaded));
        }
        let filled = cell_width(&bar);
        let rest = if self.hatched {
            HATCHING
        } else {
            characters::SPACE
        };
        bar.push_str(&rest.to_string().repeat(self.width - filled));
        bar
    }

    /// The blocks for an amount of the total, the last one partial.
    fn filled(&self, amount: f64, total: f64) -> String {
        let eighths = ((amount * self.width as f64 * EIGHTHS as f64 / total).round_ties_even()
            as usize)
            .min(self.width * EIGHTHS);
        let (whole, part) = (eighths / EIGHTHS, eighths % EIGHTHS);
        let mut bar = FULL_BLOCK.to_string().repeat(whole);
        if part > 0 {
            bar.push(PARTIAL_BLOCKS[part - 1]);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of a name over three lines with the cursor's frame around a cell of one inside line: it measures its
    /// lines, draws the double frame's corners and sides where the frame stands, and reports the frame's area.
    #[test]
    fn the_grid_draws_and_reports_the_cursors_frame() {
        let (width, left, right) = (20, 2, 8);
        let name = "tune";
        let lines = vec![
            Vec::new(),
            vec![Piece::Text {
                column: left + 1,
                text: name.to_string(),
                kind: Kind::Name,
            }],
            Vec::new(),
        ];
        let frames = [CellFrame {
            left,
            right,
            top: 0,
            inside: 1,
            style: style_of(Role::GridFrame),
        }];
        let grid = ArrangeGrid {
            lines: &lines,
            frames: &frames,
        };
        let mut map = Map::default();
        let drawn: Vec<String> = grid.draw(width, &mut map).iter().map(Text::text).collect();
        assert_eq!(grid.measure(width).height, lines.len());
        let at = |line: &str, column: usize| line.chars().nth(column).unwrap_or_default();
        assert_eq!(at(&drawn[0], left).to_string(), Box::DOUBLE_TOP_LEFT);
        assert_eq!(at(&drawn[1], left).to_string(), Box::DOUBLE_BAR);
        assert_eq!(at(&drawn[1], right).to_string(), Box::DOUBLE_BAR);
        assert!(drawn[1].contains(name));
        let first_frame = 0;
        assert_eq!(map.area_of(first_frame), Some(frames[0].area()));
    }
}
