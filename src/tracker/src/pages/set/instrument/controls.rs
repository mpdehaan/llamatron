// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the field of a synth setting, by the kind of control that the setting has.

use llamatron_backend::parts::synth::speeds as lfo_speed;
use llamatron_backend::parts::{Control, Preset, Setting, Unit, Zone};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_SID_RATE;
use llamatron_names::fill;
use llamatron_names::midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::{named, synths};

use super::values::{
    arpeggio_field, chosen, flag, names_in, rate_text, text, HERTZ_STRIDES, TENTH_SECONDS_STRIDES,
    TIME_STRIDES,
};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::controls::number::{Strides, STEPS_OF_ONE};
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::{bounded_gauge, gauge, strided_gauge, BoundedNumber};
use crate::playback::instrument_sound::SEVEN_NOTES;
use crate::tables::sounds::SID_ATTACK_MS;
use crate::widgets::controls::horizontal_gauge::{
    gauge_origin, GaugeLayout, Growth, HorizontalGauge, TextGauge,
};

const MAX_PERCENT: i64 = 100;
const TENTHS: i64 = 10;

#[derive(Clone, Copy)]
pub(super) struct ControlContext<'a> {
    pub setting: &'a Setting,
    pub label: &'a str,
    pub value: &'a Data,
    pub write: Write,
}

impl InstrumentEditor {
    pub(super) fn control_field(place: &ControlContext<'_>, wiring: &mut Wiring) -> Field {
        let ControlContext {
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
            Control::Shelf {
                most,
                steps_a_decibel,
            } => wiring.connected(
                write,
                Self::shelf_field(
                    label,
                    value.as_i64().unwrap_or(0),
                    ShelfRange {
                        most,
                        steps_a_decibel,
                    },
                ),
            ),
            Control::ScaleSteps { most } => {
                let steps = ScaleStepsRange {
                    most,
                    notes: SEVEN_NOTES,
                };
                let field = Self::scale_steps_field(label, value.as_i64().unwrap_or(0), steps);
                wiring.connected(write, field)
            }
            Control::Toggle => wiring.connected(write, Field::toggle(label, flag(value))),
            Control::Choice { choices, names } => {
                let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
                wiring.connected(write, chosen(label, choices, &names, &text(value)))
            }
            Control::Named { .. }
            | Control::Division { .. }
            | Control::SampleRate { .. }
            | Control::Part => Self::choice_field(place, wiring),
            Control::Rate { .. } => {
                let percent = value.as_i64().unwrap_or(0);
                let most = lfo_speed::MOST_PERCENT as i64;
                let shown = named(
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    &[(fill::NUMBER, percent.into())],
                );
                let rate = BoundedNumber {
                    number: percent,
                    lowest: 0,
                    highest: most,
                    value: &shown,
                    layout: GaugeLayout::Field,
                };
                wiring.connected(write, bounded_gauge(label, &rate))
            }
            Control::Arpeggio => wiring.connected(write, arpeggio_field(value)),
            // The tabs build their own fields for these.
            Control::ByTab | Control::Gauges { .. } => wiring.connected(
                write,
                Field::number(NumberField {
                    label,
                    start: 1,
                    ..NumberField::default()
                }),
            ),
            Control::Scaled { .. } => wiring.connected(write, Self::scaled_field(place)),
            Control::TimeOrOff { .. } => wiring.connected(write, Self::time_or_off_field(place)),
            Control::Zoned { highest, zones } => {
                wiring.connected(write, zoned_field(label, value, highest, zones))
            }
        }
    }

    /// A move along a scale, stepped and typed, shown by the interval it makes or by its count of steps.
    pub(super) fn scale_steps_field(label: &str, steps: i64, range: ScaleStepsRange) -> Field {
        Field::number(NumberField {
            label,
            number: Some(steps),
            lowest: Some(-range.most),
            highest: Some(range.most),
            shown: Some(scale_steps_text(steps, range.notes)),
            ..NumberField::default()
        })
    }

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
        let bounded = BoundedNumber {
            number,
            lowest,
            highest,
            value: &bounded_text(number, unit, zero),
            layout: GaugeLayout::Field,
        };
        bounded_gauge(label, &bounded)
    }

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

    fn scaled_field(place: &ControlContext<'_>) -> Field {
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
            divisor: (divisor != 1).then_some(divisor),
            ..NumberField::default()
        })
    }

    fn time_or_off_field(place: &ControlContext<'_>) -> Field {
        let ControlContext { label, value, .. } = *place;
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
                unit: synths::MSG_MILLISECONDS_SHOWN,
                growth: Growth::Logarithmic,
                divisor: 1,
            };
            return gauge(label, &time);
        }
        let none = TextGauge {
            origin: 0.0,
            share: 0.0,
            value: off,
            layout: GaugeLayout::Field,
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
        let ControlContext {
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
                wiring.connected(
                    write,
                    Field::number(NumberField {
                        label,
                        number: Some(number),
                        lowest: Some(lowest),
                        highest: Some(highest),
                        start: lowest,
                        shown: Some(shown),
                        strides: Some(TIME_STRIDES),
                        ..NumberField::default()
                    }),
                )
            }
            Control::Number { lowest, highest } => wiring.connected(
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
        let ControlContext {
            label,
            value,
            write,
            ..
        } = *place;
        let number = value.as_i64().unwrap_or(0);
        match place.setting.control {
            Control::NarrowPercent { cells } => {
                let percent = named(
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    &[(fill::NUMBER, number.into())],
                );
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
                    unit: shown.template,
                    growth: shown.growth,
                    divisor: shown.divisor,
                };
                wiring.connected(write, strided_gauge(label, &measured, gauge_strides(unit)))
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
        let ControlContext {
            label,
            value,
            write,
            ..
        } = *place;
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
                let written: Vec<String> = rates.iter().map(|rate| rate.to_string()).collect();
                let names: Vec<String> = rates.iter().map(|rate| rate_text(*rate)).collect();
                let choices: Vec<&str> = written.iter().map(String::as_str).collect();
                wiring.connected(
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
                wiring.connected(
                    write,
                    chosen(label, choices, &names_in(shown, choices), &current),
                )
            }
            _ => wiring.connected(write, chosen(label, &[], &[], &text(value))),
        }
    }
}

/// A number in its unit, or the word shown for zero if there is one.
pub(super) fn bounded_text(number: i64, unit: &str, zero: Option<&str>) -> String {
    match zero {
        Some(zero) if number == 0 => zero.to_string(),
        _ => named(unit, &[(fill::NUMBER, number.into())]),
    }
}

pub(super) fn gauge_strides(unit: Unit) -> Strides {
    match unit {
        Unit::TenthSeconds => TENTH_SECONDS_STRIDES,
        Unit::Milliseconds => TIME_STRIDES,
        Unit::Hertz => HERTZ_STRIDES,
        _ => STEPS_OF_ONE,
    }
}

/// A gauge from none to its highest, its number shown as the zone it is in says.
fn zoned_field(label: &str, value: &Data, highest: i64, zones: &[Zone]) -> Field {
    let number = value.as_i64().unwrap_or(0);
    let shown = Zone::shown_of(zones, number);
    let zoned = BoundedNumber {
        number,
        lowest: 0,
        highest,
        value: &named(shown, &[(fill::NUMBER, number.into())]),
        layout: GaugeLayout::Field,
    };
    bounded_gauge(label, &zoned)
}

/// A move along a scale's range: the most steps either way, and how many notes an octave of the song's scale holds.
#[derive(Clone, Copy)]
pub(super) struct ScaleStepsRange {
    pub most: i64,
    pub notes: usize,
}

/// A move along a scale as it is shown: "unison", the interval it makes in a scale of seven notes ("3rd up"), or its
/// count of steps in any other ("2 steps up").
fn scale_steps_text(steps: i64, notes: usize) -> String {
    let count = steps.unsigned_abs() as usize;
    if count == 0 {
        return synths::MSG_UNISON.to_string();
    }
    if let Some(interval) = synths::MSG_INTERVAL_NAMES
        .get(count)
        .filter(|_| notes == SEVEN_NOTES)
    {
        let template = up_or_down(steps, synths::MSG_INTERVAL_UP, synths::MSG_INTERVAL_DOWN);
        return named(template, &[(fill::INTERVAL, (*interval).into())]);
    }
    if count == 1 {
        return up_or_down(steps, synths::MSG_STEP_UP, synths::MSG_STEP_DOWN).to_string();
    }
    let template = up_or_down(steps, synths::MSG_STEPS_UP, synths::MSG_STEPS_DOWN);
    named(template, &[(fill::NUMBER, count.into())])
}

/// The text of a move up the scale, or of one down, by the way some steps go.
fn up_or_down(steps: i64, up: &'static str, down: &'static str) -> &'static str {
    if steps > 0 {
        up
    } else {
        down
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
            let template = if is_lift {
                synths::MSG_LIFT_DB_SHOWN
            } else {
                synths::MSG_DB_SHOWN
            };
            return named(template, &[(fill::NUMBER, steps.into())]);
        }
        let template = if is_lift {
            synths::MSG_LIFT_TENTHS_DB_SHOWN
        } else {
            synths::MSG_TENTHS_DB_SHOWN
        };
        let decibels = steps as f64 / self.steps_a_decibel as f64;
        named(template, &[(fill::NUMBER, decibels.into())])
    }
}

pub(super) struct UnitDisplay {
    pub template: &'static str,
    pub growth: Growth,
    pub divisor: i64,
}

pub(super) fn unit_display(unit: Unit) -> UnitDisplay {
    let template = match unit {
        Unit::Milliseconds => synths::MSG_MILLISECONDS_SHOWN,
        Unit::TenthMilliseconds => synths::MSG_TENTH_MILLISECONDS_SHOWN,
        Unit::TenthCents => synths::MSG_TENTH_CENTS_SHOWN,
        Unit::TenthSeconds => synths::MSG_TENTH_SECONDS_SHOWN,
        Unit::Hertz => synths::MSG_HERTZ_SHOWN,
        Unit::Percent => synths::MSG_SOUND_PERCENT_SHOWN,
    };
    let growth = match unit {
        Unit::Milliseconds | Unit::TenthMilliseconds | Unit::TenthSeconds | Unit::Hertz => {
            Growth::Logarithmic
        }
        Unit::TenthCents | Unit::Percent => Growth::Even,
    };
    let divisor = match unit {
        Unit::TenthMilliseconds | Unit::TenthCents | Unit::TenthSeconds => TENTHS,
        Unit::Milliseconds | Unit::Hertz | Unit::Percent => 1,
    };
    UnitDisplay {
        template,
        growth,
        divisor,
    }
}
