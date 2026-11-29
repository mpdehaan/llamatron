// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab: each effect block, its effect's fields drawn from the effect's description, MultiTap's and its
//! analog echo's by their own layout.

use llamatron_backend::parts::{effects, Cell, Condition, Layout, LayoutItem, Part, Row, Setting};

use super::*;

impl InstrumentEditor {
    /// An effect's fields as its description lays them out, in order, each by its kind.
    pub(super) fn described_fields(
        part: &Part,
        sound: &Sound,
        number: usize,
        ids: &mut Ids,
    ) -> Vec<Field> {
        part.settings
            .iter()
            .map(|setting| Self::labeled_field(setting, sound, number, ids))
            .collect()
    }

    /// An effect's fields by the layout its description gives: each item in order, a setting, one shown only while its
    /// condition holds, or a row of cells.
    pub(super) fn laid_out_fields(
        items: &[LayoutItem],
        sound: &Sound,
        number: usize,
        ids: &mut Ids,
    ) -> Vec<Field> {
        let mut fields = Vec::new();
        for item in items {
            match item {
                LayoutItem::Setting(setting) => {
                    fields.push(Self::labeled_field(setting, sound, number, ids));
                }
                LayoutItem::When(condition, setting) => {
                    if holds(condition, sound, number) {
                        fields.push(Self::labeled_field(setting, sound, number, ids));
                    }
                }
                LayoutItem::Row(row) => fields.push(Self::row_field(row, sound, number, ids)),
            }
        }
        fields
    }

    /// A setting as its kind shows it, labeled with its block's number and its shown label.
    fn labeled_field(setting: &Setting, sound: &Sound, number: usize, ids: &mut Ids) -> Field {
        let label = named(setting.label, &[(fill::NUMBER, number.into())]);
        let field = Self::described_field(setting, &label, sound, number, ids);
        match setting.shown {
            Some(shown) => field.with_shown_label(shown),
            None => field,
        }
    }

    /// A row of cells under one label, each cell's label filled with the block's number and the row's place.
    fn row_field(row: &Row, sound: &Sound, number: usize, ids: &mut Ids) -> Field {
        let placed = |label: &str| {
            named(
                label,
                &[(fill::NUMBER, number.into()), (fill::TAP, row.place.into())],
            )
        };
        let cells: Vec<Field> = row
            .cells
            .iter()
            .map(|cell| match cell {
                Cell::Setting(setting) => {
                    Self::described_field(setting, &placed(setting.label), sound, number, ids)
                }
                Cell::Either {
                    when,
                    then,
                    then_width,
                    otherwise,
                    otherwise_width,
                } => {
                    let (setting, width) = if holds(when, sound, number) {
                        (then, then_width)
                    } else {
                        (otherwise, otherwise_width)
                    };
                    Self::described_field(setting, &placed(setting.label), sound, number, ids)
                        .padded_to(*width)
                }
            })
            .collect();
        let shown_label = named(row.shown_label, &[(fill::TAP, row.place.into())]);
        Field::cells(ids.next(), &placed(row.label), cells)
            .stepped()
            .with_shown_label(&shown_label)
    }

    /// One setting of an effect as its kind shows it, under a label: a number, a gauge, a shelf, a toggle or a choice.
    fn described_field(
        setting: &Setting,
        label: &str,
        sound: &Sound,
        number: usize,
        ids: &mut Ids,
    ) -> Field {
        let value = sound.effect_setting(number, setting.key);
        let write = Write::Item(spec::EFFECTS, number, setting.key);
        Self::control_field(setting.control, label, &value, write, ids, BLOCK_CELLS)
    }

    pub(super) fn effects_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let mut columns = Vec::new();
        for number in 1..=EFFECT_BLOCKS as usize {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let chosen_effect = text(&effect(number, spec::EFFECT));
            let offered = effects::offered();
            let choices: Vec<&str> = offered.iter().map(|(name, _)| *name).collect();
            let names: Vec<String> = offered
                .iter()
                .map(|(_, shown)| (*shown).to_string())
                .collect();
            let mut fields = vec![chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::EFFECT)),
                &numbered(effects::texts::MSG_EFFECT_BLOCK_LABEL),
                &choices,
                &names,
                &chosen_effect,
            )];
            if let Some(part) = effects::effect(&chosen_effect) {
                let own = match part.layout {
                    Layout::Items(items) => Self::laid_out_fields(items, sound, number, ids),
                    Layout::InOrder => Self::described_fields(part, sound, number, ids),
                    // An effect block is one column: an effect laid out in columns stands them one under another.
                    Layout::Columns(columns) => columns
                        .iter()
                        .flat_map(|column| Self::laid_out_fields(column.items, sound, number, ids))
                        .collect(),
                };
                fields.extend(own);
                fields.push(Self::labeled_field(&effects::MIX, sound, number, ids));
            }
            let mut column = TabColumn::new(None, fields);
            column.boxed = true;
            columns.push(column);
        }
        let mut tab = Tab::new(synths::MSG_FX_TAB, columns);
        tab.not_ready = not_ready;
        tab
    }
}

/// Whether a layout's condition holds for an effect block: its setting on, or holding a value, or not.
fn holds(condition: &Condition, sound: &Sound, number: usize) -> bool {
    match condition {
        Condition::On(key) => flag_or_on(&sound.effect_setting(number, key)),
        Condition::Is(key, value) => text(&sound.effect_setting(number, key)) == *value,
        Condition::IsNot(key, value) => text(&sound.effect_setting(number, key)) != *value,
    }
}
