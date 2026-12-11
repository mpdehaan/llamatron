// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a pattern plays its steps in.

use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::objects::named_choice::NamedChoice;

/// The order a pattern plays its steps in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl NamedChoice for StepDirection {
    fn every() -> &'static [StepDirection] {
        &[
            StepDirection::Forward,
            StepDirection::ReverseA,
            StepDirection::ReverseB,
            StepDirection::Alternate,
            StepDirection::Pendulum,
            StepDirection::Random,
            StepDirection::Brownian,
            StepDirection::Eitherway,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            StepDirection::Forward => file_format::StepDirectionWords::FORWARD,
            StepDirection::ReverseA => file_format::StepDirectionWords::REVERSE_A,
            StepDirection::ReverseB => file_format::StepDirectionWords::REVERSE_B,
            StepDirection::Alternate => file_format::StepDirectionWords::ALTERNATE,
            StepDirection::Pendulum => file_format::StepDirectionWords::PENDULUM,
            StepDirection::Random => file_format::StepDirectionWords::RANDOM,
            StepDirection::Brownian => file_format::StepDirectionWords::BROWNIAN,
            StepDirection::Eitherway => file_format::StepDirectionWords::EITHERWAY,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            StepDirection::Forward => labels::MSG_FORWARD_DIRECTION,
            StepDirection::ReverseA => labels::MSG_REVERSE_A_DIRECTION,
            StepDirection::ReverseB => labels::MSG_REVERSE_B_DIRECTION,
            StepDirection::Alternate => labels::MSG_ALTERNATE_DIRECTION,
            StepDirection::Pendulum => labels::MSG_PENDULUM_DIRECTION,
            StepDirection::Random => labels::MSG_RANDOM_DIRECTION,
            StepDirection::Brownian => labels::MSG_BROWNIAN_DIRECTION,
            StepDirection::Eitherway => labels::MSG_EITHERWAY_DIRECTION,
        }
    }
}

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
        StepDirection::named(word).map(StepDirection::description)
    }
}
