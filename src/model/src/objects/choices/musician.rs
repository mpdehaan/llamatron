// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a Musician plays: how busy, how it gives way to the tune, the beats it accents, how it joins its notes, the
//! range it plays in, and how it plays in a kind of section.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::{ClosedSet, DescribedSet};

use crate::file::constants::file_format::ReadyBarWords;
use crate::objects::generators::constants::generators;
use crate::objects::generators::musician::{
    MSG_NONE_SAID, MSG_OFTEN_SAID, MSG_PLAYS_IN_THE_GAPS_SAID, MSG_SOME_SAID,
};

/// How busy a Musician plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Sparse,
    Light,
    AsWritten,
    Busy,
    VeryBusy,
}

impl ClosedSet for Activity {
    const ALL: &'static [Activity] = &[
        Activity::Sparse,
        Activity::Light,
        Activity::AsWritten,
        Activity::Busy,
        Activity::VeryBusy,
    ];
    const WORDS: &'static [&'static str] = &[
        generators::SPARSE,
        generators::LIGHT,
        generators::AS_WRITTEN,
        generators::BUSY,
        generators::VERY_BUSY,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// How a Musician gives way to the tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GivingWay {
    None,
    Some,
    Often,
    PlaysInTheGaps,
}

impl ClosedSet for GivingWay {
    const ALL: &'static [GivingWay] =
        &[GivingWay::None, GivingWay::Some, GivingWay::Often, GivingWay::PlaysInTheGaps];
    const WORDS: &'static [&'static str] =
        &[generators::NONE, generators::SOME, generators::OFTEN, generators::PLAYS_IN_THE_GAPS];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl DescribedSet for GivingWay {
    fn description(self) -> &'static str {
        match self {
            GivingWay::None => MSG_NONE_SAID,
            GivingWay::Some => MSG_SOME_SAID,
            GivingWay::Often => MSG_OFTEN_SAID,
            GivingWay::PlaysInTheGaps => MSG_PLAYS_IN_THE_GAPS_SAID,
        }
    }
}

/// The beats a Musician accents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentedBeats {
    None,
    Downbeat,
    Backbeat,
    Offbeats,
}

impl ClosedSet for AccentedBeats {
    const ALL: &'static [AccentedBeats] = &[
        AccentedBeats::None,
        AccentedBeats::Downbeat,
        AccentedBeats::Backbeat,
        AccentedBeats::Offbeats,
    ];
    const WORDS: &'static [&'static str] =
        &[generators::NONE, generators::DOWNBEAT, ReadyBarWords::BACKBEAT, generators::OFFBEATS];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(generators::NONE);
}

/// How a Musician joins its notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteLength {
    Short,
    AsWritten,
    Held,
}

impl ClosedSet for NoteLength {
    const ALL: &'static [NoteLength] =
        &[NoteLength::Short, NoteLength::AsWritten, NoteLength::Held];
    const WORDS: &'static [&'static str] =
        &[generators::SHORT, generators::AS_WRITTEN, generators::HELD];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The range a Musician plays in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayingRange {
    Low,
    AsWritten,
    High,
}

impl ClosedSet for PlayingRange {
    const ALL: &'static [PlayingRange] =
        &[PlayingRange::Low, PlayingRange::AsWritten, PlayingRange::High];
    const WORDS: &'static [&'static str] =
        &[generators::LOW, generators::AS_WRITTEN, generators::HIGH];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// How a Musician plays in a kind of section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionForm {
    Whole,
    Softer,
    Thinned,
    HeadOnly,
    Muted,
    Hits,
}

impl ClosedSet for SectionForm {
    const ALL: &'static [SectionForm] = &[
        SectionForm::Whole,
        SectionForm::Softer,
        SectionForm::Thinned,
        SectionForm::HeadOnly,
        SectionForm::Muted,
        SectionForm::Hits,
    ];
    const WORDS: &'static [&'static str] = &[
        generators::WHOLE,
        generators::SOFTER,
        generators::THINNED,
        generators::HEAD_ONLY,
        generators::MUTED,
        generators::HITS,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}
