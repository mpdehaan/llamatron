// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a clip plays its patterns in.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::PatternOrderWords;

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

impl ClosedSet for PatternOrder {
    const ALL: &'static [PatternOrder] = &[
        PatternOrder::Forward,
        PatternOrder::ReverseA,
        PatternOrder::ReverseB,
        PatternOrder::Alternate,
        PatternOrder::Pendulum,
        PatternOrder::Random,
        PatternOrder::FirstThenRandom,
    ];
    const WORDS: &'static [&'static str] = &[
        PatternOrderWords::FORWARD,
        PatternOrderWords::REVERSE_A,
        PatternOrderWords::REVERSE_B,
        PatternOrderWords::ALTERNATE,
        PatternOrderWords::PENDULUM,
        PatternOrderWords::RANDOM,
        PatternOrderWords::FIRST_THEN_RANDOM,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each order's word and the name a page shows it by.
pub(crate) static PATTERN_ORDER_NAMES: &[(&str, &str)] = &[
    (PatternOrderWords::FORWARD, labels::MSG_FORWARD_ORDER),
    (PatternOrderWords::REVERSE_A, labels::MSG_REVERSE_A_ORDER),
    (PatternOrderWords::REVERSE_B, labels::MSG_REVERSE_B_ORDER),
    (PatternOrderWords::ALTERNATE, labels::MSG_ALTERNATE_ORDER),
    (PatternOrderWords::PENDULUM, labels::MSG_PENDULUM_ORDER),
    (PatternOrderWords::RANDOM, labels::MSG_RANDOM_ORDER),
    (PatternOrderWords::FIRST_THEN_RANDOM, labels::MSG_FIRST_THEN_RANDOM_ORDER),
];
