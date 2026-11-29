// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of a numbered slot of one of the sound's lists, an effect block or a Modulators slot, drawn from the
//! description of what the slot holds: each setting by its kind, a setting shown only while its condition holds, and
//! a row of cells.

use llamatron_backend::parts::{Cell, Condition, Control, LayoutItem, Part, Row, Setting};

use super::{
    condition_holds, fill, named, text, Data, Field, Ids, InstrumentEditor, Sound, Write,
    BLOCK_CELLS,
};

/// A numbered item of one of the sound's lists, and how its settings are read: its own, else what its type starts on.
#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub list: &'static str,
    pub number: usize,
    pub value: fn(&Sound, usize, &str) -> Data,
}

impl Slot {
    /// One of the slot's settings.
    pub(super) fn value(&self, sound: &Sound, key: &str) -> Data {
        (self.value)(sound, self.number, key)
    }

    /// Whether a layout's condition holds among the slot's settings.
    pub(super) fn holds(&self, condition: &Condition, sound: &Sound) -> bool {
        condition_holds(condition, &|key| self.value(sound, key))
    }
}

impl InstrumentEditor {
    /// A slot's fields as its type's description lists them, in order, each by its kind.
    pub(super) fn described_fields(
        part: &Part,
        sound: &Sound,
        slot: Slot,
        ids: &mut Ids,
    ) -> Vec<Field> {
        part.settings
            .iter()
            .map(|setting| Self::labeled_field(setting, sound, slot, ids))
            .collect()
    }

    /// A slot's fields by the layout its type's description gives: each item in order, a setting, one shown only while its
    /// condition holds, or a row of cells.
    pub(super) fn laid_out_fields(
        items: &[LayoutItem],
        sound: &Sound,
        slot: Slot,
        ids: &mut Ids,
    ) -> Vec<Field> {
        let mut fields = Vec::new();
        for item in items {
            match item {
                LayoutItem::Setting(setting) => {
                    fields.push(Self::labeled_field(setting, sound, slot, ids));
                }
                LayoutItem::When(condition, setting) => {
                    if slot.holds(condition, sound) {
                        fields.push(Self::labeled_field(setting, sound, slot, ids));
                    }
                }
                LayoutItem::Row(row) => fields.push(Self::row_field(row, sound, slot, ids)),
            }
        }
        fields
    }

    /// A setting as its kind shows it, labeled with its slot's number and its shown label.
    pub(super) fn labeled_field(
        setting: &Setting,
        sound: &Sound,
        slot: Slot,
        ids: &mut Ids,
    ) -> Field {
        let label = named(setting.label, &[(fill::NUMBER, slot.number.into())]);
        let field = Self::described_field(setting, &label, sound, slot, ids);
        match setting.shown {
            Some(shown) => field.with_shown_label(shown),
            None => field,
        }
    }

    /// A row of cells under one label, each cell's label filled with the slot's number and the row's place.
    fn row_field(row: &Row, sound: &Sound, slot: Slot, ids: &mut Ids) -> Field {
        let placed = |label: &str| {
            named(
                label,
                &[
                    (fill::NUMBER, slot.number.into()),
                    (fill::TAP, row.place.into()),
                ],
            )
        };
        let cells: Vec<Field> = row
            .cells
            .iter()
            .map(|cell| match cell {
                Cell::Setting(setting) => {
                    Self::described_field(setting, &placed(setting.label), sound, slot, ids)
                }
                Cell::Either {
                    when,
                    then,
                    then_width,
                    otherwise,
                    otherwise_width,
                } => {
                    let (setting, width) = if slot.holds(when, sound) {
                        (then, then_width)
                    } else {
                        (otherwise, otherwise_width)
                    };
                    Self::described_field(setting, &placed(setting.label), sound, slot, ids)
                        .padded_to(*width)
                }
            })
            .collect();
        let shown_label = named(row.shown_label, &[(fill::TAP, row.place.into())]);
        Field::cells(ids.next(), &placed(row.label), cells)
            .stepped()
            .with_shown_label(&shown_label)
    }

    /// One setting of a slot as its kind shows it, under a label: a Rate at its Speed, or the field its control shows.
    fn described_field(
        setting: &Setting,
        label: &str,
        sound: &Sound,
        slot: Slot,
        ids: &mut Ids,
    ) -> Field {
        let value = slot.value(sound, setting.key);
        let write = Write::Item(slot.list, slot.number, setting.key);
        if let Control::Rate { speed } = setting.control {
            let speed = text(&slot.value(sound, speed));
            return Self::rate_field(label, &value, &speed, ids.at(write), BLOCK_CELLS);
        }
        Self::control_field(setting, label, &value, write, ids, BLOCK_CELLS)
    }
}
