// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a clip plays its patterns in.

use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::objects::named_choice::NamedChoice;

/// The order a clip plays its patterns in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternOrder {
    Forward,
    ReverseA,
    ReverseB,
    Alternate,
    Pendulum,
    Random,
    FirstThenRandom,
}

impl NamedChoice for PatternOrder {
    fn every() -> &'static [PatternOrder] {
        &[
            PatternOrder::Forward,
            PatternOrder::ReverseA,
            PatternOrder::ReverseB,
            PatternOrder::Alternate,
            PatternOrder::Pendulum,
            PatternOrder::Random,
            PatternOrder::FirstThenRandom,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            PatternOrder::Forward => file_format::PatternOrderWords::FORWARD,
            PatternOrder::ReverseA => file_format::PatternOrderWords::REVERSE_A,
            PatternOrder::ReverseB => file_format::PatternOrderWords::REVERSE_B,
            PatternOrder::Alternate => file_format::PatternOrderWords::ALTERNATE,
            PatternOrder::Pendulum => file_format::PatternOrderWords::PENDULUM,
            PatternOrder::Random => file_format::PatternOrderWords::RANDOM,
            PatternOrder::FirstThenRandom => file_format::PatternOrderWords::FIRST_THEN_RANDOM,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            PatternOrder::Forward => labels::MSG_FORWARD_ORDER,
            PatternOrder::ReverseA => labels::MSG_REVERSE_A_ORDER,
            PatternOrder::ReverseB => labels::MSG_REVERSE_B_ORDER,
            PatternOrder::Alternate => labels::MSG_ALTERNATE_ORDER,
            PatternOrder::Pendulum => labels::MSG_PENDULUM_ORDER,
            PatternOrder::Random => labels::MSG_RANDOM_ORDER,
            PatternOrder::FirstThenRandom => labels::MSG_FIRST_THEN_RANDOM_ORDER,
        }
    }
}
