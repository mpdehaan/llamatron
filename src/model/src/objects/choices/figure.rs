// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices of the settings of the keys/band styles.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::figures::{
    MSG_CHORD_NOTES_NINTH, MSG_CHORD_NOTES_SEVENTH, MSG_CHORD_NOTES_THREE, MSG_CHORD_NOTES_TWO,
    MSG_FOLLOWS_CHORD, MSG_FOLLOWS_KEY, MSG_FOLLOW_BY_HALF_STEPS, MSG_FOLLOW_BY_SCALE_STEPS,
    MSG_FROM_THE_ROOT, MSG_LEAD_IN_HALF_STEP, MSG_LEAD_IN_OFF, MSG_LEAD_IN_RUN,
    MSG_LEAD_IN_SCALE_STEP, MSG_LOW_NOTES_LEFT_OUT, MSG_LOW_NOTES_PLAYED, MSG_NEAREST,
    MSG_SUBDIVISION_EIGHTHS, MSG_SUBDIVISION_SIXTEENTHS, MSG_SUBDIVISION_TRIPLETS,
};

use crate::file::constants::file_format::FigureWords as Words;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subdivision {
    Eighths,
    Sixteenths,
    Triplets,
}

const EIGHTHS: i64 = 8;
const SIXTEENTHS: i64 = 16;
const TRIPLETS: i64 = 12;

impl ClosedSet for Subdivision {
    const ALL: &'static [Subdivision] =
        &[Subdivision::Eighths, Subdivision::Sixteenths, Subdivision::Triplets];
    const WORDS: &'static [&'static str] = &[Words::EIGHTHS, Words::SIXTEENTHS, Words::TRIPLETS];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl Subdivision {
    pub const fn steps_a_whole_note(self) -> i64 {
        match self {
            Subdivision::Eighths => EIGHTHS,
            Subdivision::Sixteenths => SIXTEENTHS,
            Subdivision::Triplets => TRIPLETS,
        }
    }
}

pub(crate) static SUBDIVISION_NAMES: &[(&str, &str)] = &[
    (Words::EIGHTHS, MSG_SUBDIVISION_EIGHTHS),
    (Words::SIXTEENTHS, MSG_SUBDIVISION_SIXTEENTHS),
    (Words::TRIPLETS, MSG_SUBDIVISION_TRIPLETS),
];

/// How a figure leads into the root of the next chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadIn {
    Off,
    HalfStep,
    ScaleStep,
    Run,
}

impl ClosedSet for LeadIn {
    const ALL: &'static [LeadIn] = &[LeadIn::Off, LeadIn::HalfStep, LeadIn::ScaleStep, LeadIn::Run];
    const WORDS: &'static [&'static str] =
        &[Words::OFF, Words::HALF_STEP, Words::SCALE_STEP, Words::RUN];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

pub(crate) static LEAD_IN_NAMES: &[(&str, &str)] = &[
    (Words::OFF, MSG_LEAD_IN_OFF),
    (Words::HALF_STEP, MSG_LEAD_IN_HALF_STEP),
    (Words::SCALE_STEP, MSG_LEAD_IN_SCALE_STEP),
    (Words::RUN, MSG_LEAD_IN_RUN),
];

/// Seventh and Ninth add those notes only to a chord that has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordNotes {
    Two,
    Three,
    Seventh,
    Ninth,
}

impl ClosedSet for ChordNotes {
    const ALL: &'static [ChordNotes] =
        &[ChordNotes::Two, ChordNotes::Three, ChordNotes::Seventh, ChordNotes::Ninth];
    const WORDS: &'static [&'static str] =
        &[Words::TWO, Words::THREE, Words::SEVENTH, Words::NINTH];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

pub(crate) static CHORD_NOTES_NAMES: &[(&str, &str)] = &[
    (Words::TWO, MSG_CHORD_NOTES_TWO),
    (Words::THREE, MSG_CHORD_NOTES_THREE),
    (Words::SEVENTH, MSG_CHORD_NOTES_SEVENTH),
    (Words::NINTH, MSG_CHORD_NOTES_NINTH),
];

/// Nearest places the notes of each chord as near as it can to those of the chord before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigureVoicing {
    FromRoot,
    Nearest,
}

impl ClosedSet for FigureVoicing {
    const ALL: &'static [FigureVoicing] = &[FigureVoicing::FromRoot, FigureVoicing::Nearest];
    const WORDS: &'static [&'static str] = &[Words::FROM_ROOT, Words::NEAREST];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

pub(crate) static FIGURE_VOICING_NAMES: &[(&str, &str)] =
    &[(Words::FROM_ROOT, MSG_FROM_THE_ROOT), (Words::NEAREST, MSG_NEAREST)];

/// Key plays the key's own chord under every chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigureFollows {
    Chord,
    Key,
}

impl ClosedSet for FigureFollows {
    const ALL: &'static [FigureFollows] = &[FigureFollows::Chord, FigureFollows::Key];
    const WORDS: &'static [&'static str] = &[Words::CHORD, Words::KEY];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

pub(crate) static FIGURE_FOLLOWS_NAMES: &[(&str, &str)] =
    &[(Words::CHORD, MSG_FOLLOWS_CHORD), (Words::KEY, MSG_FOLLOWS_KEY)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LowNotes {
    Played,
    LeftOut,
}

impl ClosedSet for LowNotes {
    const ALL: &'static [LowNotes] = &[LowNotes::Played, LowNotes::LeftOut];
    const WORDS: &'static [&'static str] = &[Words::PLAYED, Words::LEFT_OUT];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

pub(crate) static LOW_NOTES_NAMES: &[(&str, &str)] =
    &[(Words::PLAYED, MSG_LOW_NOTES_PLAYED), (Words::LEFT_OUT, MSG_LOW_NOTES_LEFT_OUT)];

/// How notes move with the chords they follow: along the scale, or by the half steps between the roots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowBy {
    ScaleSteps,
    HalfSteps,
}

impl ClosedSet for FollowBy {
    const ALL: &'static [FollowBy] = &[FollowBy::ScaleSteps, FollowBy::HalfSteps];
    const WORDS: &'static [&'static str] = &[Words::SCALE_STEPS, Words::HALF_STEPS];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

pub(crate) static FOLLOW_BY_NAMES: &[(&str, &str)] = &[
    (Words::SCALE_STEPS, MSG_FOLLOW_BY_SCALE_STEPS),
    (Words::HALF_STEPS, MSG_FOLLOW_BY_HALF_STEPS),
];
