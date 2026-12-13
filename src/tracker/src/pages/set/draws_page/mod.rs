// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws page, which edits the song's draws: each draw's settings as their rows say they are drawn, then the strip
//! of its slots.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::DRAW_NAMES;
use llamatron_model::objects::song::draw_settings::{
    CONDITIONS_REDRAW, DIRECTION, HIGHEST, LOWEST, SLOTS,
};
use llamatron_model::objects::song::Draw;
use llamatron_session::document::addresses::DrawRef;
use llamatron_strings::messages;

use crate::fields::controls::number::TypedWith;
use crate::fields::controls::strip::StripControl;
use crate::fields::field::{Clearing, Field, NumberField};
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::field_page::{FieldPageContent, FormKeyEntry, Node};
use crate::fields::settings_target::LayoutObjectTarget as _;
use crate::keybindings::{Binding, DrawsPage as Keys, KeyClass};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

pub(crate) struct DrawsPage;

struct DrawFields<'a> {
    draw: &'a str,
    lowest: i64,
    highest: i64,
}

fn slot_cells(strip: &DrawFields<'_>, slots: &[Option<i64>]) -> Vec<Field> {
    let mut cells = Vec::new();
    for (slot, value) in slots.iter().enumerate() {
        cells.push(slot_cell(strip, slot, *value));
    }
    cells
}

fn slot_cell(strip: &DrawFields<'_>, slot: usize, value: Option<i64>) -> Field {
    let DrawFields { draw, lowest, highest } = *strip;
    let shown = value.is_none().then(String::new);
    let changed = draw.to_string();
    let cleared = draw.to_string();
    let limits = WholeKind::between(lowest, highest);
    Field::number(NumberField {
        label: labels::MSG_DRAW_STRIP_LABEL,
        number: value,
        lowest: Some(lowest),
        highest: Some(highest),
        start: lowest.max(0.min(highest)),
        shown,
        prompt: Some(named(
            messages::MSG_DRAW_SLOT_PROMPT,
            &[
                (fill::NAME, draw.into()),
                (fill::PLACE, (slot + 1).into()),
                (fill::LOWEST, lowest.into()),
                (fill::HIGHEST, highest.into()),
            ],
        )),
        typed_with: TypedWith::SpaceOrEnter,
        strides: None,
    })
    .with_clear(Clearing::Clear)
    .on_change(move |app, change| {
        if let Some(number) = change.read_number(app, limits) {
            write_slot(app, &changed, slot, Some(number));
        }
    })
    .on_clear(move |app| write_slot(app, &cleared, slot, None))
}

fn set_slot(draw: &mut Draw, slot: usize, value: Option<i64>) -> Result<(), ValueError> {
    let mut slots = draw.slots();
    if let Some(found) = slots.get_mut(slot) {
        *found = value;
    }
    draw.set(&SLOTS, Some(slots))
}

fn write_slot(app: &mut App, draw: &str, slot: usize, value: Option<i64>) {
    let draw = DrawRef { name: draw.to_string() };
    draw.change(app, move |held| set_slot(held, slot, value));
}

/// A draw's settings in the order the page shows them, above the strip of its slots.
fn shown_settings() -> Vec<SettingId> {
    vec![DIRECTION.id(), SLOTS.id(), LOWEST.id(), HIGHEST.id(), CONDITIONS_REDRAW.id()]
}

impl DrawsPage {
    fn draw_fields(app: &App, place: usize, name: &str) -> Vec<Field> {
        let target = DrawRef { name: name.to_string() };
        let context = TargetContext { app, target: &target };
        let mut fields: Vec<Field> =
            shown_settings().into_iter().map(|setting| setting_field(setting, &context)).collect();
        let draw = app.session.document.song().draw(name);
        let strip =
            DrawFields { draw: name, lowest: draw.get(&LOWEST), highest: draw.get(&HIGHEST) };
        let cells = slot_cells(&strip, &draw.slots());
        let lit = app
            .session
            .transport
            .draw_places()
            .and_then(|places| places.get(place).copied().flatten());
        let strip = StripControl { cells, lit };
        fields.push(Field::row_of_cells(labels::MSG_DRAW_STRIP_LABEL, strip));
        fields
    }
}

impl HasKeyClass for DrawsPage {
    fn name(&self) -> &'static str {
        "DrawsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for DrawsPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::DRAWS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::DRAWS)
    }
}

impl FieldPageContent for DrawsPage {
    fn form(&self, app: &App) -> Vec<Node> {
        let mut nodes = Vec::new();
        for (place, name) in DRAW_NAMES.iter().enumerate() {
            let is_set = !app.session.document.song().draw(name).is_empty();
            let heading = Field::heading_apart(name, is_set);
            nodes.push(Node::Field(Box::new(heading)));
            nodes.extend(
                Self::draw_fields(app, place, name)
                    .into_iter()
                    .map(|field| Node::Field(Box::new(field))),
            );
        }
        nodes
    }

    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        Some((&Keys::SLOT_LESS, &Keys::SLOT_MORE))
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }
}

static OWN_KEYS: &[FormKeyEntry<DrawsPage>] = &[FormKeyEntry {
    binding: &Keys::TYPE_SLOT,
    when: |_, _, row| row.is_some_and(is_a_strip_of_slots),
    action: |_, _, _| {},
}];

fn is_a_strip_of_slots(row: &Field) -> bool {
    !row.cells().is_empty()
}

#[cfg(test)]
mod tests;
