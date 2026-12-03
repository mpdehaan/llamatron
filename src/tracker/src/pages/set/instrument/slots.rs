// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the fields of an effect block or a Modulators slot.

use llamatron_backend::parts::{Cell, Condition, Control, LayoutItem, Part, Row, Setting};
use llamatron_model::file::data::Data;
use llamatron_names::fill;
use llamatron_strings::{marks, named};

use super::controls::{ControlContext, BLOCK_CELLS};
use super::fields::RateDisplay;
use super::values::text;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::playback::instrument_sound::{condition_holds, Sound};

#[derive(Clone, Copy)]
struct SlotSetting<'a> {
    setting: &'a Setting,
    label: &'a str,
    sound: &'a Sound,
}

#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub list: &'static str,
    pub number: usize,
    pub value: fn(&Sound, usize, &str) -> Data,
}

impl Slot {
    pub(super) fn value(&self, sound: &Sound, key: &str) -> Data {
        (self.value)(sound, self.number, key)
    }

    pub(super) fn holds(&self, condition: &Condition, sound: &Sound) -> bool {
        condition_holds(condition, &|key| self.value(sound, key))
    }
}

impl InstrumentEditor {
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

    pub(super) fn layout_fields(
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
                LayoutItem::LockedWhile(condition, setting) => {
                    let field = if slot.holds(condition, sound) {
                        Self::locked_field(setting, slot)
                    } else {
                        Self::labeled_field(setting, sound, slot, wiring)
                    };
                    fields.push(field);
                }
                LayoutItem::Row(row) => fields.push(Self::row_field(row, sound, slot, wiring)),
            }
        }
        fields
    }

    fn locked_field(setting: &Setting, slot: Slot) -> Field {
        let label = named(setting.label, &[(fill::NUMBER, slot.number.into())]);
        let field = Field::fixed(&label, marks::MSG_BLOCKED_CELL);
        match setting.shown {
            Some(shown) => field.with_label_override(shown),
            None => field,
        }
    }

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
            cells.push(field.pad_value(width));
        }
        let shown_label = named(row.shown_label, &[(fill::TAP, row.place.into())]);
        Field::with_cells(&placed(row.label), cells).with_label_override(&shown_label)
    }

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
            let rate = RateDisplay {
                label,
                value: &value,
                speed: &speed,
                cells: BLOCK_CELLS,
            };
            return wiring.connected(write, Self::rate_field(&rate));
        }
        let place = ControlContext {
            setting,
            label,
            value: &value,
            write,
            cells: BLOCK_CELLS,
        };
        Self::control_field(&place, wiring)
    }
}
