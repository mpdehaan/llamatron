// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the edges and lines of boxes.

use crate::widgets::boxes::{junction, Arms, Weight};

pub(crate) const BOX_SIDES: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameEdge {
    Top,
    Between,
    Bottom,
}

impl FrameEdge {
    fn vertical_arms(self, weight: Weight) -> Arms {
        let (up, down) = match self {
            FrameEdge::Top => (Weight::None, weight),
            FrameEdge::Between => (weight, weight),
            FrameEdge::Bottom => (weight, Weight::None),
        };
        Arms { up, down, ..Arms::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    pub(crate) weight: Weight,
}

impl Frame {
    pub(crate) fn new(weight: Weight) -> Frame {
        Frame { weight }
    }

    pub(crate) fn edge(&self, edge: FrameEdge, inner_width: usize) -> String {
        self.rule(edge, &[inner_width])
    }

    pub(crate) fn rule(&self, edge: FrameEdge, cells: &[usize]) -> String {
        let (left, right) = self.corners(edge);
        let joint = junction(edge.vertical_arms(self.weight).with(Arms::horizontal(self.weight)));
        let runs: Vec<String> = cells.iter().map(|width| self.run(*width)).collect();
        format!("{left}{}{right}", runs.join(joint))
    }

    pub(crate) fn run(&self, cells: usize) -> String {
        junction(Arms::horizontal(self.weight)).repeat(cells)
    }

    pub(crate) fn corners_and_runs(&self, edge: FrameEdge) -> (String, String) {
        let (left, right) = self.corners(edge);
        let run = self.run(1);
        (format!("{left}{run}"), format!("{run}{right}"))
    }

    fn corners(&self, edge: FrameEdge) -> (&'static str, &'static str) {
        let vertical_arms = edge.vertical_arms(self.weight);
        let left = junction(vertical_arms.with(Arms { right: self.weight, ..Arms::default() }));
        let right = junction(vertical_arms.with(Arms { left: self.weight, ..Arms::default() }));
        (left, right)
    }

    pub(crate) fn bar(&self) -> &'static str {
        junction(Arms::vertical(self.weight))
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
            let frame = Frame::new(weight);
            for inner_width in 0..most_inner {
                for edge in [FrameEdge::Top, FrameEdge::Bottom] {
                    let drawn = frame.edge(edge, inner_width);
                    assert_eq!(
                        cell_width(&drawn),
                        inner_width + corners,
                        "{weight:?} {edge:?} {inner_width}"
                    );
                }
            }
        }
        let light = Frame::new(Weight::Light);
        let inner_width = 3;
        assert_eq!(
            light.edge(FrameEdge::Top, inner_width),
            format!("{}{}{}", Box::TOP_LEFT, Box::RULE.repeat(inner_width), Box::TOP_RIGHT)
        );
        let heavy = Frame::new(Weight::Heavy);
        assert_eq!(
            heavy.edge(FrameEdge::Bottom, inner_width),
            format!(
                "{}{}{}",
                Box::HEAVY_BOTTOM_LEFT,
                Box::HEAVY_RULE.repeat(inner_width),
                Box::HEAVY_BOTTOM_RIGHT
            )
        );
        assert_eq!(Frame::new(Weight::Double).bar(), Box::DOUBLE_BAR);
    }

    #[test]
    fn a_rule_across_cells_meets_them_in_joints_of_its_edge() {
        let light = Frame::new(Weight::Light);
        let cells = [2, 1];
        let rule = |edge: FrameEdge| light.rule(edge, &cells);
        let (two, one) = (Box::RULE.repeat(cells[0]), Box::RULE.repeat(cells[1]));
        assert_eq!(
            rule(FrameEdge::Top),
            format!("{}{two}{}{one}{}", Box::TOP_LEFT, Box::TOP_TEE, Box::TOP_RIGHT)
        );
        assert_eq!(
            rule(FrameEdge::Between),
            format!("{}{two}{}{one}{}", Box::LEFT_TEE, Box::CROSS, Box::RIGHT_TEE)
        );
        assert_eq!(
            rule(FrameEdge::Bottom),
            format!("{}{two}{}{one}{}", Box::BOTTOM_LEFT, Box::BOTTOM_TEE, Box::BOTTOM_RIGHT)
        );
    }
}
