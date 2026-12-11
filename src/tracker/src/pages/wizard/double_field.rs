// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lead's Last chorus field on the song wizard's Band tab (233 A): whether the lead doubles the last chorus's tune
//! an octave below or above, or plays its own part, the octave its instrument fits until a person picks another, Bksp
//! giving it back.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::member::DOUBLE;
use llamatron_song_writing::last_chorus::LeadDouble;

use super::SharedState;
use crate::fields::field::Field;
use crate::fields::marked_choice::MarkedChoice;

/// The lead's Last chorus field, where the song has a last chorus.
pub(super) fn double_field(state: &SharedState, chart: &Chart, player: usize) -> Option<Field> {
    let given = chart.subgenre_double(player)?;
    let chosen = chart.band.get(player)?.double;
    let changed = state.clone();
    let field =
        MarkedChoice::of_set(&DOUBLE, InheritedFrom::Subgenre, (given, chosen), LeadDouble::ALL)
            .writing(move |double| {
                changed.borrow_mut().change_player(player, |own| own.set(&DOUBLE, double));
            });
    Some(field)
}
