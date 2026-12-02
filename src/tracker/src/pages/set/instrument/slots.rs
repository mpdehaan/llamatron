// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of a numbered slot of one of the sound's lists, an effect block or a Modulators slot, drawn from the
//! description of what the slot holds: each setting by its kind, a setting shown only while its condition holds, and
//! a row of cells.

use llamatron_backend::parts::{Cell, Condition, Control, LayoutItem, Part, Row, Setting};
use llamatron_model::file::data::Data;
use llamatron_names::fill;
use llamatron_strings::named;

use super::controls::{ControlPlace, BLOCK_CELLS};
use super::fields::{condition_holds, RateShown};
use super::values::text;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::playback::instrument_sound::Sound;

/// One setting of a slot as it is shown: the setting, the label it is shown under, and the sound it is read from.
#[derive(Clone, Copy)]
struct SlotSetting<'a> {
    setting: &'a Setting,
    label: &'a str,
    sound: &'a Sound,
}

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
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        part.settings
            .iter()
            .map(|setting| Self::labeled_field(setting, sound, slot, wiring))
            .collect()
    }

    /// A slot's fields by the layout its type's description gives: each item in order, a setting, one shown only while its
    /// condition holds, or a row of cells.
    pub(super) fn laid_out_fields(
        items: &[LayoutItem],
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let mut fields = Vec::new();
        for item in items {
            match item {
                LayoutItem::Setting(setting) => {
                    fields.push(Self::labeled_field(setting, sound, slot, wiring));
                }
                LayoutItem::When(condition, setting) => {
                    if slot.holds(condition, sound) {
                        fields.push(Self::labeled_field(setting, sound, slot, wiring));
                    }
                }
                LayoutItem::Row(row) => fields.push(Self::row_field(row, sound, slot, wiring)),
            }
        }
        fields
    }

    /// A setting as its kind shows it, labeled with its slot's number and its shown label.
    pub(super) fn labeled_field(
        setting: &Setting,
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> Field {
        let label = named(setting.label, &[(fill::NUMBER, slot.number.into())]);
        let shown = SlotSetting {
            setting,
            label: &label,
            sound,
        };
        let field = Self::described_field(&shown, slot, wiring);
        match setting.shown {
            Some(shown) => field.with_label_override(shown),
            None => field,
        }
    }

    /// A row of cells under one label, each cell's label filled with the slot's number and the row's place.
    fn row_field(row: &Row, sound: &Sound, slot: Slot, wiring: &mut Wiring) -> Field {
        let placed = |label: &str| {
            named(
                label,
                &[
                    (fill::NUMBER, slot.number.into()),
                    (fill::TAP, row.place.into()),
                ],
            )
        };
        let mut cells = Vec::new();
        for cell in row.cells {
            let (setting, width) = Self::cell_setting(cell, sound, slot);
            let label = placed(setting.label);
            let shown = SlotSetting {
                setting,
                label: &label,
                sound,
            };
            let field = Self::described_field(&shown, slot, wiring);
            cells.push(field.padded_to(width));
        }
        let shown_label = named(row.shown_label, &[(fill::TAP, row.place.into())]);
        Field::cells(&placed(row.label), cells)
            .with_steppable_cells()
            .with_label_override(&shown_label)
    }

    /// The setting a row's cell shows, and the width it is padded to: a plain cell's own at no width, or the one of a
    /// pair its condition picks, at that one's width.
    fn cell_setting<'a>(cell: &'a Cell, sound: &Sound, slot: Slot) -> (&'a Setting, usize) {
        match cell {
            Cell::Setting(setting) => (setting, 0),
            Cell::Either {
                when,
                then,
                then_width,
                otherwise,
                otherwise_width,
            } => {
                if slot.holds(when, sound) {
                    (then, *then_width)
                } else {
                    (otherwise, *otherwise_width)
                }
            }
        }
    }

    /// One setting of a slot as its kind shows it, under its label: a Rate at its Speed, or the field its control shows.
    fn described_field(shown: &SlotSetting<'_>, slot: Slot, wiring: &mut Wiring) -> Field {
        let SlotSetting {
            setting,
            label,
            sound,
        } = *shown;
        let value = slot.value(sound, setting.key);
        let write = Write::Item(slot.list, slot.number, setting.key);
        if let Control::Rate { speed } = setting.control {
            let speed = text(&slot.value(sound, speed));
            let rate = RateShown {
                label,
                value: &value,
                speed: &speed,
                cells: BLOCK_CELLS,
            };
            return wiring.wired(write, Self::rate_field(&rate));
        }
        let place = ControlPlace {
            setting,
            label,
            value: &value,
            write,
            cells: BLOCK_CELLS,
        };
        Self::control_field(&place, wiring)
    }
}
