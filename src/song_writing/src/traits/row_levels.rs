// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a player's and of the drummer's traits, one for each level of the band, in the order a panel lists them;
//! and the rhythm a style gives each.

use llamatron_strings::labels;

use crate::band::{Intensity, MemberStyle, STATE_COUNT};
use crate::drums::DrumStyle;
use crate::traits::rhythm::{ByLevel, Rhythm};
use crate::traits::TraitRow;

/// Whether a row is always on its panel, or under the panel's heading More.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowPlace {
    Shown,
    UnderMore,
}

/// One row of a panel: a row of the catalog at one level of the band, or at every level for None. A row of a player's
/// part is one of several rows of the catalog, by what the player plays.
#[derive(Debug)]
pub struct RowLevel {
    pub label: &'static str,
    rows: &'static [TraitRow],
    pub level: Option<Intensity>,
    pub(crate) place: RowPlace,
}

/// Two are one where they are one row at one level.
impl PartialEq for RowLevel {
    fn eq(&self, other: &RowLevel) -> bool {
        self.rows == other.rows && self.level == other.level
    }
}

const PART: &[TraitRow] =
    &[TraitRow::BassPart, TraitRow::GuitarPart, TraitRow::KeyboardPart, TraitRow::HornPart];
const RESPONSE: &[TraitRow] = &[TraitRow::Response];
const VOICING: &[TraitRow] = &[TraitRow::Voicing];
const STRUM: &[TraitRow] = &[TraitRow::Strum];
const KICK: &[TraitRow] = &[TraitRow::Kick];
const SNARE: &[TraitRow] = &[TraitRow::Snare];
const CYMBALS: &[TraitRow] = &[TraitRow::Cymbals];
const PERCUSSION: &[TraitRow] = &[TraitRow::Percussion];
const FEEL: &[TraitRow] = &[TraitRow::DrumFeel];
const FILLS: &[TraitRow] = &[TraitRow::Fills];

const fn shown(
    label: &'static str,
    rows: &'static [TraitRow],
    level: Option<Intensity>,
) -> RowLevel {
    RowLevel { label, rows, level, place: RowPlace::Shown }
}

const fn under_more(
    label: &'static str,
    rows: &'static [TraitRow],
    level: Option<Intensity>,
) -> RowLevel {
    RowLevel { label, rows, level, place: RowPlace::UnderMore }
}

/// The rows of a player of the band; a player has those its style gives a rhythm.
pub static PLAYER_ROWS: [RowLevel; 13] = [
    shown(labels::MSG_WIZARD_PART_LABEL, PART, Some(Intensity::Main)),
    shown(labels::MSG_WIZARD_PEAK_PART_LABEL, PART, Some(Intensity::Peak)),
    shown(labels::MSG_WIZARD_RESPONSE_LABEL, RESPONSE, Some(Intensity::Main)),
    shown(labels::MSG_WIZARD_PEAK_RESPONSE_LABEL, RESPONSE, Some(Intensity::Peak)),
    shown(labels::MSG_WIZARD_VOICING_LABEL, VOICING, Some(Intensity::Main)),
    under_more(labels::MSG_WIZARD_QUIET_PART_LABEL, PART, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_PART_LABEL, PART, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_QUIET_RESPONSE_LABEL, RESPONSE, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_RESPONSE_LABEL, RESPONSE, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_QUIET_VOICING_LABEL, VOICING, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_VOICING_LABEL, VOICING, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_PEAK_VOICING_LABEL, VOICING, Some(Intensity::Peak)),
    under_more(labels::MSG_WIZARD_STRUM_LABEL, STRUM, None),
];

/// The rows of the drummer.
pub static DRUMMER_ROWS: [RowLevel; 18] = [
    shown(labels::MSG_WIZARD_FEEL_LABEL, FEEL, None),
    shown(labels::MSG_WIZARD_KICK_LABEL, KICK, Some(Intensity::Main)),
    shown(labels::MSG_WIZARD_SNARE_LABEL, SNARE, Some(Intensity::Main)),
    shown(labels::MSG_WIZARD_CYMBALS_LABEL, CYMBALS, Some(Intensity::Main)),
    shown(labels::MSG_WIZARD_FILLS_LABEL, FILLS, None),
    under_more(labels::MSG_WIZARD_QUIET_KICK_LABEL, KICK, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_KICK_LABEL, KICK, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_PEAK_KICK_LABEL, KICK, Some(Intensity::Peak)),
    under_more(labels::MSG_WIZARD_QUIET_SNARE_LABEL, SNARE, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_SNARE_LABEL, SNARE, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_PEAK_SNARE_LABEL, SNARE, Some(Intensity::Peak)),
    under_more(labels::MSG_WIZARD_QUIET_CYMBALS_LABEL, CYMBALS, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_CYMBALS_LABEL, CYMBALS, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_PEAK_CYMBALS_LABEL, CYMBALS, Some(Intensity::Peak)),
    under_more(labels::MSG_WIZARD_PERCUSSION_LABEL, PERCUSSION, Some(Intensity::Main)),
    under_more(labels::MSG_WIZARD_QUIET_PERCUSSION_LABEL, PERCUSSION, Some(Intensity::Quiet)),
    under_more(labels::MSG_WIZARD_STRONG_PERCUSSION_LABEL, PERCUSSION, Some(Intensity::Strong)),
    under_more(labels::MSG_WIZARD_PEAK_PERCUSSION_LABEL, PERCUSSION, Some(Intensity::Peak)),
];

/// The label of a row of the drummer's, at its first level; empty for a row that is no drummer's.
pub(crate) fn drummer_row_label(row: TraitRow) -> &'static str {
    let first = DRUMMER_ROWS.iter().find(|level| level.is_of(row));
    first.map_or("", |level| level.label)
}

/// Who plays in a band and gives the rows of the catalog their rhythms: a melodic player, or the drummer.
pub trait HasTraitRows {
    /// The rows a panel lists for it.
    fn row_levels(&self) -> &'static [RowLevel];

    /// The rhythms it gives a row of the catalog at each level, the same at each where the row has no levels; None
    /// for a row it has none in.
    fn rhythms_of(&self, row: TraitRow) -> Option<ByLevel<&'static Rhythm>>;

    /// Gives one of its rows a rhythm at one level, or at every level where the row has none.
    fn set_rhythm(&mut self, row: TraitRow, level: Option<Intensity>, rhythm: &'static Rhythm);
}

impl RowLevel {
    /// The row of the catalog this is for a player; None where the player has no such row.
    pub(crate) fn row_of(&self, player: &impl HasTraitRows) -> Option<TraitRow> {
        self.rows.iter().copied().find(|row| player.rhythms_of(*row).is_some())
    }

    /// Whether this is a row of the catalog, at the row's own level.
    pub fn is_of(&self, row: TraitRow) -> bool {
        self.rows.contains(&row)
    }

    /// Whether this is the row at a level of the band that another row is at its own.
    pub(crate) fn is_row_at(&self, other: &RowLevel, level: Intensity) -> bool {
        self.rows == other.rows && self.level == Some(level)
    }

    /// The level's place among a row's rhythms; the first for a row of no levels, which has the same at each.
    pub(crate) fn index(&self) -> usize {
        self.level.map_or(0, Intensity::index)
    }

    /// The level a level's trait follows until a person sets its own: quiet follows main, and strong follows peak.
    pub(crate) fn followed(&self) -> Option<Intensity> {
        match self.level? {
            Intensity::Quiet => Some(Intensity::Main),
            Intensity::Strong => Some(Intensity::Peak),
            Intensity::Main | Intensity::Peak => None,
        }
    }
}

impl HasTraitRows for MemberStyle {
    fn row_levels(&self) -> &'static [RowLevel] {
        &PLAYER_ROWS
    }

    fn rhythms_of(&self, row: TraitRow) -> Option<ByLevel<&'static Rhythm>> {
        match (row, &self.guitar) {
            (TraitRow::Voicing, Some(guitar)) => Some(guitar.voicing),
            (TraitRow::Strum, Some(guitar)) => Some([guitar.strum; STATE_COUNT]),
            _ => (self.part_row() == Some(row)).then_some(self.part),
        }
    }

    fn set_rhythm(&mut self, row: TraitRow, level: Option<Intensity>, rhythm: &'static Rhythm) {
        let at = level.map_or(0, Intensity::index);
        match (row, &mut self.guitar) {
            (TraitRow::Voicing, Some(guitar)) => guitar.voicing[at] = rhythm,
            (TraitRow::Strum, Some(guitar)) => guitar.strum = rhythm,
            _ => self.part[at] = rhythm,
        }
    }
}

impl HasTraitRows for DrumStyle {
    fn row_levels(&self) -> &'static [RowLevel] {
        &DRUMMER_ROWS
    }

    fn rhythms_of(&self, row: TraitRow) -> Option<ByLevel<&'static Rhythm>> {
        Some(match row {
            TraitRow::Kick => self.kick,
            TraitRow::Snare => self.snare,
            TraitRow::Cymbals => self.cymbals,
            TraitRow::Percussion => self.percussion,
            TraitRow::DrumFeel => [self.feel; STATE_COUNT],
            TraitRow::Fills => [self.fills; STATE_COUNT],
            _ => return None,
        })
    }

    fn set_rhythm(&mut self, row: TraitRow, level: Option<Intensity>, rhythm: &'static Rhythm) {
        let at = level.map_or(0, Intensity::index);
        match row {
            TraitRow::Kick => self.kick[at] = rhythm,
            TraitRow::Snare => self.snare[at] = rhythm,
            TraitRow::Cymbals => self.cymbals[at] = rhythm,
            TraitRow::Percussion => self.percussion[at] = rhythm,
            TraitRow::DrumFeel => self.feel = rhythm,
            TraitRow::Fills => self.fills = rhythm,
            _ => {}
        }
    }
}
