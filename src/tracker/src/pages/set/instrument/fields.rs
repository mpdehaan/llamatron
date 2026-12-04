// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the fields of a sound's parts, such as its oscillators, filter and envelopes.

use llamatron_backend::parts::synth::{oscillators as oscillator_types, speeds as lfo_speed};
use llamatron_backend::parts::{Layout, LayoutItem, Part, Setting};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_GLIDE_MS, MAX_VOICES};
use llamatron_names::file_format::{FILTER_SHARINGS, GLIDE_SHAPES};
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use super::controls::ControlContext;
use super::values::{
    arpeggio_field, chosen, glides_on, names_in, part_label, part_list, sound_types, text,
    type_choice, TIME_STRIDES,
};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::{gauge, hertz_text, strided_gauge};
use crate::fields::tab_box::TabColumn;
use crate::playback::instrument_sound::Sound;
use crate::tables::sounds::Control;
use crate::widgets::controls::horizontal_gauge::{
    GaugeLayout, Growth, HorizontalGauge, TextGauge, GAUGE_CELLS,
};

/// Whether the synth plays one note at a time: a one-voice type, or a type of voices set to one.
fn plays_one_note(sound: &Sound) -> bool {
    let voices = sound.value(spec::VOICES).as_i64().unwrap_or(0);
    match oscillator_types::plays(&sound.part_type(spec::OSCILLATORS)) {
        oscillator_types::Plays::OneVoice => true,
        oscillator_types::Plays::Voices => voices <= 1,
        oscillator_types::Plays::Hits | oscillator_types::Plays::Kit => false,
    }
}

/// Whether the synth plays voices, more than one at a time.
fn plays_chords(sound: &Sound) -> bool {
    let kind = sound.part_type(spec::OSCILLATORS);
    oscillator_types::plays(&kind).has_voices() && !plays_one_note(sound)
}

#[derive(Clone, Copy)]
pub(super) struct RateDisplay<'a> {
    pub label: &'a str,
    pub value: &'a Data,
    pub speed: &'a str,
    pub cells: usize,
}

impl InstrumentEditor {
    pub(super) fn type_field(sound: &Sound, part: &'static str, wiring: &mut Wiring) -> Field {
        let label = part_label(part, synths::MSG_PART_TYPE_LABEL);
        let field = type_choice(&label, sound_types(sound, part), &sound.part_type(part));
        wiring.connected(
            Write::PartType(part),
            field.with_label_override(synths::MSG_PART_TYPE_LABEL),
        )
    }

    pub(super) fn setting_fields(
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let kind = sound.part_type(part);
        crate::tables::sounds::described(&kind).map_or_else(Vec::new, |described| {
            Self::described_part_fields(described, sound, part, wiring)
        })
    }

    fn described_part_fields(
        described: &Part,
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        match described.layout {
            Layout::InOrder => described
                .settings
                .iter()
                .filter(|setting| setting.control != Control::ByTab)
                .flat_map(|setting| Self::part_fields(setting, sound, part, wiring))
                .collect(),
            Layout::Items(items) => Self::items_fields(items, sound, part, wiring),
            Layout::Columns(columns) => columns
                .iter()
                .flat_map(|column| Self::items_fields(column.items, sound, part, wiring))
                .collect(),
            Layout::List(_) | Layout::OneOfList(_) => Vec::new(),
        }
    }

    pub(super) fn list_columns(
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Vec<TabColumn> {
        let Some(described) = crate::tables::sounds::described(&sound.part_type(part)) else {
            return Vec::new();
        };
        let Layout::List(list) = described.layout else {
            return Vec::new();
        };
        let Some(part_list) = part_list(sound, part) else {
            return Vec::new();
        };
        let mut columns = Vec::new();
        for number in 1..=list.count {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let fields = list
                .items
                .iter()
                .filter_map(|item| match item {
                    LayoutItem::Setting(setting) => Some(*setting),
                    LayoutItem::When(..) | LayoutItem::Row(_) => None,
                })
                .map(|setting| {
                    let value = sound.list_item(&part_list, number, setting);
                    let write = Write::ListItem(part, number, setting.key);
                    let label = numbered(setting.label);
                    let place = ControlContext {
                        setting,
                        label: &label,
                        value: &value,
                        write,
                        cells: GAUGE_CELLS,
                    };
                    let field = Self::control_field(&place, wiring);
                    field.with_label_override(setting.shown.unwrap_or(setting.label))
                })
                .collect();
            columns.push(TabColumn::new(Some(&numbered(list.heading)), fields));
        }
        columns
    }

    pub(super) fn described_columns(
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Option<Vec<TabColumn>> {
        let kind = sound.part_type(part);
        let described = crate::tables::sounds::described(&kind)?;
        let Layout::Columns(columns) = described.layout else {
            return None;
        };
        let part_heading = named_in(labels::MSG_PART_HEADINGS, part);
        let laid_out = columns
            .iter()
            .map(|column| {
                let fields = Self::items_fields(column.items, sound, part, wiring);
                TabColumn::new(Some(column.heading.unwrap_or(&part_heading)), fields)
            })
            .collect();
        Some(laid_out)
    }

    fn items_fields(
        items: &[LayoutItem],
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        items
            .iter()
            .filter_map(|item| match item {
                LayoutItem::Setting(setting) => Some(*setting),
                LayoutItem::When(condition, setting) => sound
                    .part_condition_holds(condition, part)
                    .then_some(*setting),
                LayoutItem::Row(_) => None,
            })
            .flat_map(|setting| Self::part_fields(setting, sound, part, wiring))
            .collect()
    }

    pub(in crate::pages::set) fn part_fields(
        setting: &Setting,
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let Control::Gauges { highest, labels } = setting.control else {
            return vec![Self::part_field(setting, sound, part, wiring)];
        };
        let numbers = sound.part_value(part, setting.key);
        labels
            .iter()
            .enumerate()
            .map(|(place, label)| {
                let number = numbers
                    .as_list()
                    .and_then(|numbers| numbers.get(place))
                    .and_then(Data::as_i64)
                    .unwrap_or(0);
                let entry = HorizontalGauge {
                    number,
                    lowest: 0,
                    highest,
                    cells: GAUGE_CELLS,
                    unit: synths::MSG_NUMBER_SHOWN,
                    growth: Growth::Even,
                    divisor: 1,
                };
                wiring.connected(
                    Write::ListEntry(part, setting.key, place),
                    gauge(label, &entry),
                )
            })
            .collect()
    }

    fn part_field(
        setting: &Setting,
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Field {
        let label = part_label(part, setting.label);
        let value = sound.part_value(part, setting.key);
        let write = Write::Part(part, setting.key);
        let field = match setting.control {
            Control::Rate { speed } => {
                let speed = text(&sound.part_value(part, speed));
                let rate = RateDisplay {
                    label: &label,
                    value: &value,
                    speed: &speed,
                    cells: GAUGE_CELLS,
                };
                wiring.connected(write, Self::rate_field(&rate))
            }
            Control::Arpeggio => return wiring.connected(write, arpeggio_field(&value)),
            _ => {
                let place = ControlContext {
                    setting,
                    label: &label,
                    value: &value,
                    write,
                    cells: GAUGE_CELLS,
                };
                Self::control_field(&place, wiring)
            }
        };
        field.with_label_override(setting.shown.unwrap_or(setting.label))
    }

    pub(super) fn rate_field(rate: &RateDisplay<'_>) -> Field {
        let RateDisplay {
            label,
            value,
            speed,
            cells,
        } = *rate;
        let percent = value.as_i64().unwrap_or(0);
        let hertz = hertz_text(lfo_speed::hertz(speed, percent as f64));
        let rate_text = named(
            synths::MSG_LFO_RATE_SHOWN,
            &[
                (fill::PERCENT, percent.into()),
                (fill::HERTZ, hertz.as_str().into()),
            ],
        );
        let most = lfo_speed::MOST_PERCENT as i64;
        let worded = TextGauge {
            origin: 0.0,
            share: percent as f64 / most as f64,
            cells,
            value: &rate_text,
            layout: GaugeLayout::Field,
        };
        let shown = worded.shown();
        Field::number(NumberField {
            label,
            number: Some(percent),
            lowest: Some(0),
            highest: Some(most),
            shown: Some(shown),
            ..NumberField::default()
        })
    }

    fn glide_shape_field(sound: &Sound) -> Field {
        chosen(
            synths::MSG_GLIDE_SHAPE_LABEL,
            GLIDE_SHAPES,
            &names_in(labels::MSG_GLIDE_SHAPE_NAMES, GLIDE_SHAPES),
            &text(&sound.value(spec::GLIDE_SHAPE)),
        )
    }

    /// The Filter setting, which chooses whether the notes share one filter, when more than one note sounds at a time.
    pub(super) fn filter_sharing_field(sound: &Sound, wiring: &mut Wiring) -> Option<Field> {
        if !plays_chords(sound) {
            return None;
        }
        let sharing = text(&sound.value(spec::FILTER_SHARING));
        Some(wiring.connected(
            Write::Sound(spec::FILTER_SHARING),
            chosen(
                synths::MSG_FILTER_SHARING_LABEL,
                FILTER_SHARINGS,
                &names_in(labels::MSG_FILTER_SHARING_NAMES, FILTER_SHARINGS),
                &sharing,
            ),
        ))
    }

    /// Glide, Glide time and Glide shape, when the synth's type offers Glide and it plays one note at a time, the only
    /// time a note slides.
    pub(super) fn glide_fields(sound: &Sound, wiring: &mut Wiring) -> Vec<Field> {
        let offered = oscillator_types::offers_glide(&sound.part_type(spec::OSCILLATORS));
        if !offered || !plays_one_note(sound) {
            return Vec::new();
        }
        let glide_time = HorizontalGauge {
            number: sound.value(spec::GLIDE).as_i64().unwrap_or(0),
            lowest: 0,
            highest: MAX_GLIDE_MS,
            cells: GAUGE_CELLS,
            unit: synths::MSG_MILLISECONDS_SHOWN,
            growth: Growth::Logarithmic,
            divisor: 1,
        };
        vec![
            wiring.connected(
                Write::Sound(spec::GLIDES),
                Field::toggle(synths::MSG_GLIDE_LABEL, glides_on(sound)),
            ),
            wiring.connected(
                Write::Sound(spec::GLIDE),
                strided_gauge(synths::MSG_GLIDE_TIME_LABEL, &glide_time, TIME_STRIDES),
            ),
            wiring.connected(
                Write::Sound(spec::GLIDE_SHAPE),
                Self::glide_shape_field(sound),
            ),
        ]
    }

    pub(super) fn voices_field(sound: &Sound, wiring: &mut Wiring) -> Option<Field> {
        let kind = sound.part_type(spec::OSCILLATORS);
        if oscillator_types::plays(&kind) != oscillator_types::Plays::Voices {
            return None;
        }
        Some(wiring.connected(
            Write::Sound(spec::VOICES),
            Field::number(NumberField {
                label: synths::MSG_VOICES_LABEL,
                number: Some(sound.value(spec::VOICES).as_i64().unwrap_or(0)),
                lowest: Some(1),
                highest: Some(MAX_VOICES),
                start: 1,
                ..NumberField::default()
            }),
        ))
    }
}
