// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab: each effect block, its effect's fields drawn from the effect's description, MultiTap's and its
//! analog echo's by their own layout.

use llamatron_backend::parts::{
    effects, Cell, Condition, Control, Layout, LayoutItem, Part, Preset, Row, Setting,
};

use super::*;

impl InstrumentEditor {
    /// A shelf: a gauge of decibels from a cut of its most to a lift of its most, halfway at 0 dB, which Bksp brings back,
    /// as wide as the FX blocks' other gauges so that two blocks fit side by side.
    pub(super) fn shelf_field(id: usize, label: &str, decibels: i64, most: i64) -> Field {
        let shown = |decibels: i64| {
            let template = if decibels > 0 {
                synths::MSG_LIFT_DB_SHOWN
            } else {
                synths::MSG_DB_SHOWN
            };
            named(template, &[(fill::NUMBER, decibels.into())])
        };
        let share = (decibels + most) as f64 / (most + most) as f64;
        let bar = gauge_bar(share, BLOCK_CELLS);
        let value = named(
            synths::MSG_SOUND_GAUGE,
            &[
                (spec::GAUGE, bar.as_str().into()),
                (spec::VALUE, shown(decibels).as_str().into()),
            ],
        );
        Field::number(
            id,
            label,
            Some(decibels),
            Some(-most),
            Some(most),
            0,
            Some(value),
        )
        .with_clear(&shown(0))
    }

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
        let shown_label = named_in(labels::MSG_EFFECT_SHOWN_LABELS, setting.label);
        Self::described_field(setting, &label, sound, number, ids).with_shown_label(&shown_label)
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
        match setting.control {
            Control::Number { .. } | Control::Milliseconds { .. } => {
                Self::number_field(setting.control, label, &value, write, ids)
            }
            Control::Percent
            | Control::PercentUpTo { .. }
            | Control::Hertz { .. }
            | Control::NarrowPercent { .. } => {
                Self::gauge_field(setting.control, label, &value, write, ids)
            }
            Control::Shelf { most } => Self::shelf_field(ids.at(write), label, whole(&value), most),
            Control::Toggle => {
                let on = if setting.default == Preset::Flag(true) {
                    flag_or_on(&value)
                } else {
                    flag(&value)
                };
                Field::toggle(ids.at(write), label, on)
            }
            Control::Named { .. } | Control::Division { .. } | Control::SampleRate { .. } => {
                Self::choice_field(setting.control, label, &value, write, ids)
            }
        }
    }

    /// A whole number between its ends, typed or stepped: plain, or milliseconds stepped coarser as they grow.
    fn number_field(
        control: Control,
        label: &str,
        value: &Data,
        write: Write,
        ids: &mut Ids,
    ) -> Field {
        let number = whole(value);
        match control {
            Control::Milliseconds { lowest, highest } => {
                let shown = named(
                    synths::MSG_MILLISECONDS_SHOWN,
                    &[(fill::NUMBER, number.into())],
                );
                let id = ids.at_gauge(write, TIME_STRIDES);
                Field::number(
                    id,
                    label,
                    Some(number),
                    Some(lowest),
                    Some(highest),
                    lowest,
                    Some(shown),
                )
            }
            Control::Number { lowest, highest } => Field::number(
                ids.at(write),
                label,
                Some(number),
                Some(lowest),
                Some(highest),
                lowest,
                None,
            ),
            _ => Field::number(ids.at(write), label, Some(number), None, None, 0, None),
        }
    }

    /// A gauge: a share in percent up to all or to its most, a frequency in hertz, or a narrow share in a row.
    fn gauge_field(
        control: Control,
        label: &str,
        value: &Data,
        write: Write,
        ids: &mut Ids,
    ) -> Field {
        let number = whole(value);
        match control {
            Control::PercentUpTo { most } => {
                Self::percent_gauge(ids.at(write), label, number, most)
            }
            Control::Hertz { lowest, highest } => gauge(
                ids.at_gauge(write, HERTZ_STRIDES),
                label,
                number,
                (lowest, highest),
                BLOCK_CELLS,
                synths::MSG_HERTZ_SHOWN,
                (true, 1),
            ),
            Control::NarrowPercent { cells } => {
                let bar = gauge_bar(number as f64 / MAX_PERCENT as f64, cells);
                let percent = named(
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    &[(fill::NUMBER, number.into())],
                );
                let shown = named(
                    synths::MSG_NARROW_GAUGE,
                    &[
                        (fill::GAUGE, bar.as_str().into()),
                        (fill::VALUE, percent.as_str().into()),
                    ],
                );
                Field::number(
                    ids.at(write),
                    label,
                    Some(number),
                    Some(0),
                    Some(MAX_PERCENT),
                    0,
                    Some(shown),
                )
            }
            _ => Self::percent_gauge(ids.at(write), label, number, MAX_PERCENT),
        }
    }

    /// A choice: of names, the first where the one written is none of them; of the beat's divisions; or of sample
    /// rates.
    fn choice_field(
        control: Control,
        label: &str,
        value: &Data,
        write: Write,
        ids: &mut Ids,
    ) -> Field {
        match control {
            Control::Division { divisions, shown } => {
                let choices: Vec<&str> = divisions.iter().map(|(name, _)| *name).collect();
                chosen(
                    ids.at(write),
                    label,
                    &choices,
                    &names_in(shown, &choices),
                    &text(value),
                )
            }
            Control::SampleRate { rates } => {
                let written: Vec<String> = rates.iter().map(|rate| rate.to_string()).collect();
                let names: Vec<String> = rates.iter().map(|rate| rate_shown(*rate)).collect();
                let choices: Vec<&str> = written.iter().map(String::as_str).collect();
                chosen(
                    ids.at(write),
                    label,
                    &choices,
                    &names,
                    &whole(value).to_string(),
                )
            }
            Control::Named { choices, shown } => {
                let current = text(value);
                let current = if choices.contains(&current.as_str()) {
                    current
                } else {
                    choices[0].to_string()
                };
                chosen(
                    ids.at(write),
                    label,
                    choices,
                    &names_in(shown, choices),
                    &current,
                )
            }
            _ => chosen(ids.at(write), label, &[], &[], &text(value)),
        }
    }

    /// A gauge of a share from none to a most, in percent.
    fn percent_gauge(id: usize, label: &str, percent: i64, most: i64) -> Field {
        gauge(
            id,
            label,
            percent,
            (0, most),
            BLOCK_CELLS,
            synths::MSG_SOUND_PERCENT_SHOWN,
            (false, 1),
        )
    }

    pub(super) fn effects_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        let mut columns = Vec::new();
        for number in 1..=EFFECT_BLOCKS as usize {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let chosen_effect = text(&effect(number, spec::EFFECT));
            let mut fields = vec![chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::EFFECT)),
                &numbered(synths::MSG_EFFECT_BLOCK_LABEL),
                EFFECTS,
                &names_in(labels::MSG_EFFECT_NAMES, EFFECTS),
                &chosen_effect,
            )];
            if let Some(part) = effects::effect(&chosen_effect) {
                let own = match part.layout {
                    Layout::Items(items) => Self::laid_out_fields(items, sound, number, ids),
                    Layout::InOrder => Self::described_fields(part, sound, number, ids),
                };
                fields.extend(own);
                fields.push(
                    gauge(
                        ids.at(Write::Item(spec::EFFECTS, number, spec::MIX)),
                        &numbered(synths::MSG_EFFECT_MIX_LABEL),
                        whole(&effect(number, spec::MIX)),
                        (0, MAX_PERCENT),
                        BLOCK_CELLS,
                        synths::MSG_SOUND_PERCENT_SHOWN,
                        (false, 1),
                    )
                    .with_shown_label(&shown_label(synths::MSG_EFFECT_MIX_LABEL)),
                );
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
