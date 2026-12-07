// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's Drums field on the song wizard's Form tab (233 A): how the drums shape the section, the subgenre's for
//! its kind until a person picks another, Bksp giving it back.

use llamatron_strings::labels;
use llamatron_wizard::chart::Chart;
use llamatron_wizard::writing::section_drums::{DrumShape, DRUM_SHAPES};

use super::marked_choice::MarkedChoice;
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::widgets::controls::from_above::Above;

fn shape_name(shape: DrumShape) -> String {
    match shape {
        DrumShape::Plain => labels::MSG_WIZARD_DRUMS_PLAIN,
        DrumShape::Build => labels::MSG_WIZARD_DRUMS_BUILD,
        DrumShape::DropThenBuild => labels::MSG_WIZARD_DRUMS_DROP_THEN_BUILD,
        DrumShape::HalfTime => labels::MSG_WIZARD_DRUMS_HALF_TIME,
        DrumShape::LayeredIntro => labels::MSG_WIZARD_DRUMS_LAYERED,
        DrumShape::SoloStages => labels::MSG_WIZARD_DRUMS_SOLO_STAGES,
    }
    .to_string()
}

/// The shape a person picked, by its name, kept on the section at a place.
fn choose_shape(state: &SharedState, place: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let picked = DRUM_SHAPES
        .iter()
        .copied()
        .find(|shape| shape_name(*shape) == *chosen);
    state
        .borrow_mut()
        .change_section(place, |own| own.drums = picked);
}

/// The section's drums at a place given back to the subgenre.
fn give_back_shape(state: &SharedState, place: usize) {
    state
        .borrow_mut()
        .change_section(place, |own| own.drums = None);
}

/// The Drums field of the section at a place.
pub(super) fn section_drums_field(
    state: &SharedState,
    chart: &Chart,
    place: usize,
) -> Option<Field> {
    let section = chart.sections.get(place)?;
    let given = DrumShape::given(
        section.part,
        section.bars(),
        chart.subgenre_draws.pre_chorus_drums,
    );
    let values = DRUM_SHAPES
        .iter()
        .map(|shape| (shape_name(*shape), shape_name(*shape)))
        .collect();
    let changed = state.clone();
    let cleared = state.clone();
    let field = MarkedChoice {
        label: labels::MSG_WIZARD_SECTION_DRUMS_LABEL,
        above: Above::Subgenre,
        given: shape_name(given),
        given_name: shape_name(given),
        chosen: section.drums.map(shape_name),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_shape(&changed, place, edit))
    .on_clear(move |_| give_back_shape(&cleared, place));
    Some(field)
}
