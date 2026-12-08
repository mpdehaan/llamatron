// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws page, which edits the song's draws.

use llamatron_description::refusal::Refusal;
use llamatron_model::objects::song::Draw;
use llamatron_model::schema::tables::limits::{
    MAX_DRAW_SLOTS, MAX_DRAW_VALUE, MIN_DRAW_SLOTS, MIN_DRAW_VALUE,
};
use llamatron_names::file_format::{DRAW_DIRECTIONS, DRAW_NAMES};
use llamatron_names::fill;
use llamatron_strings::{labels, legends, messages, named};

use crate::fields::controls::number::TypedWith;
use crate::fields::controls::strip::StripControl;
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
use crate::fields::field_page::{Form, FormKeyEntry, Node};
use crate::keybindings::{Binding, DrawsPage as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::screen::themes::{self, Color};

const DEFAULT_SLOT_COUNT: usize = 8;

pub struct DrawsPage;

type DrawChange = Box<dyn FnOnce(&mut Draw) -> Result<(), Refusal>>;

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
    let DrawFields {
        draw,
        lowest,
        highest,
    } = *strip;
    let shown = value.is_none().then(String::new);
    let changed = draw.to_string();
    let cleared = draw.to_string();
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
        divisor: None,
    })
    .with_clear(legends::What::CLEAR)
    .on_change(move |app, change| change_slot(app, &changed, slot, change))
    .on_clear(move |app| write_slot(app, &cleared, slot, None))
}

fn change_draw(app: &mut App, draw: &str, change: DrawChange) {
    let song = app.document.current_song_name().to_string();
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.song_mut(&song) {
            refusal = song.change_draw(draw, change).err();
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

/// A draw's slots, or the starting count of empty slots where it holds none.
fn slots_of(draw: &Draw) -> Vec<Option<i64>> {
    draw.slots()
        .unwrap_or_else(|| vec![None; DEFAULT_SLOT_COUNT])
}

fn resize_slots(draw: &mut Draw, count: usize) -> Result<(), Refusal> {
    let mut slots = slots_of(draw);
    slots.resize(count, None);
    draw.set_slots(Some(slots))
}

fn set_slot(draw: &mut Draw, slot: usize, value: Option<i64>) -> Result<(), Refusal> {
    let mut slots = slots_of(draw);
    if let Some(found) = slots.get_mut(slot) {
        *found = value;
    }
    draw.set_slots(Some(slots))
}

fn write_slot(app: &mut App, draw: &str, slot: usize, value: Option<i64>) {
    change_draw(app, draw, Box::new(move |held| set_slot(held, slot, value)));
}

fn change_direction(app: &mut App, draw: &str, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        let value = (chosen != DRAW_DIRECTIONS[0]).then(|| chosen.clone());
        change_draw(app, draw, Box::new(move |held| held.set_direction(value)));
    }
}

fn change_slot_count(app: &mut App, draw: &str, change: &Edit) {
    if let Edit::Number(count) = change {
        let count = *count as usize;
        change_draw(app, draw, Box::new(move |held| resize_slots(held, count)));
    }
}

#[derive(Clone, Copy)]
enum Bound {
    Lowest,
    Highest,
}

impl Bound {
    fn store(self, draw: &mut Draw, value: Option<i64>) -> Result<(), Refusal> {
        match self {
            Bound::Lowest => draw.set_lowest(value),
            Bound::Highest => draw.set_highest(value),
        }
    }

    fn default_value(self) -> i64 {
        match self {
            Bound::Lowest => MIN_DRAW_VALUE,
            Bound::Highest => MAX_DRAW_VALUE,
        }
    }
}

fn change_bound(app: &mut App, draw: &str, bound: Bound, change: &Edit) {
    if let Edit::Number(number) = change {
        let value = (*number != bound.default_value()).then_some(*number);
        change_draw(app, draw, Box::new(move |held| bound.store(held, value)));
    }
}

fn change_slot(app: &mut App, draw: &str, slot: usize, change: &Edit) {
    if let Edit::Number(number) = change {
        write_slot(app, draw, slot, Some(*number));
    }
}

struct DrawDisplay {
    direction: String,
    slots: Vec<Option<i64>>,
    lowest: i64,
    highest: i64,
    redraws: bool,
}

fn draw_display(app: &App, name: &str) -> DrawDisplay {
    let song = app.document.song();
    let draw = song
        .draws()
        .iter()
        .find(|(found, _)| found == name)
        .map(|(_, draw)| draw);
    let Some(draw) = draw else {
        return DrawDisplay {
            direction: DRAW_DIRECTIONS[0].to_string(),
            slots: vec![None; DEFAULT_SLOT_COUNT],
            lowest: MIN_DRAW_VALUE,
            highest: MAX_DRAW_VALUE,
            redraws: false,
        };
    };
    DrawDisplay {
        direction: draw
            .direction()
            .unwrap_or_else(|| DRAW_DIRECTIONS[0].to_string()),
        slots: slots_of(draw),
        lowest: draw.lowest(),
        highest: draw.highest(),
        redraws: draw.redraws_in_conditions(),
    }
}

fn direction_field(fields: &DrawFields<'_>, direction: &str) -> Field {
    let draw = fields.draw.to_string();
    Field::choice(ChoiceField {
        label: labels::MSG_DRAW_DIRECTION_LABEL,
        choices: DRAW_DIRECTIONS
            .iter()
            .map(|each| each.to_string())
            .collect(),
        current: direction,
        ..ChoiceField::default()
    })
    .on_change(move |app, change| change_direction(app, &draw, change))
}

fn slot_count_field(fields: &DrawFields<'_>, count: usize) -> Field {
    let draw = fields.draw.to_string();
    Field::number(NumberField {
        label: labels::MSG_DRAW_SLOTS_LABEL,
        number: Some(count as i64),
        lowest: Some(MIN_DRAW_SLOTS),
        highest: Some(MAX_DRAW_SLOTS),
        ..NumberField::default()
    })
    .on_change(move |app, change| change_slot_count(app, &draw, change))
}

fn bound_field(fields: &DrawFields<'_>, bound: Bound, value: i64) -> Field {
    let label = match bound {
        Bound::Lowest => labels::MSG_DRAW_VALUE_MIN_LABEL,
        Bound::Highest => labels::MSG_DRAW_VALUE_MAX_LABEL,
    };
    let changed = fields.draw.to_string();
    let cleared = fields.draw.to_string();
    Field::number(NumberField {
        label,
        number: Some(value),
        lowest: Some(MIN_DRAW_VALUE),
        highest: Some(MAX_DRAW_VALUE),
        ..NumberField::default()
    })
    .with_clear(&bound.default_value().to_string())
    .on_change(move |app, change| change_bound(app, &changed, bound, change))
    .on_clear(move |app| change_draw(app, &cleared, Box::new(move |held| bound.store(held, None))))
}

fn redraw_field(fields: &DrawFields<'_>, shown: &DrawDisplay) -> Field {
    let draw = fields.draw.to_string();
    let turned = Some(!shown.redraws).filter(|turned_on| *turned_on);
    Field::toggle(labels::MSG_DRAW_CONDITIONS_REDRAW_LABEL, shown.redraws).on_press(move |app| {
        change_draw(
            app,
            &draw,
            Box::new(move |held| held.set_redraws_in_conditions(turned)),
        );
    })
}

impl DrawsPage {
    fn draw_fields(app: &App, place: usize, name: &str) -> Vec<Field> {
        let shown = draw_display(app, name);
        let fields = DrawFields {
            draw: name,
            lowest: shown.lowest,
            highest: shown.highest,
        };
        let cells = slot_cells(&fields, &shown.slots);
        let lit = app
            .transport
            .draw_places()
            .and_then(|places| places.get(place).copied().flatten());
        let strip = StripControl { cells, lit };
        let strip = Field::row_of_cells(labels::MSG_DRAW_STRIP_LABEL, strip);
        vec![
            direction_field(&fields, &shown.direction),
            slot_count_field(&fields, shown.slots.len()),
            bound_field(&fields, Bound::Lowest, shown.lowest),
            bound_field(&fields, Bound::Highest, shown.highest),
            redraw_field(&fields, &shown),
            strip,
        ]
    }

    fn is_set(app: &App, name: &str) -> bool {
        let song = app.document.song();
        song.draws().iter().any(|(found, draw)| {
            found == name
                && draw
                    .to_data()
                    .as_map()
                    .is_some_and(|pairs| !pairs.is_empty())
        })
    }
}

impl Named for DrawsPage {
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

impl Form for DrawsPage {
    fn form(&self, app: &App) -> Vec<Node> {
        let mut nodes = Vec::new();
        for (place, name) in DRAW_NAMES.iter().enumerate() {
            let is_set = Self::is_set(app, name);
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
