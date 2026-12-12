// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the Arrange grid and the bars that show how long scenes and clips are.

use crate::prelude::*;
use crate::screen::drawing::{fit, BoxCharacters as Box, Canvas, FULL_BLOCK};
use crate::screen::text::cell_width;
use crate::widgets::boxes::{junction, Arms, Weight};
use crate::widgets::geometry::{Size, WidgetArea};
use crate::widgets::map::Map;
use crate::widgets::panels::frame::{Frame, FrameEdge};
use crate::widgets::theme::{style_of, TextRole};
use crate::widgets::Widget;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TextKind {
    Plain,
    Name,
    Faint,
    Playing,
    Sounding,
    Stock,
    Muted,
    Soloed,
}

impl TextKind {
    pub(crate) fn style(self) -> &'static str {
        style_of(self.role())
    }

    fn role(self) -> TextRole {
        match self {
            TextKind::Plain => TextRole::Plain,
            TextKind::Name => TextRole::Heading,
            TextKind::Faint => TextRole::Remark,
            TextKind::Playing => TextRole::Playing,
            TextKind::Sounding | TextKind::Soloed => TextRole::Sounding,
            TextKind::Muted => TextRole::Refusal,
            TextKind::Stock => TextRole::Stock,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AboveRule {
    Headings,
    HeadingsOverVisualizer,
    Scene,
}

#[derive(Clone)]
pub(crate) enum Piece {
    Text {
        column: usize,
        text: String,
        kind: TextKind,
    },
    Dividers {
        scene_divider: usize,
        columns: Vec<usize>,
        drums_divider: Option<usize>,
        faint: bool,
    },
    Rule {
        end: usize,
        scene_divider: usize,
        track_dividers: Vec<usize>,
        drums_divider: Option<usize>,
        above: AboveRule,
    },
    More {
        column: usize,
    },
    PlayButton {
        column: usize,
        playing: bool,
    },
    Detail {
        column: usize,
        text: String,
        style: String,
        picked: bool,
        max_width: Option<usize>,
    },
}

pub(crate) struct CellFrame {
    pub(crate) left: usize,
    pub(crate) right: usize,
    pub(crate) top: usize,
    pub(crate) inside: usize,
    pub(crate) style: &'static str,
}

impl CellFrame {
    fn area(&self) -> WidgetArea {
        let edges = 2;
        WidgetArea {
            left: self.left,
            top: self.top,
            size: Size { width: self.right + 1 - self.left, height: self.inside + edges },
        }
    }
}

pub(crate) struct ArrangeGrid<'a> {
    pub(crate) lines: &'a [Vec<Piece>],
    pub(crate) frames: &'a [CellFrame],
}

impl Widget for ArrangeGrid<'_> {
    fn measure(&self, width: usize) -> Size {
        Size { width, height: self.lines.len() }
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        let mut canvases: Vec<Canvas> =
            self.lines.iter().map(|pieces| line_canvas(pieces, width)).collect();
        for (index, frame) in self.frames.iter().enumerate() {
            draw_frame(&mut canvases, frame);
            map.add(index, frame.area());
        }
        canvases.iter().map(Canvas::text).collect()
    }
}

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
        Piece::Dividers { scene_divider, columns, drums_divider, faint } => {
            let (style, frame) = if *faint {
                (style_of(TextRole::Remark), style_of(TextRole::Remark))
            } else {
                (style_of(TextRole::GridLine), style_of(TextRole::GridFrame))
            };
            let (light, double) =
                (Frame::new(Weight::Light).bar(), Frame::new(Weight::Double).bar());
            canvas.write(*scene_divider as i64, if *faint { light } else { double }, frame);
            for column in columns {
                if Some(*column) == *drums_divider {
                    canvas.write(*column as i64, double, frame);
                } else {
                    canvas.write(*column as i64, light, style);
                }
            }
        }
        Piece::Rule { .. } => draw_rule(canvas, piece),
        Piece::More { column } => {
            canvas.write(*column as i64, Box::MORE, style_of(TextRole::Remark));
        }
        Piece::Detail { column, text, style, picked, max_width } => {
            let text = match max_width {
                Some(max_width) if cell_width(text) > *max_width => {
                    fit(text, *max_width).trim_end().to_string()
                }
                _ => text.clone(),
            };
            canvas.write(*column as i64, &text, style);
            if *picked {
                canvas.write(
                    *column as i64 - 1,
                    marks::MSG_PICKED_OPEN,
                    style_of(TextRole::Chosen),
                );
                canvas.write(
                    (*column + cell_width(&text)) as i64,
                    marks::MSG_PICKED_CLOSE,
                    style_of(TextRole::Chosen),
                );
            }
        }
        Piece::PlayButton { column, playing } => {
            if *playing {
                canvas.write(*column as i64, marks::MSG_STOP_MARK, style_of(TextRole::Playing));
            } else {
                canvas.write(*column as i64, marks::MSG_PLAY_MARK, style_of(TextRole::Remark));
            }
        }
    }
}

fn draw_rule(canvas: &mut Canvas, piece: &Piece) {
    let Piece::Rule { end, scene_divider, track_dividers, drums_divider, above } = piece else {
        return;
    };
    let frame_style = style_of(TextRole::GridFrame);
    let style = match above {
        AboveRule::Headings | AboveRule::HeadingsOverVisualizer => frame_style,
        AboveRule::Scene => style_of(TextRole::GridLine),
    };
    let divider = |column: usize| {
        if Some(column) == *drums_divider {
            (Weight::Double, frame_style)
        } else {
            (Weight::Light, style)
        }
    };
    canvas.write(0, &Frame::new(Weight::Light).run(*end), style);
    let scene_joint =
        junction(Arms::horizontal(Weight::Light).with(Arms::vertical(Weight::Double)));
    canvas.write(*scene_divider as i64, scene_joint, frame_style);
    for column in track_dividers {
        let (weight, style) = divider(*column);
        canvas.write(*column as i64, junction(above.joint(weight)), style);
    }
    let (weight, style) = divider(*end);
    let last_joint = Arms { right: Weight::None, ..above.joint(weight) };
    canvas.write(*end as i64, junction(last_joint), style);
}

impl AboveRule {
    /// The arms where a track's divider meets the rule.
    fn joint(self, divider: Weight) -> Arms {
        let arms = Arms::horizontal(Weight::Light).with(Arms::vertical(divider));
        match self {
            AboveRule::Headings | AboveRule::Scene => arms,
            AboveRule::HeadingsOverVisualizer => Arms { down: Weight::None, ..arms },
        }
    }
}

fn draw_frame(canvases: &mut [Canvas], frame: &CellFrame) {
    let inner_width = frame.right - frame.left - 1;
    let (left, right) = (frame.left as i64, frame.right as i64);
    let double = Frame::new(Weight::Double);
    canvases[frame.top].write(left, &double.edge(FrameEdge::Top, inner_width), frame.style);
    for line in canvases.iter_mut().skip(frame.top + 1).take(frame.inside) {
        line.write(left, double.bar(), frame.style);
        line.write(right, double.bar(), frame.style);
    }
    let bottom = frame.top + 1 + frame.inside;
    canvases[bottom].write(left, &double.edge(FrameEdge::Bottom, inner_width), frame.style);
}

const HATCHING: char = '░';
const UNPLAYED: char = '▒';
const PARTIAL_BLOCKS: [char; 7] = ['▏', '▎', '▍', '▌', '▋', '▊', '▉'];
const EIGHTHS: usize = 8;

pub(crate) struct LengthBar {
    pub(crate) width: usize,
    pub(crate) hatched: bool,
}

impl LengthBar {
    pub(crate) fn full(&self) -> String {
        FULL_BLOCK.to_string().repeat(self.width)
    }

    pub(crate) fn draw_played(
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
            bar = format!("{head}{}", UNPLAYED.to_string().repeat(shaded));
        }
        let filled = cell_width(&bar);
        let filler = if self.hatched { HATCHING } else { ' ' };
        bar.push_str(&filler.to_string().repeat(self.width - filled));
        bar
    }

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
    use crate::testing::area_of;

    #[test]
    fn the_grid_draws_and_reports_the_cursors_frame() {
        let (width, left, right) = (20, 2, 8);
        let name = "tune";
        let lines = vec![
            Vec::new(),
            vec![Piece::Text { column: left + 1, text: name.to_string(), kind: TextKind::Name }],
            Vec::new(),
        ];
        let frames =
            [CellFrame { left, right, top: 0, inside: 1, style: style_of(TextRole::GridFrame) }];
        let grid = ArrangeGrid { lines: &lines, frames: &frames };
        let mut map = Map::default();
        let drawn: Vec<String> = grid.draw(width, &mut map).iter().map(Text::text).collect();
        assert_eq!(grid.measure(width).height, lines.len());
        let at = |line: &str, column: usize| line.chars().nth(column).unwrap_or_default();
        assert_eq!(at(&drawn[0], left).to_string(), Box::DOUBLE_TOP_LEFT);
        assert_eq!(at(&drawn[1], left).to_string(), Box::DOUBLE_BAR);
        assert_eq!(at(&drawn[1], right).to_string(), Box::DOUBLE_BAR);
        assert!(drawn[1].contains(name));
        let first_frame = 0;
        assert_eq!(area_of(&map, first_frame), Some(frames[0].area()));
    }

    fn rule_drawn(above: AboveRule) -> Vec<char> {
        let width = 20;
        let lines = vec![vec![Piece::Rule {
            end: END,
            scene_divider: SCENE,
            track_dividers: vec![TRACK, DRUMS],
            drums_divider: Some(DRUMS),
            above,
        }]];
        let grid = ArrangeGrid { lines: &lines, frames: &[] };
        let drawn = grid.draw(width, &mut Map::default());
        drawn[0].text().chars().collect()
    }

    const SCENE: usize = 4;
    const TRACK: usize = 8;
    const DRUMS: usize = 12;
    const END: usize = 16;

    #[test]
    fn a_rules_joints_reach_down_only_where_the_dividers_run_on() {
        let up = Arms { up: Weight::Light, ..Arms::default() };
        let light = Arms::horizontal(Weight::Light);
        let joint = |arms: Arms| junction(arms).chars().next();
        let over_scenes = rule_drawn(AboveRule::Headings);
        let over_visualizer = rule_drawn(AboveRule::HeadingsOverVisualizer);
        let crossing = light.with(Arms::vertical(Weight::Light));
        assert_eq!(over_scenes.get(TRACK).copied(), joint(crossing));
        assert_eq!(over_visualizer.get(TRACK).copied(), joint(light.with(up)));
        let drums = Arms { up: Weight::Double, ..Arms::default() };
        assert_eq!(over_visualizer.get(DRUMS).copied(), joint(light.with(drums)));
        assert_eq!(over_visualizer.get(SCENE), over_scenes.get(SCENE));
    }
}
