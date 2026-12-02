// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields every tab is built from: a part's type, its settings by their kinds, and the voices.

use llamatron_backend::parts::synth::{oscillators as oscillator_types, speeds as lfo_speed};
use llamatron_backend::parts::{Condition, Layout, LayoutItem, Part, Setting};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::FILTER_SHARINGS;
use llamatron_model::schema::tables::limits::{MAX_GLIDE_MS, MAX_VOICES};
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use super::controls::ControlPlace;
use super::values::{
    arpeggio_field, chosen, flag_or_on, glides_on, listed_types, names_in, part_label, part_list,
    text, TIME_STRIDES,
};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::{gauge, hertz_shown};
use crate::fields::tab_box::TabColumn;
use crate::playback::instrument_sound::Sound;
use crate::tables::sounds::Control;
use crate::widgets::controls::horizontal_gauge::{
    Breadth, Growth, HorizontalGauge, WordedGauge, GAUGE_CELLS,
};

/// A Rate as it is shown: the label it is shown under, its value, the Speed it runs at, and how many cells its gauge
/// takes.
#[derive(Clone, Copy)]
pub(super) struct RateShown<'a> {
    pub label: &'a str,
    pub value: &'a Data,
    pub speed: &'a str,
    pub cells: usize,
}

impl InstrumentEditor {
    pub(super) fn type_field(sound: &Sound, part: &'static str, wiring: &mut Wiring) -> Field {
        let label = part_label(part, synths::MSG_PART_TYPE_LABEL);
        let types = listed_types(part);
        let kinds: Vec<&str> = types.iter().map(|(kind, _)| *kind).collect();
        let names: Vec<String> = types.into_iter().map(|(_, name)| name).collect();
        wiring.wired(
            Write::PartType(part),
            chosen(&label, &kinds, &names, &sound.part_type(part))
                .with_label_override(synths::MSG_PART_TYPE_LABEL),
        )
    }

    pub(super) fn setting_fields(
        sound: &Sound,
        part: &'static str,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let kind = sound.part_type(part);
        // A type of no description, such as no filter, has no settings.
        crate::tables::sounds::described(&kind).map_or_else(Vec::new, |described| {
            Self::described_part_fields(described, sound, part, wiring)
        })
    }

    /// A part's fields as its type's description lays them out: each setting in order, or each item of its own layout,
    /// a setting shown only while its condition holds among the part's settings; a layout in columns stands its
    /// columns one under another.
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
            // A list's items are columns of their own (list_columns).
            Layout::List(_) => Vec::new(),
        }
    }

    /// A column for each item of a part's list, where its type is laid out as one: each under its heading filled with
    /// its number, its settings by their labels filled with the same number.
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
                    let place = ControlPlace {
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

    /// A part's layout in columns, each column under its heading, the part's own where it names none; none where its
    /// type is laid out otherwise.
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

    /// The fields of a layout's items that show among a part's settings as they stand.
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
                LayoutItem::When(condition, setting) => {
                    part_holds(condition, sound, part).then_some(*setting)
                }
                LayoutItem::Row(_) => None,
            })
            .flat_map(|setting| Self::part_fields(setting, sound, part, wiring))
            .collect()
    }

    /// A described setting's fields: a gauge for each of a list's numbers under its own label, or the setting's one
    /// field.
    fn part_fields(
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
                wiring.wired(
                    Write::ListEntry(part, setting.key, place),
                    gauge(label, &entry),
                )
            })
            .collect()
    }

    /// A described setting's field: a Rate shown with the hertz its Speed gives, an arpeggio's steps, or the field its
    /// control shows, under its label, with its short label beside it where it has one.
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
                let rate = RateShown {
                    label: &label,
                    value: &value,
                    speed: &speed,
                    cells: GAUGE_CELLS,
                };
                wiring.wired(write, Self::rate_field(&rate))
            }
            Control::Arpeggio => return wiring.wired(write, arpeggio_field(&value)),
            _ => {
                let place = ControlPlace {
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

    /// A Rate at a Speed: a gauge of its percent as wide as the tab's cells, shown with the hertz it gives there, under
    /// an id.
    pub(super) fn rate_field(rate: &RateShown<'_>) -> Field {
        let RateShown {
            label,
            value,
            speed,
            cells,
        } = *rate;
        let percent = value.as_i64().unwrap_or(0);
        let hertz = hertz_shown(lfo_speed::hertz(speed, percent as f64));
        let rate_shown = named(
            synths::MSG_LFO_RATE_SHOWN,
            &[
                (fill::PERCENT, percent.into()),
                (fill::HERTZ, hertz.as_str().into()),
            ],
        );
        let most = lfo_speed::MOST_PERCENT as i64;
        let worded = WordedGauge {
            share: percent as f64 / most as f64,
            cells,
            value: &rate_shown,
            breadth: Breadth::Field,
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

    pub(super) fn voice_fields(sound: &Sound, wiring: &mut Wiring) -> Vec<Field> {
        let sharing = text(&sound.value(spec::FILTER_SHARING));
        let glide_time = HorizontalGauge {
            number: sound.value(spec::GLIDE).as_i64().unwrap_or(0),
            lowest: 0,
            highest: MAX_GLIDE_MS,
            cells: GAUGE_CELLS,
            unit: synths::MSG_MILLISECONDS_SHOWN,
            growth: Growth::Logarithmic,
            divisor: 1,
        };
        let mut fields = vec![
            wiring.wired(
                Write::Sound(spec::GLIDES),
                Field::toggle(synths::MSG_GLIDE_LABEL, glides_on(sound)),
            ),
            wiring.wired(
                Write::Sound(spec::GLIDE),
                gauge(synths::MSG_GLIDE_TIME_LABEL, &glide_time).with_strides(TIME_STRIDES),
            ),
            wiring.wired(
                Write::Sound(spec::FILTER_SHARING),
                chosen(
                    synths::MSG_FILTER_SHARING_LABEL,
                    FILTER_SHARINGS,
                    &names_in(labels::MSG_FILTER_SHARING_NAMES, FILTER_SHARINGS),
                    &sharing,
                ),
            ),
        ];
        // A note's own filter or a shared one differ only while two notes sound at once, which one voice never does.
        if sound.value(spec::VOICES).as_i64().unwrap_or(0) <= 1 {
            fields.retain(|field| field.label != synths::MSG_FILTER_SHARING_LABEL);
        }
        fields
    }

    /// Voices, how many notes sound at once, beside the oscillators that play them, from 1 to 8, the Type's own unless
    /// set; none for a drum, whose hits are its own.
    pub(super) fn voices_field(sound: &Sound, wiring: &mut Wiring) -> Option<Field> {
        let kind = sound.part_type(spec::OSCILLATORS);
        if oscillator_types::plays(&kind) == oscillator_types::Plays::Hits {
            return None;
        }
        Some(wiring.wired(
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

/// Whether a layout's condition holds among a voice part's settings.
fn part_holds(condition: &Condition, sound: &Sound, part: &str) -> bool {
    condition_holds(condition, &|key| sound.part_value(part, key))
}

/// Whether a layout's condition holds, each setting it names read by its key: a switch on, as it is unless set off,
/// or off; a setting holding a value or not; and every or any of a list of conditions.
pub(super) fn condition_holds(condition: &Condition, value: &dyn Fn(&str) -> Data) -> bool {
    match condition {
        Condition::On(key) => flag_or_on(&value(key)),
        Condition::Off(key) => !flag_or_on(&value(key)),
        Condition::Is(key, wanted) => text(&value(key)) == *wanted,
        Condition::IsNot(key, wanted) => text(&value(key)) != *wanted,
        Condition::All(conditions) => conditions
            .iter()
            .all(|condition| condition_holds(condition, value)),
        Condition::Any(conditions) => conditions
            .iter()
            .any(|condition| condition_holds(condition, value)),
    }
}
