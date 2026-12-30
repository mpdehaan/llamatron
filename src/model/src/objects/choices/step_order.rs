// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a pattern plays its steps in.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::{ClosedSet, DescribedSet};
use llamatron_strings::labels;

use crate::file::constants::file_format::StepOrderWords;

/// The order a pattern plays its steps in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepOrder {
    Forward,
    ReverseA,
    ReverseB,
    Alternate,
    Pendulum,
    Random,
    Brownian,
    Eitherway,
}

impl ClosedSet for StepOrder {
    const ALL: &'static [StepOrder] = &[
        StepOrder::Forward,
        StepOrder::ReverseA,
        StepOrder::ReverseB,
        StepOrder::Alternate,
        StepOrder::Pendulum,
        StepOrder::Random,
        StepOrder::Brownian,
        StepOrder::Eitherway,
    ];
    const WORDS: &'static [&'static str] = &[
        StepOrderWords::FORWARD,
        StepOrderWords::REVERSE_A,
        StepOrderWords::REVERSE_B,
        StepOrderWords::ALTERNATE,
        StepOrderWords::PENDULUM,
        StepOrderWords::RANDOM,
        StepOrderWords::BROWNIAN,
        StepOrderWords::EITHERWAY,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each order's word and the name a page shows it by.
pub static STEP_ORDER_NAMES: &[(&str, &str)] = &[
    (StepOrderWords::FORWARD, labels::MSG_FORWARD_STEP_ORDER),
    (StepOrderWords::REVERSE_A, labels::MSG_REVERSE_A_STEP_ORDER),
    (StepOrderWords::REVERSE_B, labels::MSG_REVERSE_B_STEP_ORDER),
    (StepOrderWords::ALTERNATE, labels::MSG_ALTERNATE_STEP_ORDER),
    (StepOrderWords::PENDULUM, labels::MSG_PENDULUM_STEP_ORDER),
    (StepOrderWords::RANDOM, labels::MSG_RANDOM_STEP_ORDER),
    (StepOrderWords::BROWNIAN, labels::MSG_BROWNIAN_STEP_ORDER),
    (StepOrderWords::EITHERWAY, labels::MSG_EITHERWAY_STEP_ORDER),
];

impl DescribedSet for StepOrder {
    fn description(self) -> &'static str {
        match self {
            StepOrder::Forward => labels::MSG_FORWARD_STEP_ORDER_SAID,
            StepOrder::ReverseA => labels::MSG_REVERSE_A_STEP_ORDER_SAID,
            StepOrder::ReverseB => labels::MSG_REVERSE_B_STEP_ORDER_SAID,
            StepOrder::Alternate => labels::MSG_ALTERNATE_STEP_ORDER_SAID,
            StepOrder::Pendulum => labels::MSG_PENDULUM_STEP_ORDER_SAID,
            StepOrder::Random => labels::MSG_RANDOM_STEP_ORDER_SAID,
            StepOrder::Brownian => labels::MSG_BROWNIAN_STEP_ORDER_SAID,
            StepOrder::Eitherway => labels::MSG_EITHERWAY_STEP_ORDER_SAID,
        }
    }
}
