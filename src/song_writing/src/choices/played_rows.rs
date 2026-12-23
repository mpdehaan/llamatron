// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a player or the drummer plays in each of its rows: a style's rhythms with a person's choices laid over them, a
//! level following another's trait, and each rhythm one the song's Grid can play.

use crate::choices::trait_choice::{TraitChoice, TraitChoices};
use crate::grid::RhythmGrid;
use crate::traits::rhythm::{ByLevel, Rhythm};
use crate::traits::row_levels::{HasTraitRows, RowLevel};
use crate::traits::{Trait, TraitRow};

/// One row of a player at one level as the song plays it.
#[derive(Clone, Debug)]
pub struct PlayedRow {
    pub(crate) level: &'static RowLevel,
    /// The row of the catalog it is for this player.
    pub(crate) row: TraitRow,
    /// The label of the row whose trait it follows; None where it plays the style's own.
    pub(crate) followed: Option<&'static str>,
    /// What it plays where a person chooses nothing for it: the followed row's trait, or the style's rhythm.
    pub(crate) unchosen: &'static Rhythm,
    /// What it plays.
    pub(crate) rhythm: &'static Rhythm,
    /// The person's choice as the row shows it: what the Grid can play of it, with the rhythm found for its trait.
    pub(crate) choice: TraitChoice,
}

/// A player's rows being resolved: the player as its style gives it, a person's choices about its rows, each one the
/// Grid can play, and the Grid.
struct RowsInputs<'p, P: HasTraitRows> {
    player: &'p P,
    choices: TraitChoices,
    grid: RhythmGrid,
}

/// Every row of a player's table as the song plays it, None for one the player does not have.
pub(crate) fn played_rows(
    player: &impl HasTraitRows,
    choices: &TraitChoices,
    grid: RhythmGrid,
) -> Vec<Option<PlayedRow>> {
    let inputs = RowsInputs { player, choices: choices.on_grid(grid), grid };
    (0..player.row_levels().len()).map(|place| inputs.played_row(place)).collect()
}

/// A player with the rhythms its rows play in place of its style's.
pub(crate) fn player_with<P: HasTraitRows + Clone>(player: &P, rows: &[Option<PlayedRow>]) -> P {
    let mut played = player.clone();
    for row in rows.iter().flatten() {
        played.set_rhythm(row.row, row.level.level, row.rhythm);
    }
    played
}

impl<P: HasTraitRows> RowsInputs<'_, P> {
    /// The row at a place of the player's table; None where the player does not have it.
    fn played_row(&self, place: usize) -> Option<PlayedRow> {
        let level = &self.player.row_levels()[place];
        let row = level.row_of(self.player)?;
        let marks = self.player.rhythms_of(row)?;
        let followed = self.followed_trait(level, marks[level.index()]);
        let of_trait = followed.map_or(marks[level.index()].of, |(_, of_trait)| of_trait);
        let unchosen = self.rhythm_of(of_trait, level, &marks);
        let choice = self.choices.at(place);
        let of_choice = choice.chosen_trait().map(|chosen| self.rhythm_of(chosen, level, &marks));
        let rhythm = choice.chosen_rhythm().or(of_choice).unwrap_or(unchosen);
        let followed = followed.map(|(label, _)| label);
        Some(PlayedRow { level, row, followed, unchosen, rhythm, choice: choice.playing(rhythm) })
    }

    /// The trait a person chose for the level this one follows, with that level's label; None where the person chose
    /// none there, and where the style has the player silent at this level, since who plays is another choice.
    fn followed_trait(
        &self,
        level: &RowLevel,
        mark: &Rhythm,
    ) -> Option<(&'static str, &'static Trait)> {
        let main = level.followed().filter(|_| !mark.is_silent())?;
        let rows = self.player.row_levels();
        let place = rows.iter().position(|other| other.is_row_at(level, main))?;
        Some((rows[place].label, self.choices.at(place).chosen_trait()?))
    }

    /// The rhythm of a trait at a level, among those the Grid can play: the style's own there, else its own at the
    /// nearest level, the quieter first, else the trait's own for the level, else any of the trait's. The style's own
    /// rhythm stands where the Grid can play none.
    fn rhythm_of(
        &self,
        of_trait: &'static Trait,
        level: &RowLevel,
        marks: &ByLevel<&'static Rhythm>,
    ) -> &'static Rhythm {
        let at = level.index();
        let mut nearest: Vec<(usize, &'static Rhythm)> =
            marks.iter().copied().enumerate().collect();
        nearest.sort_by_key(|(other, _)| other.abs_diff(at));
        let own = of_trait.offered.as_ref().map(|offered| offered.rhythms[at]);
        let mut candidates =
            nearest.into_iter().map(|(_, rhythm)| rhythm).chain(own).chain(of_trait.rhythms());
        candidates
            .find(|rhythm| rhythm.of == of_trait && rhythm.fits(self.grid))
            .unwrap_or(marks[at])
    }
}
