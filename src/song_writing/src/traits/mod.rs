// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The catalog of traits: every named way of playing the song wizard knows, each declared once in its group's file and
//! listed once in `lists`, with the rhythms that play it. A subgenre's file marks what it has by naming them, and a
//! person picks among them.

pub mod bass;
pub mod chords;
pub mod cymbals;
pub mod drum_feel;
pub mod feel;
pub mod fills;
pub mod given;
pub mod guitar;
pub mod horns;
pub mod keyboard;
pub mod kick;
pub(crate) mod lines;
pub mod lists;
pub mod percussion;
pub mod rhythm;
pub mod riffs;
pub mod row_levels;
pub mod scale;
pub mod second_lines;
pub mod snare;
pub mod solos;
pub mod sound;
mod texts;
pub mod together;
pub mod tune;

use std::fmt;

use crate::grid::RhythmGrid;
use crate::traits::lists::RHYTHMS;
use crate::traits::rhythm::{ByLevel, Rhythm};

/// One trait of the catalog: a named way of playing that is heard in any eight bars where its players play.
pub struct Trait {
    /// Its number in the catalog, by which a test names it.
    pub number: u16,
    /// Its word in a person's choice and in a test's output, its group's file first: "kick.pushed".
    pub key: &'static str,
    pub shape: TraitShape,
    /// What a person sees and hears of it; None for a trait that no rhythm plays yet, which no list offers.
    pub offered: Option<OfferedTrait>,
    /// The traits that come with it where another style takes it.
    pub goes_with: &'static [&'static Trait],
    pub clashes: &'static [Clash],
}

/// A trait by its key, since the traits that go with it may lead back to it.
impl fmt::Debug for Trait {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        form.write_str(self.key)
    }
}

/// Two traits are one where their keys are.
impl PartialEq for Trait {
    fn eq(&self, other: &Trait) -> bool {
        self.key == other.key
    }
}

impl Trait {
    /// Every rhythm that plays the trait, in the order its list shows them.
    pub fn rhythms(&'static self) -> impl Iterator<Item = &'static Rhythm> {
        RHYTHMS.iter().copied().filter(move |rhythm| rhythm.of == self)
    }

    /// Whether more than one rhythm plays it, so that a person has one to pick.
    pub fn has_several_rhythms(&'static self) -> bool {
        self.rhythms().nth(1).is_some()
    }

    /// Whether a Grid can play some rhythm of it.
    pub fn fits(&'static self, grid: RhythmGrid) -> bool {
        self.rhythms().any(|rhythm| rhythm.fits(grid))
    }

    /// The row it is a way of; None for a trait that goes with any other.
    pub fn row(&self) -> Option<TraitRow> {
        match self.shape {
            TraitShape::OneOf(row) => Some(row),
            TraitShape::Switch(_) | TraitShape::HowMuch(_) => None,
        }
    }
}

/// What a trait's row and its list show, and what the trait plays where a style marks none of its rhythms.
pub struct OfferedTrait {
    pub label: &'static str,
    /// What one hears of it, at the foot of its row's list, where the catalog says more than its name.
    pub heard: Option<&'static str>,
    /// Its own rhythm at each level: the one most of its styles play there.
    pub rhythms: ByLevel<&'static Rhythm>,
    /// The one Grid it is heard on, whatever steps its rhythms are written in; None where its rhythms' steps say it.
    pub(crate) grid: Option<RhythmGrid>,
}

/// A trait another cannot stand with, and why.
pub struct Clash {
    pub with: &'static Trait,
    pub reason: &'static str,
}

/// How a person picks a trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraitShape {
    /// One way of a row, which takes the place of the row's others.
    OneOf(TraitRow),
    /// A switch, which goes with any other trait of its subject.
    Switch(Subject),
    /// None, a little or a lot, which goes with any other trait of its subject.
    HowMuch(Subject),
}

/// What a trait that is no way of a row is about: a player, a part of the music, or the whole band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Drums,
    Bass,
    Guitar,
    Keyboard,
    Horns,
    Lead,
    Riff,
    Tune,
    Chords,
    Band,
}

/// The rows: each one thing that is played one way at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraitRow {
    Kick,
    Snare,
    Cymbals,
    Percussion,
    Fills,
    DrumFeel,
    Crashes,
    PlayedBy,
    BassPart,
    GuitarPart,
    Voicing,
    Strum,
    KeyboardPart,
    HornPart,
    Response,
    Riff,
    RiffLength,
    Tune,
    LinePlan,
    TuneStart,
    Contrast,
    AnsweredBy,
    Harmony,
    Solo,
    TuneScale,
    ChordNotes,
    Progression,
    Feel,
    Lean,
    Sound,
    Sounds,
    Effects,
    Moves,
    Room,
    EntersWith,
    Tuning,
    Together,
    PartsAtOnce,
    Loop,
}
