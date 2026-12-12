// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a Musician plays: the player it is, how busy, how it gives way to the tune, the beats it accents, how it joins
//! its notes, the range it plays in, and how it plays in a kind of section.

use llamatron_core::editing::word::ClosedSet;

use crate::file::constants::file_format::ReadyBarWords;
use crate::objects::generators::constants::generators;

/// The player a Musician is in a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BandPlayer {
    RhythmGuitarist,
    Bassist,
    Drummer,
    BackingPiano,
    BackingOrgan,
    BackingSynth,
    LeadGuitarist,
    LeadOrgan,
    LeadPiano,
    LeadSynth,
    AnsweringPlayer,
    BackupSingers,
    HornSection,
    StringSection,
    Percussionist,
}

impl ClosedSet for BandPlayer {
    const ALL: &'static [BandPlayer] = &[
        BandPlayer::RhythmGuitarist,
        BandPlayer::Bassist,
        BandPlayer::Drummer,
        BandPlayer::BackingPiano,
        BandPlayer::BackingOrgan,
        BandPlayer::BackingSynth,
        BandPlayer::LeadGuitarist,
        BandPlayer::LeadOrgan,
        BandPlayer::LeadPiano,
        BandPlayer::LeadSynth,
        BandPlayer::AnsweringPlayer,
        BandPlayer::BackupSingers,
        BandPlayer::HornSection,
        BandPlayer::StringSection,
        BandPlayer::Percussionist,
    ];
    const WORDS: &'static [&'static str] = &[
        generators::RHYTHM_GUITARIST,
        generators::BASSIST,
        generators::DRUMMER,
        generators::BACKING_PIANO,
        generators::BACKING_ORGAN,
        generators::BACKING_SYNTH,
        generators::LEAD_GUITARIST,
        generators::LEAD_ORGAN,
        generators::LEAD_PIANO,
        generators::LEAD_SYNTH,
        generators::ANSWERING_PLAYER,
        generators::BACKUP_SINGERS,
        generators::HORN_SECTION,
        generators::STRING_SECTION,
        generators::PERCUSSIONIST,
    ];
}

impl BandPlayer {
    /// Whether it plays pitches: every player but a drummer and a percussionist does.
    pub fn plays_pitches(self) -> bool {
        !matches!(self, BandPlayer::Drummer | BandPlayer::Percussionist)
    }

    /// Whether it plays an organ.
    pub fn plays_organ(self) -> bool {
        matches!(self, BandPlayer::BackingOrgan | BandPlayer::LeadOrgan)
    }

    /// How it gives way to the tune where its Musician leaves that out.
    pub(crate) fn giving_way(self) -> GivingWay {
        match self {
            BandPlayer::Bassist | BandPlayer::Drummer | BandPlayer::Percussionist => {
                GivingWay::None
            }
            BandPlayer::LeadGuitarist
            | BandPlayer::LeadOrgan
            | BandPlayer::LeadPiano
            | BandPlayer::LeadSynth
            | BandPlayer::AnsweringPlayer => GivingWay::PlaysInTheGaps,
            _ => GivingWay::Some,
        }
    }

    /// How it joins its notes where its Musician leaves that out.
    pub(crate) fn note_length(self) -> NoteLength {
        match self {
            BandPlayer::BackingOrgan
            | BandPlayer::BackingSynth
            | BandPlayer::LeadOrgan
            | BandPlayer::BackupSingers
            | BandPlayer::StringSection => NoteLength::Held,
            BandPlayer::HornSection => NoteLength::Short,
            _ => NoteLength::AsWritten,
        }
    }
}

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
}

/// How a Musician joins its notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteLength {
    AsWritten,
    Held,
    Short,
}

impl ClosedSet for NoteLength {
    const ALL: &'static [NoteLength] =
        &[NoteLength::AsWritten, NoteLength::Held, NoteLength::Short];
    const WORDS: &'static [&'static str] =
        &[generators::AS_WRITTEN, generators::HELD, generators::SHORT];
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
}
