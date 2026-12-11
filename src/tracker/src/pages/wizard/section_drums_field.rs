// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's Drums field on the song wizard's Form tab (233 A): how the drums shape the section, the subgenre's for
//! its kind until a person picks another, Bksp giving it back.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::section::DRUMS;
use llamatron_song_writing::writing::section_drums::DrumShape;

use super::SharedState;
use crate::fields::field::Field;
use crate::fields::marked_choice::MarkedChoice;

/// The Drums field of the section at a place.
pub(super) fn section_drums_field(
    state: &SharedState,
    chart: &Chart,
    place: usize,
) -> Option<Field> {
    let section = chart.sections.get(place)?;
    let given =
        DrumShape::given(section.part, section.bars(), chart.subgenre_draws.pre_chorus_drums);
    let changed = state.clone();
    let field = MarkedChoice::of_set(
        &DRUMS,
        InheritedFrom::Subgenre,
        (given, section.drums),
        DrumShape::ALL,
    )
    .writing(move |shape| changed.borrow_mut().change_section(place, |own| own.set(&DRUMS, shape)));
    Some(field)
}
