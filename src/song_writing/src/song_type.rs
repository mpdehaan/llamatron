// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The types of song (Covach, "Form in Rock Music: A Primer"; de Clercq 2012; Danielsen, *Presence and Pleasure*;
//! Butler, *Unlocking the Groove*): what a song's sections are and where its hook lives. A subgenre names the types
//! its songs are, with shares, and the writers ask for the type, never the genre (WIZ-59.51).

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

/// A type of song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SongType {
    /// A verse and a chorus with chords of their own; the hook in the chorus, most often its first line.
    ContrastingVerseAndChorus,
    /// A verse and a chorus over one progression of chords, set apart by the tune, its register and the band alone.
    VerseAndChorusOneProgression,
    /// One main section whose last line, or first, is the refrain and the hook; a bridge the far contrast.
    VerseAndRefrain,
    /// Three lines of four bars, over and over; the hook the third line, or a riff through all twelve bars.
    TwelveBar,
    /// One or two chords; the groove is the hook, and the tune a chant set in its gaps.
    GrooveAndChant,
    /// Layers entering and leaving over a loop, built toward a drop.
    BuildAndDrop,
    /// Steady layers with small changes, with no great arrival.
    SteadyLayers,
    /// Loops of unequal length evolving under a still harmony, with no blocks and no hook.
    EvolvingLoops,
}

/// Every type of song, each by the name a person sees.
impl ClosedSet for SongType {
    const ALL: &'static [SongType] = &[
        SongType::ContrastingVerseAndChorus,
        SongType::VerseAndChorusOneProgression,
        SongType::VerseAndRefrain,
        SongType::TwelveBar,
        SongType::GrooveAndChant,
        SongType::BuildAndDrop,
        SongType::SteadyLayers,
        SongType::EvolvingLoops,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_SONG_TYPE_VERSE_AND_CHORUS,
        labels::MSG_WIZARD_SONG_TYPE_ONE_PROGRESSION,
        labels::MSG_WIZARD_SONG_TYPE_VERSE_AND_REFRAIN,
        labels::MSG_WIZARD_SONG_TYPE_TWELVE_BAR,
        labels::MSG_WIZARD_SONG_TYPE_GROOVE,
        labels::MSG_WIZARD_SONG_TYPE_BUILD_AND_DROP,
        labels::MSG_WIZARD_SONG_TYPE_STEADY_LAYERS,
        labels::MSG_WIZARD_SONG_TYPE_EVOLVING_LOOPS,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// A group of a style's presets that only some types of song read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PresetGroup {
    /// The tunes of a chorus, and of the verse and the pre-chorus written against it.
    Chorus,
    /// How often a pre-chorus is added.
    PreChorusShare,
    /// The verse that carries a refrain.
    Refrain,
    /// The twelve-bar chorus.
    TwelveBar,
}

impl SongType {
    /// The groups a song of the type is written from, beside the presets every song reads.
    pub fn preset_groups(self) -> &'static [PresetGroup] {
        match self {
            SongType::ContrastingVerseAndChorus | SongType::VerseAndChorusOneProgression => {
                &[PresetGroup::Chorus, PresetGroup::PreChorusShare]
            }
            SongType::VerseAndRefrain => &[PresetGroup::Refrain],
            SongType::TwelveBar => &[PresetGroup::TwelveBar],
            SongType::GrooveAndChant => &[PresetGroup::Chorus],
            SongType::BuildAndDrop | SongType::SteadyLayers | SongType::EvolvingLoops => &[],
        }
    }

    /// Whether a song of the type is written from a group.
    pub(crate) fn reads(self, group: PresetGroup) -> bool {
        self.preset_groups().contains(&group)
    }

    /// Whether the song's hook is a refrain at the end of its verse, with no chorus of its own.
    pub(crate) fn has_refrain(self) -> bool {
        self.reads(PresetGroup::Refrain)
    }

    /// Whether the verse and the chorus are over the same chords.
    pub(crate) fn shares_chords(self) -> bool {
        self == SongType::VerseAndChorusOneProgression
    }

    /// Whether the song has a chorus section of its own, apart from its verse.
    pub fn has_chorus(self) -> bool {
        self.reads(PresetGroup::PreChorusShare)
    }
}
