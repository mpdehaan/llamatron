// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The values a Drift moves, each with its word in the file and the label of its row in the Drift's table.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::{
    DriftValue, PatternRowWords, ScaleWords, SongWords, TrackWords,
};

/// A value a Drift moves, one row of its table: a note's velocity, probability or degree, or the scale or root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriftedValue {
    Velocity,
    Probability,
    Degree,
    DegreeRandom,
    Scale,
    ScaleProbability,
    Root,
    RootProbability,
}

impl ClosedSet for DriftedValue {
    const ALL: &'static [DriftedValue] = &[
        DriftedValue::Velocity,
        DriftedValue::Probability,
        DriftedValue::Degree,
        DriftedValue::DegreeRandom,
        DriftedValue::Scale,
        DriftedValue::ScaleProbability,
        DriftedValue::Root,
        DriftedValue::RootProbability,
    ];
    const WORDS: &'static [&'static str] = &[
        TrackWords::VELOCITY,
        PatternRowWords::PROBABILITY,
        PatternRowWords::DEGREE,
        DriftValue::DEGREE_RANDOM,
        SongWords::SCALE,
        DriftValue::SCALE_PROBABILITY,
        ScaleWords::ROOT,
        DriftValue::ROOT_PROBABILITY,
    ];
}

impl DriftedValue {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            DriftedValue::Velocity => labels::MSG_DRIFT_VELOCITY_LABEL,
            DriftedValue::Probability => labels::MSG_DRIFT_PROBABILITY_LABEL,
            DriftedValue::Degree => labels::MSG_DRIFT_DEGREE_LABEL,
            DriftedValue::DegreeRandom => labels::MSG_DRIFT_DEGREE_RANDOM_LABEL,
            DriftedValue::Scale => labels::MSG_DRIFT_SCALE_LABEL,
            DriftedValue::ScaleProbability => labels::MSG_DRIFT_SCALE_PROBABILITY_LABEL,
            DriftedValue::Root => labels::MSG_DRIFT_ROOT_LABEL,
            DriftedValue::RootProbability => labels::MSG_DRIFT_ROOT_PROBABILITY_LABEL,
        }
    }
}
