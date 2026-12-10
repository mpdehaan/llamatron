// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the field of a synth setting, by the kind of control that the setting has.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{Growth, Strides};
use llamatron_core::editing::format::Zone;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_model::schema::tables::limits::MAX_SID_RATE;
use llamatron_strings::synths;
use llamatron_synthesis::settings::bounded_strides;
use llamatron_synthesis::synth::speeds as lfo_speed;
use llamatron_synthesis::{Control, Preset, Setting, Unit};

use super::values::{chosen, flag, names_in, rate_text, text};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::{
    bounded_gauge, gauge, strided_bounded_gauge, strided_gauge, BoundedNumber,
};
use crate::prelude::*;
use crate::tables::sounds::SID_ATTACK_MS;
use crate::widgets::controls::horizontal_gauge::{
    gauge_origin, GaugeLayout, HorizontalGauge, TextGauge,
};

const MAX_PERCENT: i64 = 100;

#[derive(Clone, Copy)]
pub(super) struct ControlContext<'a> {
    pub setting: &'a Setting,
    pub label: &'a str,
    pub value: &'a Data,
    pub write: Write,
}

impl InstrumentEditor {
    pub(super) fn control_field(place: &ControlContext<'_>, wiring: &mut Wiring) -> Field {
        let ControlContext { label, value, write, .. } = *place;
        let control = place.setting.control;
        match control {
            Control::Number { .. } | Control::Milliseconds { .. } => {
                Self::number_field(place, wiring)
            }
            Control::Note => wiring.connected(
                write,
                Field::number(NumberField {
                    label,
                    number: value.as_i64(),
                    lowest: Some(MIN_MIDI_NUMBER),
                    highest: Some(MAX_MIDI_NUMBER),
                    ..NumberField::default()
                }),
            ),
            Control::Gauge { .. } | Control::NarrowPercent { .. } => {
                Self::gauge_field(place, wiring)
            }
            Control::Bounded { .. } => {
                wiring.connected(write, Self::bounded_field(control, label, value))
            }
            Control::SidTime { times, .. } => {
                wiring.connected(write, Self::sid_time_field(times, label, value))
            }
            Control::Shelf { most, steps_a_decibel } => wiring.connected(
                write,
                Self::shelf_field(
                    label,
                    value.as_i64().unwrap_or(0),
                    ShelfRange { most, steps_a_decibel },
                ),
            ),
            Control::Toggle => wiring.connected(write, Field::toggle(label, flag(value))),
            Control::Choice { choices, names } => {
                let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
                wiring.connected(write, chosen(label, choices, &names, &text(value)))
            }
            Control::Named { .. }
            | Control::Division { .. }
            | Control::SampleRate { .. }
            | Control::Steps { .. }
            | Control::Part => Self::choice_field(place, wiring),
            Control::Rate { .. } => {
                let percent = value.as_i64().unwrap_or(0);
                let most = lfo_speed::MOST_PERCENT as i64;
                let shown =
                    named(synths::MSG_SOUND_PERCENT_SHOWN, &[(fill::NUMBER, percent.into())]);
                let rate = BoundedNumber {
                    number: percent,
                    lowest: 0,
                    highest: most,
                    value: &shown,
                    layout: GaugeLayout::Field,
                };
                wiring.connected(write, strided_bounded_gauge(label, &rate, Strides::PERCENT))
            }
            // The tabs, or the parts' own objects, build their own fields for these.
            Control::ByTab | Control::Gauges { .. } | Control::Arpeggio => wiring.connected(
                write,
                Field::number(NumberField { label, start: 1, ..NumberField::default() }),
            ),
            Control::Scaled { .. } => wiring.connected(write, Self::scaled_field(place)),
            Control::TimeOrOff { .. } => wiring.connected(write, Self::time_or_off_field(place)),
            Control::Zoned { highest, zones } => {
                let number = value.as_i64().unwrap_or(0);
                let shown = Zone::shown_of(zones, number);
                let zoned = BoundedNumber {
                    number,
                    lowest: 0,
                    highest,
                    value: &named(shown, &[(fill::NUMBER, number.into())]),
                    layout: GaugeLayout::Field,
                };
                wiring.connected(write, bounded_gauge(label, &zoned))
            }
        }
    }

    fn bounded_field(control: Control, label: &str, value: &Data) -> Field {
        let Control::Bounded { lowest, highest, unit, zero } = control else {
            return Field::number(NumberField { label, ..NumberField::default() });
        };
        let number = value.as_i64().unwrap_or(0);
        let bounded = BoundedNumber {
            number,
            lowest,
            highest,
            value: &bounded_text(number, unit, zero),
            layout: GaugeLayout::Field,
        };
        strided_bounded_gauge(label, &bounded, bounded_strides(unit))
    }

    fn sid_time_field(times: i64, label: &str, value: &Data) -> Field {
        let rate = value.as_i64().unwrap_or(0);
        let milliseconds = SID_ATTACK_MS.get(rate as usize).copied().unwrap_or(0) * times;
        let shown = named(
            synths::MSG_SID_RATE_SHOWN,
            &[(fill::NUMBER, rate.into()), (fill::MILLISECONDS, milliseconds.into())],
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

    fn scaled_field(place: &ControlContext<'_>) -> Field {
        let label = place.label;
        let Control::Scaled { lowest, highest, unit, divisor } = place.setting.control else {
            return Field::number(NumberField { label, ..NumberField::default() });
        };
        let number = place.value.as_i64().unwrap_or(0);
        let scaled =
            HorizontalGauge { number, lowest, highest, unit, growth: Growth::Even, divisor };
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
            divisor: (divisor != 1).then_some(divisor),
            strides: Some(bounded_strides(unit)),
            ..NumberField::default()
        })
    }

    fn time_or_off_field(place: &ControlContext<'_>) -> Field {
        let ControlContext { label, value, .. } = *place;
        let Control::TimeOrOff { highest, off } = place.setting.control else {
            return Field::number(NumberField { label, ..NumberField::default() });
        };
        let milliseconds = value.as_i64().unwrap_or(0);
        if milliseconds > 0 {
            let time = HorizontalGauge {
                number: milliseconds,
                lowest: 0,
                highest,
                unit: synths::MSG_MILLISECONDS_SHOWN,
                growth: Growth::Logarithmic,
                divisor: 1,
            };
            return gauge(label, &time);
        }
        let none = TextGauge { origin: 0.0, share: 0.0, value: off, layout: GaugeLayout::Field };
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

    pub(super) fn shelf_field(label: &str, steps: i64, range: ShelfRange) -> Field {
        let most = range.most * range.steps_a_decibel;
        let level = range.shown(steps);
        let shelf = TextGauge {
            origin: gauge_origin(-most, most),
            share: (steps + most) as f64 / (most + most) as f64,
            value: &level,
            layout: GaugeLayout::Field,
        };
        let value = shelf.shown();
        Field::number(NumberField {
            label,
            number: Some(steps),
            lowest: Some(-most),
            highest: Some(most),
            shown: Some(value),
            divisor: (range.steps_a_decibel != 1).then_some(range.steps_a_decibel),
            ..NumberField::default()
        })
        .with_clear(&range.shown(0))
    }

    pub(super) fn number_field(place: &ControlContext<'_>, wiring: &mut Wiring) -> Field {
        let ControlContext { label, value, write, .. } = *place;
        let control = place.setting.control;
        let number = value.as_i64().unwrap_or(0);
        match control {
            Control::Milliseconds { lowest, highest } => {
                let time = unit_gauge(Unit::Milliseconds, number, (lowest, highest));
                wiring.connected(write, strided_gauge(label, &time, Strides::TIME))
            }
            Control::Number { lowest, highest } => {
                let plain = HorizontalGauge {
                    number,
                    lowest,
                    highest,
                    unit: synths::MSG_NUMBER_SHOWN,
                    growth: Growth::Even,
                    divisor: 1,
                };
                wiring.connected(write, gauge(label, &plain))
            }
            _ => wiring.connected(
                write,
                Field::number(NumberField {
                    label,
                    number: Some(number),
                    ..NumberField::default()
                }),
            ),
        }
    }

    fn gauge_field(place: &ControlContext<'_>, wiring: &mut Wiring) -> Field {
        let ControlContext { label, value, write, .. } = *place;
        let number = value.as_i64().unwrap_or(0);
        match place.setting.control {
            Control::NarrowPercent { cells } => {
                let percent =
                    named(synths::MSG_SOUND_PERCENT_SHOWN, &[(fill::NUMBER, number.into())]);
                let narrow = TextGauge {
                    origin: 0.0,
                    share: number as f64 / MAX_PERCENT as f64,
                    value: &percent,
                    layout: GaugeLayout::InARow(cells),
                };
                let shown = narrow.shown();
                wiring.connected(
                    write,
                    Field::number(NumberField {
                        label,
                        number: Some(number),
                        lowest: Some(0),
                        highest: Some(MAX_PERCENT),
                        shown: Some(shown),
                        strides: Some(Strides::PERCENT),
                        ..NumberField::default()
                    }),
                )
            }
            Control::Gauge { lowest, highest, unit } => {
                let measured = unit_gauge(unit, number, (lowest, highest));
                wiring.connected(write, strided_gauge(label, &measured, unit.strides()))
            }
            _ => wiring.connected(
                write,
                Field::number(NumberField {
                    label,
                    number: Some(number),
                    ..NumberField::default()
                }),
            ),
        }
    }

    pub(super) fn choice_field(place: &ControlContext<'_>, wiring: &mut Wiring) -> Field {
        let ControlContext { label, value, write, .. } = *place;
        let control = place.setting.control;
        match control {
            Control::Division { divisions, shown } => {
                let choices: Vec<&str> = divisions.iter().map(|(name, _)| *name).collect();
                wiring.connected(
                    write,
                    chosen(label, &choices, &names_in(shown, &choices), &text(value)),
                )
            }
            Control::SampleRate { rates } => {
                wiring.connected(write, numbered_choice(label, rates, rate_text, value))
            }
            Control::Steps { values, format } => {
                let shown = |number: i64| format.shown(number);
                wiring.connected(write, numbered_choice(label, values, shown, value))
            }
            Control::Named { choices, shown } => {
                let current = text(value);
                let current = if choices.contains(&current.as_str()) {
                    current
                } else {
                    choices[0].to_string()
                };
                wiring.connected(write, chosen(label, choices, &names_in(shown, choices), &current))
            }
            _ => wiring.connected(write, chosen(label, &[], &[], &text(value))),
        }
    }
}

/// A choice among numbers, each written as its number and shown through a format, the stored number chosen.
fn numbered_choice(
    label: &str,
    numbers: &[i64],
    show: impl Fn(i64) -> String,
    value: &Data,
) -> Field {
    let written: Vec<String> = numbers.iter().map(i64::to_string).collect();
    let names: Vec<String> = numbers.iter().map(|number| show(*number)).collect();
    let choices: Vec<&str> = written.iter().map(String::as_str).collect();
    chosen(label, &choices, &names, &value.as_i64().unwrap_or(0).to_string())
}

/// A number in its unit, or the word shown for zero if there is one.
pub(super) fn bounded_text(number: i64, unit: &str, zero: Option<&str>) -> String {
    match zero {
        Some(zero) if number == 0 => zero.to_string(),
        _ => named(unit, &[(fill::NUMBER, number.into())]),
    }
}

/// A lift or cut's range: the most decibels either way, and how many of its written steps make a decibel.
#[derive(Clone, Copy)]
pub(super) struct ShelfRange {
    pub most: i64,
    pub steps_a_decibel: i64,
}

impl ShelfRange {
    /// A number of steps as the decibels they make, with a plus for a lift, and to a tenth where a decibel has more
    /// than one step.
    fn shown(self, steps: i64) -> String {
        let is_lift = steps > 0;
        if self.steps_a_decibel == 1 {
            let template = if is_lift { synths::MSG_LIFT_DB_SHOWN } else { synths::MSG_DB_SHOWN };
            return named(template, &[(fill::NUMBER, steps.into())]);
        }
        let template =
            if is_lift { synths::MSG_LIFT_TENTHS_DB_SHOWN } else { synths::MSG_TENTHS_DB_SHOWN };
        let decibels = steps as f64 / self.steps_a_decibel as f64;
        named(template, &[(fill::NUMBER, decibels.into())])
    }
}

/// A gauge of a number in a unit, shown as the unit says.
fn unit_gauge(unit: Unit, number: i64, range: (i64, i64)) -> HorizontalGauge<'static> {
    let (lowest, highest) = range;
    HorizontalGauge {
        number,
        lowest,
        highest,
        unit: unit.template(),
        growth: unit.growth(),
        divisor: unit.divisor(),
    }
}
