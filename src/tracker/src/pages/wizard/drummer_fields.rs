// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drummer's choices on the song wizard's Drums panel (233 A): the grid the band and drums play on, the swing,
//! the drummer's feel and how the drummer fills, each the subgenre's until a person picks another, Bksp giving it back.

use llamatron_names::fill;
use llamatron_strings::{labels, named};
use llamatron_wizard::chart::{Chart, DrummerChoice};
use llamatron_wizard::drums::{DrumFeel, FillStyle, FEELS, FILL_STYLES};
use llamatron_wizard::grid::{Grid, GRIDS};
use llamatron_wizard::swing::{Swing, SWINGS};

use super::marked_choice::MarkedChoice;
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::widgets::controls::from_above::Above;

fn grid_name(grid: Grid) -> String {
    match grid {
        Grid::Eighths => labels::MSG_WIZARD_GRID_EIGHTHS,
        Grid::Sixteenths => labels::MSG_WIZARD_GRID_SIXTEENTHS,
        Grid::Triplets => labels::MSG_WIZARD_GRID_TRIPLETS,
    }
    .to_string()
}

fn swing_name(swing: Swing) -> String {
    match swing.named() {
        Some((template, percent)) => named(template, &[(fill::NUMBER, percent.into())]),
        None => labels::MSG_WIZARD_STRAIGHT.to_string(),
    }
}

fn feel_name(feel: DrumFeel) -> String {
    match feel {
        DrumFeel::OnTheBeat => labels::MSG_WIZARD_FEEL_ON_THE_BEAT,
        DrumFeel::LaidBack => labels::MSG_WIZARD_FEEL_LAID_BACK,
        DrumFeel::Pushed => labels::MSG_WIZARD_FEEL_PUSHED,
        DrumFeel::SnareBehind => labels::MSG_WIZARD_FEEL_SNARE_BEHIND,
    }
    .to_string()
}

fn fills_name(fills: FillStyle) -> String {
    match fills {
        FillStyle::DownTheKit => labels::MSG_WIZARD_FILLS_DOWN_THE_KIT,
        FillStyle::OneBeatOfSnare => labels::MSG_WIZARD_FILLS_SNARE_ALONE,
        FillStyle::KickKeepsGoing => labels::MSG_WIZARD_FILLS_KICK_GOES_ON,
        FillStyle::TambourineKeepsGoing => labels::MSG_WIZARD_FILLS_TAMBOURINE_GOES_ON,
        FillStyle::BeatOfSilence => labels::MSG_WIZARD_FILLS_BEAT_OF_SILENCE,
    }
    .to_string()
}

/// One of the drummer's choices: its label, the subgenre's value, the person's where chosen, every value, how each is
/// named, and where it is kept in the drummer's choices.
struct DrummerSetting<T: 'static> {
    label: &'static str,
    given: T,
    chosen: Option<T>,
    values: &'static [T],
    name: fn(T) -> String,
    keep: fn(&mut DrummerChoice, Option<T>),
}

/// How one of the drummer's choices is picked: its values, how each is named, and where it is kept.
#[derive(Clone, Copy)]
struct DrummerPick<T: 'static> {
    values: &'static [T],
    name: fn(T) -> String,
    keep: fn(&mut DrummerChoice, Option<T>),
}

impl<T: Copy + PartialEq + 'static> DrummerPick<T> {
    /// The value a person picked, by its name, kept in the drummer's choices.
    fn choose(self, state: &SharedState, edit: &Edit) {
        let Edit::Choice(chosen) = edit else { return };
        let name = self.name;
        let picked = self
            .values
            .iter()
            .copied()
            .find(|value| name(*value) == *chosen);
        state.borrow_mut().set_drummer(self.keep, picked);
    }

    /// The choice given back to the subgenre.
    fn give_back(self, state: &SharedState) {
        state.borrow_mut().set_drummer::<T>(self.keep, None);
    }
}

impl<T: Copy + PartialEq + 'static> DrummerSetting<T> {
    fn field(self, state: &SharedState) -> Field {
        let pick = DrummerPick {
            values: self.values,
            name: self.name,
            keep: self.keep,
        };
        let name = self.name;
        let named_values = self
            .values
            .iter()
            .map(|value| (name(*value), name(*value)))
            .collect();
        let changed = state.clone();
        let cleared = state.clone();
        MarkedChoice {
            label: self.label,
            above: Above::Subgenre,
            given: name(self.given),
            given_name: name(self.given),
            chosen: self.chosen.map(name),
            values: named_values,
        }
        .field()
        .on_change(move |_, edit| pick.choose(&changed, edit))
        .on_clear(move |_| pick.give_back(&cleared))
    }
}

/// The Drums panel's fields: the grid, the swing, the feel and the fills.
pub(super) fn drummer_fields(state: &SharedState, chart: &Chart) -> Vec<Field> {
    let chosen = state.borrow().choices().drummer();
    let subgenre = chart.subgenre;
    vec![
        DrummerSetting {
            label: labels::MSG_WIZARD_GRID_LABEL,
            given: subgenre.grid,
            chosen: chosen.grid,
            values: &GRIDS,
            name: grid_name,
            keep: |drummer, grid| drummer.grid = grid,
        }
        .field(state),
        DrummerSetting {
            label: labels::MSG_WIZARD_SWING_LABEL,
            given: subgenre.swing,
            chosen: chosen.swing,
            values: &SWINGS,
            name: swing_name,
            keep: |drummer, swing| drummer.swing = swing,
        }
        .field(state),
        DrummerSetting {
            label: labels::MSG_WIZARD_FEEL_LABEL,
            given: subgenre.drums.feel,
            chosen: chosen.feel,
            values: &FEELS,
            name: feel_name,
            keep: |drummer, feel| drummer.feel = feel,
        }
        .field(state),
        DrummerSetting {
            label: labels::MSG_WIZARD_FILLS_LABEL,
            given: subgenre.drums.fills,
            chosen: chosen.fills,
            values: &FILL_STYLES,
            name: fills_name,
            keep: |drummer, fills| drummer.fills = fills,
        }
        .field(state),
    ]
}
