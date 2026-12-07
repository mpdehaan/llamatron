// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lead's Last chorus field on the song wizard's Band tab (233 A): whether the lead doubles the last chorus's tune
//! an octave below or above, or plays its own part, the octave its instrument fits until a person picks another, Bksp
//! giving it back.

use llamatron_strings::labels;
use llamatron_wizard::chart::Chart;
use llamatron_wizard::last_chorus::{LeadDouble, LEAD_DOUBLES};

use super::marked_choice::MarkedChoice;
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::widgets::controls::from_above::Above;

fn double_name(double: LeadDouble) -> String {
    match double {
        LeadDouble::Below => labels::MSG_WIZARD_DOUBLE_BELOW,
        LeadDouble::Above => labels::MSG_WIZARD_DOUBLE_ABOVE,
        LeadDouble::Off => labels::MSG_WIZARD_DOUBLE_OFF,
    }
    .to_string()
}

/// The way of doubling a person picked, by its name, kept for the player at a place.
fn choose_double(state: &SharedState, player: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let picked = LEAD_DOUBLES
        .iter()
        .copied()
        .find(|double| double_name(*double) == *chosen);
    state.borrow_mut().set_double(player, picked);
}

/// The lead's Last chorus field, where the song has a last chorus.
pub(super) fn double_field(state: &SharedState, chart: &Chart, player: usize) -> Option<Field> {
    let given = chart.subgenre_double(player)?;
    let chosen = chart.band.get(player)?.double;
    let values = LEAD_DOUBLES
        .iter()
        .map(|double| (double_name(*double), double_name(*double)))
        .collect();
    let changed = state.clone();
    let cleared = state.clone();
    let field = MarkedChoice {
        label: labels::MSG_WIZARD_LAST_CHORUS_LABEL,
        above: Above::Subgenre,
        given: double_name(given),
        given_name: double_name(given),
        chosen: chosen.map(double_name),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_double(&changed, player, edit))
    .on_clear(move |_| cleared.borrow_mut().set_double(player, None));
    Some(field)
}
