// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one frame every rectangle is drawn with: its edges, its bars, and the rules across a row of cells, each box
//! character worked out by the junction function from the arms that meet, so that a corner, a tee and a cross are never
//! chosen by hand.

use crate::widgets::boxes::{junction, Arms, Weight};

/// A box's two sides.
pub(crate) const BOX_SIDES: usize = 2;

/// Which edge of a frame, or of a row of cells, a rule draws: the top's corners and joints reach down, the bottom's up,
/// and a rule between rows both ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Between,
    Bottom,
}

impl Edge {
    /// The arms a corner or joint of this edge has up and down, of a weight.
    fn reach(self, weight: Weight) -> Arms {
        let (up, down) = match self {
            Edge::Top => (Weight::None, weight),
            Edge::Between => (weight, weight),
            Edge::Bottom => (weight, Weight::None),
        };
        Arms {
            up,
            down,
            ..Arms::default()
        }
    }
}

/// A frame of a weight: light for a box, heavy for a dialog, double for a chosen button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub weight: Weight,
}

impl Frame {
    /// A frame of a weight.
    pub fn of(weight: Weight) -> Frame {
        Frame { weight }
    }

    /// An edge of the frame around one cell so many columns wide inside.
    pub fn edge(&self, edge: Edge, inner: usize) -> String {
        self.rule(edge, &[inner])
    }

    /// A rule across a row of cells of these widths, each cell's own run between the frame's corners and the joints
    /// where the cells meet.
    pub fn rule(&self, edge: Edge, cells: &[usize]) -> String {
        let (left, right) = self.corners(edge);
        let joint = junction(edge.reach(self.weight).with(Arms::across(self.weight)));
        let runs: Vec<String> = cells.iter().map(|width| self.run(*width)).collect();
        format!("{left}{}{right}", runs.join(joint))
    }

    /// A run of the frame's rule so many cells long.
    pub fn run(&self, cells: usize) -> String {
        junction(Arms::across(self.weight)).repeat(cells)
    }

    /// An edge's left corner with a cell of rule after it, and a cell of rule with its right corner, for an edge that
    /// holds words of its own between them.
    pub fn corners_and_runs(&self, edge: Edge) -> (String, String) {
        let (left, right) = self.corners(edge);
        let run = self.run(1);
        (format!("{left}{run}"), format!("{run}{right}"))
    }

    /// An edge's left and right corners.
    fn corners(&self, edge: Edge) -> (&'static str, &'static str) {
        let reach = edge.reach(self.weight);
        let left = junction(reach.with(Arms {
            right: self.weight,
            ..Arms::default()
        }));
        let right = junction(reach.with(Arms {
            left: self.weight,
            ..Arms::default()
        }));
        (left, right)
    }

    /// The bar down either side of the frame.
    pub fn bar(&self) -> &'static str {
        junction(Arms::along(self.weight))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::drawing::BoxCharacters as Box;
    use crate::screen::text::cell_width;

    #[test]
    fn a_frame_of_any_width_and_weight_has_its_corners_and_its_width() {
        let (most_inner, corners) = (160, 2);
        for weight in [Weight::Light, Weight::Heavy, Weight::Double] {
            let frame = Frame::of(weight);
            for inner in 0..most_inner {
                for edge in [Edge::Top, Edge::Bottom] {
                    let drawn = frame.edge(edge, inner);
                    assert_eq!(
                        cell_width(&drawn),
                        inner + corners,
                        "{weight:?} {edge:?} {inner}"
                    );
                }
            }
        }
        let light = Frame::of(Weight::Light);
        let inner = 3;
        assert_eq!(
            light.edge(Edge::Top, inner),
            format!(
                "{}{}{}",
                Box::TOP_LEFT,
                Box::RULE.repeat(inner),
                Box::TOP_RIGHT
            )
        );
        let heavy = Frame::of(Weight::Heavy);
        assert_eq!(
            heavy.edge(Edge::Bottom, inner),
            format!(
                "{}{}{}",
                Box::HEAVY_BOTTOM_LEFT,
                Box::HEAVY_RULE.repeat(inner),
                Box::HEAVY_BOTTOM_RIGHT
            )
        );
        assert_eq!(Frame::of(Weight::Double).bar(), Box::DOUBLE_BAR);
    }

    #[test]
    fn a_rule_across_cells_meets_them_in_joints_of_its_edge() {
        let light = Frame::of(Weight::Light);
        let cells = [2, 1];
        let rule = |edge: Edge| light.rule(edge, &cells);
        let (two, one) = (Box::RULE.repeat(cells[0]), Box::RULE.repeat(cells[1]));
        assert_eq!(
            rule(Edge::Top),
            format!(
                "{}{two}{}{one}{}",
                Box::TOP_LEFT,
                Box::TOP_TEE,
                Box::TOP_RIGHT
            )
        );
        assert_eq!(
            rule(Edge::Between),
            format!(
                "{}{two}{}{one}{}",
                Box::LEFT_TEE,
                Box::CROSS,
                Box::RIGHT_TEE
            )
        );
        assert_eq!(
            rule(Edge::Bottom),
            format!(
                "{}{two}{}{one}{}",
                Box::BOTTOM_LEFT,
                Box::BOTTOM_TEE,
                Box::BOTTOM_RIGHT
            )
        );
    }
}
