// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a draw: its slots are shown as their count, which the strip of slots below it fills.

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_model::objects::song::draw_settings::SLOTS;
use llamatron_model::schema::tables::limits::{MAX_DRAW_SLOTS, MIN_DRAW_SLOTS};

use crate::fields::field::{Edit, Field, NumberField};
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{DrawRef, LayoutObjectTarget as _};
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<DrawRef>] =
    &[SettingSpec { build_with: Some(slot_count_field), ..SettingSpec::hints(SLOTS.id()) }];

/// The count of the draw's slots, which adds empty slots at the end or takes the last away.
fn slot_count_field(app: &App, draw: &DrawRef) -> Field {
    let count = app.document.song().draw(&draw.name).slots().len();
    let changed = draw.clone();
    Field::number(NumberField {
        label: SLOTS.label(),
        number: Some(count as i64),
        lowest: Some(MIN_DRAW_SLOTS),
        highest: Some(MAX_DRAW_SLOTS),
        ..NumberField::default()
    })
    .on_change(move |app, change| change_slot_count(app, &changed, change))
}

fn change_slot_count(app: &mut App, draw: &DrawRef, change: &Edit) {
    let counts = WholeKind::between(MIN_DRAW_SLOTS, MAX_DRAW_SLOTS);
    if let Some(count) = change.read_number(app, counts) {
        draw.change(app, |held| held.set_slot_count(Some(count)));
    }
}
