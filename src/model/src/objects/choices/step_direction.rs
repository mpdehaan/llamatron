// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a pattern plays its steps in.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::StepDirectionWords;

/// The order a pattern plays its steps in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepDirection {
    Forward,
    ReverseA,
    ReverseB,
    Alternate,
    Pendulum,
    Random,
    Brownian,
    Eitherway,
}

impl ClosedSet for StepDirection {
    const ALL: &'static [StepDirection] = &[
        StepDirection::Forward,
        StepDirection::ReverseA,
        StepDirection::ReverseB,
        StepDirection::Alternate,
        StepDirection::Pendulum,
        StepDirection::Random,
        StepDirection::Brownian,
        StepDirection::Eitherway,
    ];
    const WORDS: &'static [&'static str] = &[
        StepDirectionWords::FORWARD,
        StepDirectionWords::REVERSE_A,
        StepDirectionWords::REVERSE_B,
        StepDirectionWords::ALTERNATE,
        StepDirectionWords::PENDULUM,
        StepDirectionWords::RANDOM,
        StepDirectionWords::BROWNIAN,
        StepDirectionWords::EITHERWAY,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each direction's word and the name a page shows it by.
pub static STEP_DIRECTION_NAMES: &[(&str, &str)] = &[
    (StepDirectionWords::FORWARD, labels::MSG_FORWARD_DIRECTION),
    (StepDirectionWords::REVERSE_A, labels::MSG_REVERSE_A_DIRECTION),
    (StepDirectionWords::REVERSE_B, labels::MSG_REVERSE_B_DIRECTION),
    (StepDirectionWords::ALTERNATE, labels::MSG_ALTERNATE_DIRECTION),
    (StepDirectionWords::PENDULUM, labels::MSG_PENDULUM_DIRECTION),
    (StepDirectionWords::RANDOM, labels::MSG_RANDOM_DIRECTION),
    (StepDirectionWords::BROWNIAN, labels::MSG_BROWNIAN_DIRECTION),
    (StepDirectionWords::EITHERWAY, labels::MSG_EITHERWAY_DIRECTION),
];

impl StepDirection {
    /// What the direction does, as a picker says beside its name.
    pub fn description(self) -> &'static str {
        match self {
            StepDirection::Forward => labels::MSG_FORWARD_DIRECTION_SAID,
            StepDirection::ReverseA => labels::MSG_REVERSE_A_DIRECTION_SAID,
            StepDirection::ReverseB => labels::MSG_REVERSE_B_DIRECTION_SAID,
            StepDirection::Alternate => labels::MSG_ALTERNATE_DIRECTION_SAID,
            StepDirection::Pendulum => labels::MSG_PENDULUM_DIRECTION_SAID,
            StepDirection::Random => labels::MSG_RANDOM_DIRECTION_SAID,
            StepDirection::Brownian => labels::MSG_BROWNIAN_DIRECTION_SAID,
            StepDirection::Eitherway => labels::MSG_EITHERWAY_DIRECTION_SAID,
        }
    }

    /// What a direction's word in the file does; None for a word no direction has.
    pub fn description_of(word: &str) -> Option<&'static str> {
        StepDirection::from_word(word).map(StepDirection::description)
    }
}
