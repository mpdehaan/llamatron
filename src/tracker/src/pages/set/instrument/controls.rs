// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the field of a synth setting, by the kind of control that the setting has.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{Growth, Strides};
use llamatron_core::editing::format::Zone;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::synths;
use llamatron_synthesis::settings::bounded_strides;
use llamatron_synthesis::synth::speeds as lfo_speed;
use llamatron_synthesis::{Control, Preset, Setting, Unit};

use super::values::{chosen, flag, text};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::{
    bounded_gauge, gauge, strided_bounded_gauge, strided_gauge, BoundedNumber,
};
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::{GaugeLayout, HorizontalGauge, TextGauge};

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
            Control::Number { .. } => Self::number_field(place, wiring),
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
            Control::Gauge { .. } => Self::gauge_field(place, wiring),
            Control::Bounded { .. } => {
                wiring.connected(write, Self::bounded_field(control, label, value))
            }
            Control::Toggle => wiring.connected(write, Field::toggle(label, flag(value))),
            Control::Choice { choices, names } => {
                let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
                wiring.connected(write, chosen(label, choices, &names, &text(value)))
            }
            Control::Steps { .. } | Control::Part => Self::choice_field(place, wiring),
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
            Control::ByTab
            | Control::Gauges { .. }
            | Control::Arpeggio
            | Control::SidTime { .. } => wiring.connected(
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

    pub(super) fn number_field(place: &ControlContext<'_>, wiring: &mut Wiring) -> Field {
        let ControlContext { label, value, write, .. } = *place;
        let control = place.setting.control;
        let number = value.as_i64().unwrap_or(0);
        match control {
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
            Control::Steps { values, format } => {
                let shown = |number: i64| format.shown(number);
                wiring.connected(write, numbered_choice(label, values, shown, value))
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
