// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Box characters worked out from the lines that meet in a cell, never chosen by hand: a cell of a frame or a rule is
//! four arms, up, down, left and right, each light, heavy, double or absent, and the one junction function gives the
//! character that has them. Where two frames or a frame and a rule cross, their arms add up in the cell.

use crate::ui::drawing::BoxCharacters as Box;

/// How heavy a line's arm is in a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weight {
    #[default]
    None,
    Light,
    Heavy,
    Double,
}

/// The arms that meet in one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arms {
    pub up: Weight,
    pub down: Weight,
    pub left: Weight,
    pub right: Weight,
}

impl Arms {
    /// The arms of a run along a row: left and right of a weight.
    pub fn across(weight: Weight) -> Arms {
        Arms {
            left: weight,
            right: weight,
            ..Arms::default()
        }
    }

    /// The arms of a run down a column: up and down of a weight.
    pub fn along(weight: Weight) -> Arms {
        Arms {
            up: weight,
            down: weight,
            ..Arms::default()
        }
    }

    /// These arms with another's laid over them: each arm the other's where the other has one.
    pub fn with(self, other: Arms) -> Arms {
        let over = |mine: Weight, theirs: Weight| {
            if theirs == Weight::None {
                mine
            } else {
                theirs
            }
        };
        Arms {
            up: over(self.up, other.up),
            down: over(self.down, other.down),
            left: over(self.left, other.left),
            right: over(self.right, other.right),
        }
    }

    /// The same arms with a line that only reaches into the cell from one side drawn through it, for the end of a run.
    fn mirrored(self) -> Arms {
        let through = |one: Weight, other: Weight| if one == Weight::None { other } else { one };
        let mut arms = self;
        if self.up == Weight::None || self.down == Weight::None {
            let weight = through(self.up, self.down);
            arms.up = weight;
            arms.down = weight;
        }
        if self.left == Weight::None || self.right == Weight::None {
            let weight = through(self.left, self.right);
            arms.left = weight;
            arms.right = weight;
        }
        arms
    }

    /// The same arms with every one of a weight drawn as another, for the nearest character a mix lacks.
    fn drawn_as(self, from: Weight, to: Weight) -> Arms {
        let swap = |weight: Weight| if weight == from { to } else { weight };
        Arms {
            up: swap(self.up),
            down: swap(self.down),
            left: swap(self.left),
            right: swap(self.right),
        }
    }
}

/// The arms of a cell by its four, up, down, left and right, for the table below.
const fn arms(up: Weight, down: Weight, left: Weight, right: Weight) -> Arms {
    Arms {
        up,
        down,
        left,
        right,
    }
}

use Weight::{Double as D, Heavy as H, Light as L, None as N};

/// Every box character the tracker draws, by its arms.
const JUNCTIONS: &[(Arms, &str)] = &[
    (arms(N, N, L, L), Box::RULE),
    (arms(L, L, N, N), Box::BAR),
    (arms(N, L, N, L), Box::TOP_LEFT),
    (arms(N, L, L, N), Box::TOP_RIGHT),
    (arms(L, N, N, L), Box::BOTTOM_LEFT),
    (arms(L, N, L, N), Box::BOTTOM_RIGHT),
    (arms(L, L, N, L), Box::LEFT_TEE),
    (arms(L, L, L, N), Box::RIGHT_TEE),
    (arms(N, L, L, L), Box::TOP_TEE),
    (arms(L, N, L, L), Box::BOTTOM_TEE),
    (arms(L, L, L, L), Box::CROSS),
    (arms(N, N, H, H), Box::HEAVY_RULE),
    (arms(H, H, N, N), Box::HEAVY_BAR),
    (arms(N, H, N, H), Box::HEAVY_TOP_LEFT),
    (arms(N, H, H, N), Box::HEAVY_TOP_RIGHT),
    (arms(H, N, N, H), Box::HEAVY_BOTTOM_LEFT),
    (arms(H, N, H, N), Box::HEAVY_BOTTOM_RIGHT),
    (arms(N, N, D, D), Box::DOUBLE_RULE),
    (arms(D, D, N, N), Box::DOUBLE_BAR),
    (arms(N, D, N, D), Box::DOUBLE_TOP_LEFT),
    (arms(N, D, D, N), Box::DOUBLE_TOP_RIGHT),
    (arms(D, N, N, D), Box::DOUBLE_BOTTOM_LEFT),
    (arms(D, N, D, N), Box::DOUBLE_BOTTOM_RIGHT),
    (arms(D, D, D, D), Box::DOUBLE_RULE_DOUBLE_CROSS),
    (arms(D, N, D, D), Box::DOUBLE_RULE_DOUBLE_BOTTOM_TEE),
    (arms(D, D, D, N), Box::DOUBLE_RULE_DOUBLE_RIGHT_TEE),
    (arms(N, D, L, L), Box::DOUBLE_TOP_TEE),
    (arms(D, N, L, L), Box::DOUBLE_BOTTOM_TEE),
    (arms(D, D, L, L), Box::DOUBLE_CROSS),
    (arms(N, D, L, N), Box::DOUBLE_TOP_RIGHT_TEE),
    (arms(D, D, L, N), Box::DOUBLE_RIGHT_TEE),
    (arms(D, N, L, N), Box::DOUBLE_BOTTOM_RIGHT_TEE),
    (arms(L, L, N, D), Box::DOUBLE_RULE_LEFT_TEE),
    (arms(L, L, D, N), Box::DOUBLE_RULE_RIGHT_TEE),
    (arms(L, L, D, D), Box::DOUBLE_RULE_CROSS),
];

/// The arms of a box character the tracker draws, or none for any other character.
pub fn arms_of(character: &str) -> Option<Arms> {
    JUNCTIONS
        .iter()
        .find(|(_, drawn)| *drawn == character)
        .map(|(arms, _)| *arms)
}

/// The box character with exactly these arms; where the tracker draws none with them, the nearest it does: heavy arms
/// drawn light, then double arms drawn light, and the end of a run, an arm from one side only, drawn through its cell.
/// A cell with no arms is a space.
pub fn junction(cell: Arms) -> &'static str {
    let lighter = cell.drawn_as(Weight::Heavy, Weight::Light);
    let lightest = lighter.drawn_as(Weight::Double, Weight::Light);
    let tries = [
        cell,
        lighter,
        lightest,
        cell.mirrored(),
        lightest.mirrored(),
    ];
    tries
        .iter()
        .find_map(|tried| exactly(*tried))
        .unwrap_or(crate::ui::drawing::SPACE)
}

/// The character with exactly these arms, where the tracker draws one.
fn exactly(cell: Arms) -> Option<&'static str> {
    JUNCTIONS
        .iter()
        .find(|(arms, _)| *arms == cell)
        .map(|(_, character)| *character)
}

/// One line of cells holding arms, where runs and joints are laid and add up, each cell's character worked out by the
/// junction function only when the line is drawn: a tab row's lower edge, where the tabs' sides meet the box's edge.
pub struct ArmLine {
    cells: Vec<Arms>,
}

impl ArmLine {
    /// A line of so many cells with no arms.
    pub fn new(width: usize) -> ArmLine {
        ArmLine {
            cells: vec![Arms::default(); width],
        }
    }

    /// Lay arms over one cell.
    pub fn add(&mut self, column: usize, arms: Arms) {
        if let Some(cell) = self.cells.get_mut(column) {
            *cell = cell.with(arms);
        }
    }

    /// Lay a run of a weight from one cell to another: the first reaches right, the last left, those between both.
    pub fn run(&mut self, from: usize, to: usize, weight: Weight) {
        if to <= from {
            return;
        }
        let reach = |left: Weight, right: Weight| Arms {
            left,
            right,
            ..Arms::default()
        };
        self.add(from, reach(Weight::None, weight));
        for column in from + 1..to {
            self.add(column, Arms::across(weight));
        }
        self.add(to, reach(weight, Weight::None));
    }

    /// The line drawn, each cell the character its arms make.
    pub fn drawn(&self) -> String {
        self.cells.iter().map(|cell| junction(*cell)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_comes_back_from_its_own_arms() {
        for (cell, character) in JUNCTIONS {
            assert_eq!(junction(*cell), *character);
        }
    }

    #[test]
    fn two_runs_that_cross_meet_in_a_joint_breaking_neither() {
        let light = Arms::across(Weight::Light).with(Arms::along(Weight::Light));
        assert_eq!(junction(light), Box::CROSS);
        let double_rule = Arms::across(Weight::Double).with(Arms::along(Weight::Light));
        assert_eq!(junction(double_rule), Box::DOUBLE_RULE_CROSS);
        let double_bar = Arms::across(Weight::Light).with(Arms::along(Weight::Double));
        assert_eq!(junction(double_bar), Box::DOUBLE_CROSS);
    }

    #[test]
    fn runs_and_joints_laid_on_a_line_add_up() {
        let width = 7;
        let gap_from = 2;
        let gap_to = 4;
        let last = width - 1;
        let mut line = ArmLine::new(width);
        line.run(0, gap_from, Weight::Light);
        line.run(gap_to, last, Weight::Light);
        line.add(gap_from, Arms::along(Weight::Light));
        let up = Arms {
            up: Weight::Light,
            ..Arms::default()
        };
        line.add(gap_to, up);
        let drawn = line.drawn();
        let expected = [
            Box::RULE,
            Box::RULE,
            Box::RIGHT_TEE,
            crate::ui::drawing::SPACE,
            Box::BOTTOM_LEFT,
            Box::RULE,
            Box::RULE,
        ]
        .concat();
        assert_eq!(drawn, expected);
    }

    #[test]
    fn a_mix_no_character_has_is_drawn_as_the_nearest() {
        let heavy_tee = Arms {
            down: Weight::Heavy,
            ..Arms::across(Weight::Heavy)
        };
        assert_eq!(junction(heavy_tee), Box::TOP_TEE);
        let heavy_over_double = Arms::across(Weight::Heavy).with(Arms::along(Weight::Double));
        assert_eq!(junction(heavy_over_double), Box::DOUBLE_CROSS);
        assert_eq!(junction(Arms::default()), crate::ui::drawing::SPACE);
    }
}
