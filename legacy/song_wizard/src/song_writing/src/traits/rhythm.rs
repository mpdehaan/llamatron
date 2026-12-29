// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A rhythm: one exact bar that plays a trait, and what the writers read of it.

use std::fmt;

use llamatron_model::file::constants::file_format::AccompanimentStyle;

use crate::band::{StrokeBar, Way, STATE_COUNT};
use crate::drums::{DrumFeel, DrumPart, FillStyle, KitPieceKind};
use crate::grid::RhythmGrid;
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::{TouchBar, N};
use crate::traits::Trait;

/// A value for each level of the band, quiet to peak.
pub type ByLevel<T> = [T; STATE_COUNT];

/// One exact bar that plays a trait.
pub struct Rhythm {
    /// Its word in a person's choice and in a test's output, its group's file first: "kick.one_and_three".
    pub key: &'static str,
    pub of: &'static Trait,
    /// The name a person sees, where it is no drum's, no Style of the Accompaniment and not its trait's only rhythm.
    pub name: Option<&'static str>,
    pub(crate) played: RhythmContent,
}

/// How wide and how loose a guitarist's strums are, on the Accompaniment's Spread and Loose timing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Strum {
    pub(crate) spread: i64,
    pub(crate) loose_timing: i64,
}

/// What a rhythm is made of, by what plays it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RhythmContent {
    /// A bar of one drum.
    Drum(DrumPart),
    /// The pieces beside the kick, the snare and the cymbal.
    Percussion(&'static [(KitPieceKind, TouchBar)]),
    Fills(FillStyle),
    Feel(DrumFeel),
    /// A guitar's bar of strokes, which an Accompaniment in guitar mode plays.
    Strokes(StrokeBar),
    Strum(Strum),
    /// Which notes of the chord a guitar strikes, as the held figure under its strokes.
    Voicing(Way),
    /// A line of a bar as written, or a held chord that an Accompaniment in keys/band mode turns into a Style.
    Line(Way, Option<AccompanimentStyle>),
    /// The player is out at this level.
    Silent,
}

/// A bar of a drum that rests throughout.
const SILENT_BAR: TouchBar = &[N; EIGHTHS_IN_A_BAR];

/// A rhythm by its key, since the trait it plays leads back to it.
impl fmt::Debug for Rhythm {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        form.write_str(self.key)
    }
}

/// Two rhythms are one where their keys are.
impl PartialEq for Rhythm {
    fn eq(&self, other: &Rhythm) -> bool {
        self.key == other.key
    }
}

impl Rhythm {
    /// The line or the held chord a player plays; None where the rhythm is none, or the player is out.
    pub fn way(&self) -> Option<Way> {
        match self.played {
            RhythmContent::Voicing(way) | RhythmContent::Line(way, _) => Some(way),
            _ => None,
        }
    }

    /// Whether nothing plays: a drum's bar without a stroke, no piece beside the kit, or a player who is out.
    pub fn is_rest(&self) -> bool {
        match self.played {
            RhythmContent::Drum(part) => part.bar.iter().all(Option::is_none),
            RhythmContent::Percussion(pieces) => pieces.is_empty(),
            RhythmContent::Silent => true,
            _ => false,
        }
    }

    /// Whether the player is out, as at a level the style has it silent at.
    pub(crate) fn is_silent(&self) -> bool {
        self.played == RhythmContent::Silent
    }

    /// The one Grid that can play it: its trait's, else the one its bars' steps are written on; None where any can.
    pub(crate) fn required_grid(&self) -> Option<RhythmGrid> {
        let of_its_trait = self.of.offered.as_ref().and_then(|offered| offered.grid);
        of_its_trait.or_else(|| self.drum_bars().into_iter().find_map(RhythmGrid::required_by))
    }

    /// The bar of each drum it strikes; none for a rhythm no drum plays.
    fn drum_bars(&self) -> Vec<TouchBar> {
        match self.played {
            RhythmContent::Drum(part) => vec![part.bar],
            RhythmContent::Percussion(pieces) => pieces.iter().map(|(_, bar)| *bar).collect(),
            _ => Vec::new(),
        }
    }

    /// The steps of each drum's bar and those of them it strikes, by which a list stands in the order of its beats, a
    /// bar before those that add a stroke to it.
    pub(crate) fn struck_steps(&self) -> Vec<(usize, Vec<usize>)> {
        let struck = |bar: TouchBar| {
            let steps = bar.iter().enumerate().filter(|(_, touch)| touch.is_some());
            (bar.len(), steps.map(|(step, _)| step).collect())
        };
        self.drum_bars().into_iter().map(struck).collect()
    }

    /// Whether a Grid can play it.
    pub fn fits(&self, grid: RhythmGrid) -> bool {
        self.required_grid().is_none_or(|required| required == grid)
    }

    /// The Accompaniment's Style that plays the held chord, where one does.
    pub fn style(&self) -> Option<AccompanimentStyle> {
        match self.played {
            RhythmContent::Line(_, style) => style,
            _ => None,
        }
    }

    /// A guitar's bar of strokes; None for any other rhythm.
    pub(crate) fn strokes(&self) -> Option<StrokeBar> {
        match self.played {
            RhythmContent::Strokes(bar) => Some(bar),
            _ => None,
        }
    }

    /// How wide and how loose a guitarist's strums are; None for any other rhythm.
    pub(crate) fn strum(&self) -> Option<Strum> {
        match self.played {
            RhythmContent::Strum(strum) => Some(strum),
            _ => None,
        }
    }

    /// The bar of one drum; a rest for any other rhythm.
    pub(crate) fn drum_part(&self) -> DrumPart {
        match self.played {
            RhythmContent::Drum(part) => part,
            _ => DrumPart { piece: KitPieceKind::Kick, bar: SILENT_BAR, added: None },
        }
    }

    /// The pieces beside the kick, the snare and the cymbal; none for any other rhythm.
    pub(crate) fn pieces(&self) -> &'static [(KitPieceKind, TouchBar)] {
        match self.played {
            RhythmContent::Percussion(pieces) => pieces,
            _ => &[],
        }
    }

    /// Where a drummer sits against the beat; on it for any other rhythm.
    pub(crate) fn feel(&self) -> DrumFeel {
        match self.played {
            RhythmContent::Feel(feel) => feel,
            _ => DrumFeel::default(),
        }
    }

    /// How a drummer fills; down the kit for any other rhythm.
    pub(crate) fn fill_style(&self) -> FillStyle {
        match self.played {
            RhythmContent::Fills(fills) => fills,
            _ => FillStyle::default(),
        }
    }
}
