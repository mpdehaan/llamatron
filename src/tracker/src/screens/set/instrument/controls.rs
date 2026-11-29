// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One field for every kind of setting a part describes, whichever tab draws it: a number, a gauge in its unit, a
//! shelf, a toggle, a choice, or a SID time. A tab says only how wide its gauges are.

use llamatron_backend::parts::{Control, Unit};

use super::*;

impl InstrumentEditor {
    /// A setting's field as its control shows it, under a label, its gauges as wide as the tab's cells.
    pub(super) fn control_field(
        control: Control,
        label: &str,
        value: &Data,
        write: Write,
        ids: &mut Ids,
        cells: usize,
    ) -> Field {
        match control {
            Control::Number { .. } | Control::Milliseconds { .. } => {
                Self::number_field(control, label, value, write, ids)
            }
            Control::Gauge { .. } | Control::NarrowPercent { .. } => {
                Self::gauge_field(control, label, value, write, ids, cells)
            }
            Control::Bounded {
                lowest,
                highest,
                unit,
                zero,
            } => {
                // A number with ends is a horizontal gauge, stepped and typed (UX.md, "Settings pages").
                let number = whole(value);
                let value_shown = match zero {
                    Some(zero) if number == 0 => zero.to_string(),
                    _ => named(unit, &[(fill::NUMBER, number.into())]),
                };
                bounded_gauge(
                    ids.at(write),
                    label,
                    number,
                    (lowest, highest),
                    &value_shown,
                )
            }
            Control::SidTime { times, .. } => {
                let rate = whole(value);
                let milliseconds = SID_ATTACK_MS.get(rate as usize).copied().unwrap_or(0) * times;
                let shown = named(
                    synths::MSG_SID_RATE_SHOWN,
                    &[
                        (fill::NUMBER, rate.into()),
                        (fill::MILLISECONDS, milliseconds.into()),
                    ],
                );
                Field::number(
                    ids.at(write),
                    label,
                    Some(rate),
                    Some(0),
                    Some(MAX_SID_RATE),
                    0,
                    Some(shown),
                )
            }
            Control::Shelf { most } => Self::shelf_field(ids.at(write), label, whole(value), most),
            Control::Toggle => Field::toggle(ids.at(write), label, flag(value)),
            Control::Choice { choices, names } => {
                let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
                chosen(ids.at(write), label, choices, &names, &text(value))
            }
            Control::Named { .. }
            | Control::Division { .. }
            | Control::SampleRate { .. }
            | Control::Part => Self::choice_field(control, label, value, write, ids),
            // A Rate drawn where its part's Speed is not read shows its percent alone; a part's tab draws it with
            // the hertz its Speed gives (fields.rs).
            Control::Rate { .. } => {
                let percent = whole(value);
                let most = lfo_speed::MOST_PERCENT as i64;
                let shown = named(
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    &[(fill::NUMBER, percent.into())],
                );
                bounded_gauge(ids.at(write), label, percent, (0, most), &shown)
            }
            Control::Arpeggio => arpeggio_field(ids.at(write), value),
            // Never drawn as one field: its tab draws fields of its own for it.
            Control::ByTab => Field::number(ids.at(write), label, None, None, None, 1, None),
        }
    }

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

    /// A whole number between its ends, typed or stepped: plain, or milliseconds stepped coarser as they grow.
    pub(super) fn number_field(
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

    /// A gauge: a number in its unit between its ends, or a narrow share in a row.
    pub(super) fn gauge_field(
        control: Control,
        label: &str,
        value: &Data,
        write: Write,
        ids: &mut Ids,
        cells: usize,
    ) -> Field {
        let number = whole(value);
        match control {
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
            Control::Gauge {
                lowest,
                highest,
                unit,
            } => {
                let (shown, scale) = unit_shown(unit);
                gauge(
                    ids.at_gauge(write, gauge_strides(unit)),
                    label,
                    number,
                    (lowest, highest),
                    cells,
                    shown,
                    scale,
                )
            }
            _ => Field::number(ids.at(write), label, Some(number), None, None, 0, None),
        }
    }

    /// A choice: of names, the first where the one written is none of them; of the beat's divisions; or of sample
    /// rates.
    pub(super) fn choice_field(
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
}

/// How far [ and ] step a gauge in a unit: times and frequencies coarser as they grow, the rest one at a time.
pub(super) fn gauge_strides(unit: Unit) -> Strides {
    match unit {
        Unit::Milliseconds => TIME_STRIDES,
        Unit::Hertz => HERTZ_STRIDES,
        _ => STEPS_OF_ONE,
    }
}

/// How a gauge in a unit shows its number, and its scale: whether it grows as the ear hears, and what the number is
/// divided by to be shown.
pub(super) fn unit_shown(unit: Unit) -> (&'static str, (bool, i64)) {
    match unit {
        Unit::Milliseconds => (synths::MSG_MILLISECONDS_SHOWN, (true, 1)),
        Unit::TenthMilliseconds => (synths::MSG_TENTH_MILLISECONDS_SHOWN, (true, TENTHS)),
        Unit::TenthCents => (synths::MSG_TENTH_CENTS_SHOWN, (false, TENTHS)),
        Unit::Hertz => (synths::MSG_HERTZ_SHOWN, (true, 1)),
        Unit::Percent => (synths::MSG_SOUND_PERCENT_SHOWN, (false, 1)),
    }
}
