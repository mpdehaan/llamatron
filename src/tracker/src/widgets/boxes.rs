// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chooses the box-drawing character for a cell from the lines that meet there.

use llamatron_names::pairs::lookup;

use crate::screen::drawing::{BoxCharacters as Box, SPACE};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weight {
    #[default]
    None,
    Light,
    Heavy,
    Double,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arms {
    pub up: Weight,
    pub down: Weight,
    pub left: Weight,
    pub right: Weight,
}

impl Arms {
    pub fn horizontal(weight: Weight) -> Arms {
        Arms {
            left: weight,
            right: weight,
            ..Arms::default()
        }
    }

    pub fn vertical(weight: Weight) -> Arms {
        Arms {
            up: weight,
            down: weight,
            ..Arms::default()
        }
    }

    pub fn with(self, other: Arms) -> Arms {
        let top_arm = |mine: Weight, theirs: Weight| {
            if theirs == Weight::None {
                mine
            } else {
                theirs
            }
        };
        Arms {
            up: top_arm(self.up, other.up),
            down: top_arm(self.down, other.down),
            left: top_arm(self.left, other.left),
            right: top_arm(self.right, other.right),
        }
    }

    fn mirrored(self) -> Arms {
        let fill_gap = |one: Weight, other: Weight| if one == Weight::None { other } else { one };
        let mut arms = self;
        if self.up == Weight::None || self.down == Weight::None {
            let weight = fill_gap(self.up, self.down);
            arms.up = weight;
            arms.down = weight;
        }
        if self.left == Weight::None || self.right == Weight::None {
            let weight = fill_gap(self.left, self.right);
            arms.left = weight;
            arms.right = weight;
        }
        arms
    }

    fn replace_weight(self, from: Weight, to: Weight) -> Arms {
        let swap = |weight: Weight| if weight == from { to } else { weight };
        Arms {
            up: swap(self.up),
            down: swap(self.down),
            left: swap(self.left),
            right: swap(self.right),
        }
    }
}

const fn arms(up: Weight, down: Weight, left: Weight, right: Weight) -> Arms {
    Arms {
        up,
        down,
        left,
        right,
    }
}

use Weight::{Double as D, Heavy as H, Light as L, None as N};

const JUNCTIONS: &[(Arms, &str)] = &[
    (arms(N, N, L, L), Box::RULE),
    (arms(L, L, N, N), Box::BAR),
    (arms(N, L, N, N), Box::BAR_TOP_END),
    (arms(L, N, N, N), Box::BAR_BOTTOM_END),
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

pub fn arms_of(character: &str) -> Option<Arms> {
    JUNCTIONS
        .iter()
        .find(|(_, drawn)| *drawn == character)
        .map(|(arms, _)| *arms)
}

pub fn junction(cell: Arms) -> &'static str {
    let lighter = cell.replace_weight(Weight::Heavy, Weight::Light);
    let lightest = lighter.replace_weight(Weight::Double, Weight::Light);
    let candidates = [
        cell,
        lighter,
        lightest,
        cell.mirrored(),
        lightest.mirrored(),
    ];
    candidates
        .iter()
        .find_map(|candidate| exact_character(*candidate))
        .unwrap_or(SPACE)
}

fn exact_character(cell: Arms) -> Option<&'static str> {
    lookup(JUNCTIONS, &cell).copied()
}

pub struct ArmLine {
    cells: Vec<Arms>,
}

impl ArmLine {
    pub fn new(width: usize) -> ArmLine {
        ArmLine {
            cells: vec![Arms::default(); width],
        }
    }

    pub fn add(&mut self, column: usize, arms: Arms) {
        if let Some(cell) = self.cells.get_mut(column) {
            *cell = cell.with(arms);
        }
    }

    pub fn add_run(&mut self, from: usize, to: usize, weight: Weight) {
        if to <= from {
            return;
        }
        let arms = |left: Weight, right: Weight| Arms {
            left,
            right,
            ..Arms::default()
        };
        self.add(from, arms(Weight::None, weight));
        for column in from + 1..to {
            self.add(column, Arms::horizontal(weight));
        }
        self.add(to, arms(weight, Weight::None));
    }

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
        let light = Arms::horizontal(Weight::Light).with(Arms::vertical(Weight::Light));
        assert_eq!(junction(light), Box::CROSS);
        let double_rule = Arms::horizontal(Weight::Double).with(Arms::vertical(Weight::Light));
        assert_eq!(junction(double_rule), Box::DOUBLE_RULE_CROSS);
        let double_bar = Arms::horizontal(Weight::Light).with(Arms::vertical(Weight::Double));
        assert_eq!(junction(double_bar), Box::DOUBLE_CROSS);
    }

    #[test]
    fn runs_and_joints_laid_on_a_line_add_up() {
        let width = 7;
        let gap_from = 2;
        let gap_to = 4;
        let last = width - 1;
        let mut line = ArmLine::new(width);
        line.add_run(0, gap_from, Weight::Light);
        line.add_run(gap_to, last, Weight::Light);
        line.add(gap_from, Arms::vertical(Weight::Light));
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
            SPACE,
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
            ..Arms::horizontal(Weight::Heavy)
        };
        assert_eq!(junction(heavy_tee), Box::TOP_TEE);
        let heavy_over_double =
            Arms::horizontal(Weight::Heavy).with(Arms::vertical(Weight::Double));
        assert_eq!(junction(heavy_over_double), Box::DOUBLE_CROSS);
        assert_eq!(junction(Arms::default()), SPACE);
    }
}
