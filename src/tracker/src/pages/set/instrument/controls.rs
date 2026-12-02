// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One field for every kind of setting a part describes, whichever tab draws it: a number, a gauge in its unit, a
//! shelf, a toggle, a choice, or a SID time. A tab says only how wide its gauges are.

use llamatron_backend::parts::synth::speeds as lfo_speed;
use llamatron_backend::parts::{Control, Preset, Setting, Unit};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_SID_RATE;
use llamatron_names::fill;
use llamatron_strings::{named, synths};

use super::values::{
    arpeggio_field, chosen, flag, names_in, rate_text, text, HERTZ_STRIDES, TIME_STRIDES,
};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::controls::number::{Strides, STEPS_OF_ONE};
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::{bounded_gauge, gauge, Bounded};
use crate::tables::sounds::SID_ATTACK_MS;
use crate::widgets::controls::horizontal_gauge::{Breadth, Growth, HorizontalGauge, WordedGauge};

/// The cells a gauge takes in a block one column wide, as an effect's.
pub(super) const BLOCK_CELLS: usize = 8;
/// The whole of a setting held as a share in percent.
const MAX_PERCENT: i64 = 100;
/// How many of a setting's steps make one of its unit, where it is held in tenths.
const TENTHS: i64 = 10;

/// Where a setting's field stands: the setting, the label it is shown under, its value, what it writes, and how many
/// cells its tab's gauges take.
#[derive(Clone, Copy)]
pub(super) struct ControlPlace<'a> {
    pub setting: &'a Setting,
    pub label: &'a str,
    pub value: &'a Data,
    pub write: Write,
    pub cells: usize,
}

impl InstrumentEditor {
    /// A setting's field as its control shows it, under its label, its gauges as wide as the tab's cells.
    pub(super) fn control_field(place: &ControlPlace<'_>, wiring: &mut Wiring) -> Field {
        let ControlPlace {
            label,
            value,
            write,
            ..
        } = *place;
        let control = place.setting.control;
        match control {
            Control::Number { .. } | Control::Milliseconds { .. } => {
                Self::number_field(place, wiring)
            }
            Control::Gauge { .. } | Control::NarrowPercent { .. } => {
                Self::gauge_field(place, wiring)
            }
            Control::Bounded { .. } => {
                wiring.wired(write, Self::bounded_field(control, label, value))
            }
            Control::SidTime { times, .. } => {
                wiring.wired(write, Self::sid_time_field(times, label, value))
            }
            Control::Shelf { most } => wiring.wired(
                write,
                Self::shelf_field(label, value.as_i64().unwrap_or(0), most),
            ),
            Control::Toggle => wiring.wired(write, Field::toggle(label, flag(value))),
            Control::Choice { choices, names } => {
                let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
                wiring.wired(write, chosen(label, choices, &names, &text(value)))
            }
            Control::Named { .. }
            | Control::Division { .. }
            | Control::SampleRate { .. }
            | Control::Part => Self::choice_field(place, wiring),
            // A Rate drawn where its part's Speed is not read shows its percent alone; a part's tab draws it with
            // the hertz its Speed gives (fields.rs).
            Control::Rate { .. } => {
                let percent = value.as_i64().unwrap_or(0);
                let most = lfo_speed::MOST_PERCENT as i64;
                let shown = named(
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    &[(fill::NUMBER, percent.into())],
                );
                let rate = Bounded {
                    number: percent,
                    lowest: 0,
                    highest: most,
                    value: &shown,
                };
                wiring.wired(write, bounded_gauge(label, &rate))
            }
            Control::Arpeggio => wiring.wired(write, arpeggio_field(value)),
            // Never drawn as one field: its tab draws fields of its own for it.
            Control::ByTab | Control::Gauges { .. } => wiring.wired(
                write,
                Field::number(NumberField {
                    label,
                    start: 1,
                    ..NumberField::default()
                }),
            ),
            Control::Scaled { .. } => wiring.wired(write, Self::scaled_field(place)),
            Control::TimeOrOff { .. } => wiring.wired(write, Self::time_or_off_field(place)),
        }
    }

    /// A number with ends drawn as a horizontal gauge, stepped and typed (UX_DRAWING.md, "Settings pages"), shown in its unit
    /// or by its word at zero.
    fn bounded_field(control: Control, label: &str, value: &Data) -> Field {
        let Control::Bounded {
            lowest,
            highest,
            unit,
            zero,
        } = control
        else {
            return Field::number(NumberField {
                label,
                ..NumberField::default()
            });
        };
        let number = value.as_i64().unwrap_or(0);
        let value_shown = match zero {
            Some(zero) if number == 0 => zero.to_string(),
            _ => named(unit, &[(fill::NUMBER, number.into())]),
        };
        let bounded = Bounded {
            number,
            lowest,
            highest,
            value: &value_shown,
        };
        bounded_gauge(label, &bounded)
    }

    /// A rate of the SID chip's envelope, shown with the milliseconds it takes, a number of times the chip's attack.
    fn sid_time_field(times: i64, label: &str, value: &Data) -> Field {
        let rate = value.as_i64().unwrap_or(0);
        let milliseconds = SID_ATTACK_MS.get(rate as usize).copied().unwrap_or(0) * times;
        let shown = named(
            synths::MSG_SID_RATE_SHOWN,
            &[
                (fill::NUMBER, rate.into()),
                (fill::MILLISECONDS, milliseconds.into()),
            ],
        );
        Field::number(NumberField {
            label,
            number: Some(rate),
            lowest: Some(0),
            highest: Some(MAX_SID_RATE),
            shown: Some(shown),
            ..NumberField::default()
        })
    }

    /// A number drawn as a gauge of the tab's cells, shown in its unit once divided by its divisor; typing starts from
    /// the setting's default, such as a weighting's middle.
    fn scaled_field(place: &ControlPlace<'_>) -> Field {
        let label = place.label;
        let Control::Scaled {
            lowest,
            highest,
            unit,
            divisor,
        } = place.setting.control
        else {
            return Field::number(NumberField {
                label,
                ..NumberField::default()
            });
        };
        let number = place.value.as_i64().unwrap_or(0);
        let scaled = HorizontalGauge {
            number,
            lowest,
            highest,
            cells: place.cells,
            unit,
            growth: Growth::Even,
            divisor,
        };
        let start = match place.setting.default {
            Preset::Whole(default) => default,
            _ => lowest,
        };
        Field::number(NumberField {
            label,
            number: Some(number),
            lowest: Some(lowest),
            highest: Some(highest),
            start,
            shown: Some(scaled.shown()),
            ..NumberField::default()
        })
    }

    /// A time in milliseconds up to its highest drawn as a gauge growing finer near none, shown by its word at none.
    fn time_or_off_field(place: &ControlPlace<'_>) -> Field {
        let ControlPlace {
            label,
            value,
            cells,
            ..
        } = *place;
        let Control::TimeOrOff { highest, off } = place.setting.control else {
            return Field::number(NumberField {
                label,
                ..NumberField::default()
            });
        };
        let milliseconds = value.as_i64().unwrap_or(0);
        if milliseconds > 0 {
            let time = HorizontalGauge {
                number: milliseconds,
                lowest: 0,
                highest,
                cells,
                unit: synths::MSG_MILLISECONDS_SHOWN,
                growth: Growth::Logarithmic,
                divisor: 1,
            };
            return gauge(label, &time);
        }
        let none = WordedGauge {
            share: 0.0,
            cells,
            value: off,
            breadth: Breadth::Field,
        };
        let shown = none.shown();
        Field::number(NumberField {
            label,
            number: Some(0),
            lowest: Some(0),
            highest: Some(highest),
            shown: Some(shown),
            ..NumberField::default()
        })
    }

    /// A shelf: a gauge of decibels from a cut of its most to a lift of its most, halfway at 0 dB, which Bksp brings back,
    /// as wide as the FX blocks' other gauges so that two blocks fit side by side.
    pub(super) fn shelf_field(label: &str, decibels: i64, most: i64) -> Field {
        let shown = |decibels: i64| {
            let template = if decibels > 0 {
                synths::MSG_LIFT_DB_SHOWN
            } else {
                synths::MSG_DB_SHOWN
            };
            named(template, &[(fill::NUMBER, decibels.into())])
        };
        let share = (decibels + most) as f64 / (most + most) as f64;
        let level = shown(decibels);
        let shelf = WordedGauge {
            share,
            cells: BLOCK_CELLS,
            value: &level,
            breadth: Breadth::Field,
        };
        let value = shelf.shown();
        Field::number(NumberField {
            label,
            number: Some(decibels),
            lowest: Some(-most),
            highest: Some(most),
            shown: Some(value),
            ..NumberField::default()
        })
        .with_clear(&shown(0))
    }

    /// A whole number between its ends, typed or stepped: plain, or milliseconds stepped coarser as they grow.
    pub(super) fn number_field(place: &ControlPlace<'_>, wiring: &mut Wiring) -> Field {
        let ControlPlace {
            label,
            value,
            write,
            ..
        } = *place;
        let control = place.setting.control;
        let number = value.as_i64().unwrap_or(0);
        match control {
            Control::Milliseconds { lowest, highest } => {
                let shown = named(
                    synths::MSG_MILLISECONDS_SHOWN,
                    &[(fill::NUMBER, number.into())],
                );
                wiring.wired(
                    write,
                    Field::number(NumberField {
                        label,
                        number: Some(number),
                        lowest: Some(lowest),
                        highest: Some(highest),
                        start: lowest,
                        shown: Some(shown),
                        ..NumberField::default()
                    })
                    .with_strides(TIME_STRIDES),
                )
            }
            Control::Number { lowest, highest } => wiring.wired(
                write,
                Field::number(NumberField {
                    label,
                    number: Some(number),
                    lowest: Some(lowest),
                    highest: Some(highest),
                    start: lowest,
                    ..NumberField::default()
                }),
            ),
            _ => wiring.wired(
                write,
                Field::number(NumberField {
                    label,
                    number: Some(number),
                    ..NumberField::default()
                }),
            ),
        }
    }

    /// A gauge: a number in its unit between its ends, or a narrow share in a row.
    fn gauge_field(place: &ControlPlace<'_>, wiring: &mut Wiring) -> Field {
        let ControlPlace {
            label,
            value,
            write,
            cells,
            ..
        } = *place;
        let number = value.as_i64().unwrap_or(0);
        match place.setting.control {
            Control::NarrowPercent { cells } => {
                let percent = named(
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    &[(fill::NUMBER, number.into())],
                );
                let narrow = WordedGauge {
                    share: number as f64 / MAX_PERCENT as f64,
                    cells,
                    value: &percent,
                    breadth: Breadth::InARow,
                };
                let shown = narrow.shown();
                wiring.wired(
                    write,
                    Field::number(NumberField {
                        label,
                        number: Some(number),
                        lowest: Some(0),
                        highest: Some(MAX_PERCENT),
                        shown: Some(shown),
                        ..NumberField::default()
                    }),
                )
            }
            Control::Gauge {
                lowest,
                highest,
                unit,
            } => {
                let shown = unit_display(unit);
                let measured = HorizontalGauge {
                    number,
                    lowest,
                    highest,
                    cells,
                    unit: shown.template,
                    growth: shown.growth,
                    divisor: shown.divisor,
                };
                wiring.wired(
                    write,
                    gauge(label, &measured).with_strides(gauge_strides(unit)),
                )
            }
            _ => wiring.wired(
                write,
                Field::number(NumberField {
                    label,
                    number: Some(number),
                    ..NumberField::default()
                }),
            ),
        }
    }

    /// A choice: of names, the first where the one written is none of them; of the beat's divisions; or of sample
    /// rates.
    pub(super) fn choice_field(place: &ControlPlace<'_>, wiring: &mut Wiring) -> Field {
        let ControlPlace {
            label,
            value,
            write,
            ..
        } = *place;
        let control = place.setting.control;
        match control {
            Control::Division { divisions, shown } => {
                let choices: Vec<&str> = divisions.iter().map(|(name, _)| *name).collect();
                wiring.wired(
                    write,
                    chosen(label, &choices, &names_in(shown, &choices), &text(value)),
                )
            }
            Control::SampleRate { rates } => {
                let written: Vec<String> = rates.iter().map(|rate| rate.to_string()).collect();
                let names: Vec<String> = rates.iter().map(|rate| rate_text(*rate)).collect();
                let choices: Vec<&str> = written.iter().map(String::as_str).collect();
                wiring.wired(
                    write,
                    chosen(
                        label,
                        &choices,
                        &names,
                        &value.as_i64().unwrap_or(0).to_string(),
                    ),
                )
            }
            Control::Named { choices, shown } => {
                let current = text(value);
                let current = if choices.contains(&current.as_str()) {
                    current
                } else {
                    choices[0].to_string()
                };
                wiring.wired(
                    write,
                    chosen(label, choices, &names_in(shown, choices), &current),
                )
            }
            _ => wiring.wired(write, chosen(label, &[], &[], &text(value))),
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

/// How a gauge in a unit shows its number: the template of its value, whether its bar grows as the ear hears, and what
/// the number is divided by to be shown.
pub(super) struct UnitDisplay {
    pub template: &'static str,
    pub growth: Growth,
    pub divisor: i64,
}

/// How a gauge in a unit shows its number.
pub(super) fn unit_display(unit: Unit) -> UnitDisplay {
    let template = match unit {
        Unit::Milliseconds => synths::MSG_MILLISECONDS_SHOWN,
        Unit::TenthMilliseconds => synths::MSG_TENTH_MILLISECONDS_SHOWN,
        Unit::TenthCents => synths::MSG_TENTH_CENTS_SHOWN,
        Unit::Hertz => synths::MSG_HERTZ_SHOWN,
        Unit::Percent => synths::MSG_SOUND_PERCENT_SHOWN,
    };
    let growth = match unit {
        Unit::Milliseconds | Unit::TenthMilliseconds | Unit::Hertz => Growth::Logarithmic,
        Unit::TenthCents | Unit::Percent => Growth::Even,
    };
    let divisor = match unit {
        Unit::TenthMilliseconds | Unit::TenthCents => TENTHS,
        Unit::Milliseconds | Unit::Hertz | Unit::Percent => 1,
    };
    UnitDisplay {
        template,
        growth,
        divisor,
    }
}
