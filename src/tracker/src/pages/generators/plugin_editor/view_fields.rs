// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The field each kind of setting view makes: a choice, a number, a toggle, an octave, a track, offsets, a restart, a
//! gauge, a progression and a choice with a value from above.

use llamatron_engine::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, MAJOR_THIRD, MINOR_THIRD, PERFECT_FIFTH,
};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{GENERATOR_RESTART, RESTARTS, TIME_CHOICES};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::{labels, legends, marks, named};

use super::made::Made;
use super::writing::{data_text, plain_text};
use super::{FIFTH_STEPS, THIRD_STEPS};
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::pages::generators::octave_edit::octave_end;
use crate::pages::generators::view_edit::switch_enabled;
use crate::settings::{named_in, shown_octave};
use crate::tables::generator_views::{
    ChoiceView, GaugeView, InheritedChoiceView, NumberView, SettingView, ToggleView,
};
use crate::widgets::controls::horizontal_gauge::{Breadth, WordedGauge};

/// The major scale's half steps, which a song with no scale places degrees by.
const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];

pub const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];

/// A chord's Roman numeral in a scale: upper case major, lower case minor, a mark for diminished or augmented, a sharp or a
/// flat in front, the quality the triad the scale builds on the degree has, or the first degree's where it has an accidental.
fn roman_numeral(shape: &[i64], degree: i64, accidental: Option<&str>) -> String {
    let length = shape.len() as i64;
    let place = if accidental.is_some_and(|accidental| !accidental.is_empty()) {
        0
    } else {
        (degree - 1).rem_euclid(length)
    };
    let root = shape[place as usize];
    let third =
        (shape[((place + THIRD_STEPS) % length) as usize] - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let fifth =
        (shape[((place + FIFTH_STEPS) % length) as usize] - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let quality = match (third, fifth) {
        (MINOR_THIRD, PERFECT_FIFTH) => file_format::Quality::MINOR,
        (MINOR_THIRD, DIMINISHED_FIFTH) => file_format::Quality::DIMINISHED,
        (MAJOR_THIRD, AUGMENTED_FIFTH) => file_format::Quality::AUGMENTED,
        _ => file_format::Quality::MAJOR,
    };
    let mut numeral =
        ROMAN_NUMERALS[(degree - 1).rem_euclid(ROMAN_NUMERALS.len() as i64) as usize].to_string();
    if quality == file_format::Quality::MINOR || quality == file_format::Quality::DIMINISHED {
        numeral = numeral.to_lowercase();
    }
    let sign = accidental
        .map_or(String::new(), |accidental| {
            named_in(marks::MSG_ACCIDENTAL_MARKS, accidental)
        })
        .replace(accidental.unwrap_or("\u{0}"), "");
    let sign = if accidental.is_some_and(|accidental| {
        marks::MSG_ACCIDENTAL_MARKS
            .iter()
            .any(|(found, _)| *found == accidental)
    }) {
        sign
    } else {
        String::new()
    };
    format!(
        "{sign}{numeral}{}",
        named_in(marks::MSG_QUALITY_MARKS, quality)
    )
}

impl<'a> Made<'a> {
    /// A length of time chosen from the plain lengths, the first choice standing for none of its own.
    pub(super) fn time_field(&mut self, label: &str, setting: &str, first: &str) -> Field {
        let mut times: Vec<String> = TIME_CHOICES
            .iter()
            .filter(|time| **time != first)
            .map(|time| time.to_string())
            .collect();
        let current = self.written(setting).map_or(first.to_string(), data_text);
        if current != first && !times.contains(&current) {
            times.push(current.clone());
        }
        let mut choices = vec![first.to_string()];
        choices.extend(times);
        let name = |choice: &str| named_in(labels::MSG_TIME_NAMES, choice);
        let names: Vec<String> = choices.iter().map(|choice| name(choice)).collect();
        let mut field = Field::choice(ChoiceField {
            label,
            choices,
            current: &current,
            shown: Some(name(&current)),
        })
        .with_clear(&name(first));
        field = field.with_names(names);
        field
    }

    /// Whether the generator is on, switched where its home is known.
    pub(super) fn enabled_field(&mut self) -> Field {
        let on = self.is_enabled();
        let field = Field::toggle(labels::MSG_ENABLED_LABEL, on);
        let Some(home) = self.home.clone() else {
            return field;
        };
        field.on_press(move |app| switch_enabled(app, &home, on))
    }

    /// A choice of a setting's values, each shown by its name where the view names it.
    pub(super) fn choice_field(&mut self, view: &ChoiceView) -> Vec<Field> {
        let ChoiceView {
            setting,
            label,
            choices,
            default,
            names,
        } = view;
        let current = self
            .written(setting)
            .map_or_else(|| plain_text(default), data_text);
        let choices: Vec<String> = choices.iter().map(plain_text).collect();
        let shown = names.map(|names| {
            names
                .iter()
                .find(|(choice, _)| plain_text(choice) == current)
                .map_or(current.clone(), |(_, name)| name.to_string())
        });
        let mut field = Field::choice(ChoiceField {
            label,
            choices: choices.clone(),
            current: &current,
            shown,
        });
        if let Some(names) = names {
            let shown_names = choices
                .iter()
                .map(|choice| {
                    names
                        .iter()
                        .find(|(found, _)| plain_text(found) == *choice)
                        .map_or(choice.clone(), |(_, name)| name.to_string())
                })
                .collect();
            field = field.with_names(shown_names);
        }
        vec![field]
    }

    /// A number within its setting's bounds, shown as the view words it, and cleared to its default.
    pub(super) fn number_field(&mut self, view: &NumberView) -> Vec<Field> {
        let NumberView {
            setting,
            label,
            default,
            shown,
            zero_shown,
        } = view;
        let number = self.written(setting).and_then(Data::as_i64);
        let (lowest, highest) = self.limits_of(setting);
        let default = default
            .as_ref()
            .map(plain_text)
            .and_then(|text| text.parse::<i64>().ok());
        let number_shown = |number: i64| {
            if number == 0 && zero_shown.is_some() {
                return zero_shown.map(str::to_string);
            }
            shown.map(|template| named(template, &[(fill::NUMBER, number.into())]))
        };
        let (value, start, text) = match (number, default) {
            (None, None) => (
                None,
                lowest.unwrap_or(0),
                Some(marks::MSG_NONE_SHOWN.to_string()),
            ),
            (None, Some(default)) => (Some(default), default, number_shown(default)),
            (Some(number), _) => (Some(number), lowest.unwrap_or(0), number_shown(number)),
        };
        let cleared = default.map_or(marks::MSG_NONE_SHOWN.to_string(), |default| {
            number_shown(default).unwrap_or_else(|| default.to_string())
        });
        vec![Field::number(NumberField {
            label,
            number: value,
            lowest,
            highest,
            start,
            shown: text,
        })
        .with_clear(&cleared)]
    }

    /// An on or off setting, its default the mode's where the view gives one by mode.
    pub(super) fn toggle_field(&mut self, view: &ToggleView) -> Vec<Field> {
        let ToggleView {
            setting,
            label,
            default,
            by_mode,
        } = view;
        let mode = self.view.mode.map(|mode| self.chosen(mode));
        let toggle_default = by_mode
            .and_then(|by_mode| {
                by_mode
                    .iter()
                    .find(|(found, _)| Some(plain_text(found)) == mode)
                    .map(|(_, on)| *on)
            })
            .unwrap_or(*default);
        let on = self
            .written(setting)
            .map_or(toggle_default, |value| value.is_true());
        vec![Field::toggle(label, on)]
    }

    /// An octave, as the set numbers octaves.
    /// An end of a range of octaves as a number in the set's octave labels, typed and stepped within the ends its
    /// description and the other end leave, Bksp giving back its default.
    pub(super) fn octave_field(&mut self, view: &'static SettingView) -> Vec<Field> {
        let Some(end) = octave_end(self.kind, view) else {
            return Vec::new();
        };
        let written = |setting: &str| self.written(setting).and_then(Data::as_i64);
        let octave = written(end.setting).unwrap_or(end.default);
        let (lowest, highest) = end.range(&written);
        let setlist = self.app.document.get_setlist();
        let shown = |octave| shown_octave(setlist, octave);
        let default = shown(end.default);
        let field = Field::number(NumberField {
            label: end.label,
            number: Some(shown(octave)),
            lowest: Some(shown(lowest)),
            highest: Some(shown(highest)),
            start: default,
            shown: None,
        });
        vec![field
            .with_enter(legends::What::EDIT)
            .with_clear(&default.to_string())]
    }

    /// A track of the song chosen by name, or none.
    pub(super) fn track_field(&mut self, setting: &str, label: &str) -> Vec<Field> {
        let named_track = self
            .written(setting)
            .map_or(marks::MSG_NONE_SHOWN.to_string(), data_text);
        let mut tracks: Vec<String> = self
            .app
            .document
            .song()
            .track_names()
            .into_iter()
            .map(str::to_string)
            .collect();
        if named_track != marks::MSG_NONE_SHOWN && !tracks.contains(&named_track) {
            tracks.push(named_track.clone());
        }
        let mut choices = vec![marks::MSG_NONE_SHOWN.to_string()];
        choices.extend(crate::settings::sorted_names(&tracks));
        vec![Field::choice(ChoiceField {
            label,
            choices,
            current: &named_track,
            ..ChoiceField::default()
        })
        .with_clear(marks::MSG_NONE_SHOWN)]
    }

    /// A row of offsets, each a number or a step left out, edited in their own editor.
    pub(super) fn offsets_field(&mut self, setting: &str, label: &str) -> Vec<Field> {
        let shown = self.written(setting).and_then(Data::as_list).map_or(
            marks::MSG_NONE_SHOWN.to_string(),
            |offsets| {
                offsets
                    .iter()
                    .map(|offset| {
                        offset
                            .as_whole()
                            .map_or(marks::MSG_NO_NUMBER_MARK.to_string(), |whole| {
                                whole.to_string()
                            })
                    })
                    .collect::<Vec<_>>()
                    .join(marks::MSG_NUMBER_ROW_GAP)
            },
        );
        vec![Field::custom(label, &shown)
            .with_enter(legends::What::EDIT)
            .with_clear(marks::MSG_NONE_SHOWN)]
    }

    /// When the generator starts again, each choice shown by its name.
    pub(super) fn restart_field(&mut self) -> Vec<Field> {
        let current = self
            .written(GENERATOR_RESTART)
            .map_or(RESTARTS[0].to_string(), data_text);
        let choices: Vec<String> = RESTARTS.iter().map(|choice| choice.to_string()).collect();
        let names: Vec<String> = RESTARTS
            .iter()
            .map(|choice| named_in(labels::MSG_RESTART_NAMES, choice))
            .collect();
        let mut field = Field::choice(ChoiceField {
            label: labels::MSG_RESTART_LABEL,
            choices,
            current: &current,
            shown: Some(named_in(labels::MSG_RESTART_NAMES, &current)),
        });
        field = field.with_names(names);
        vec![field]
    }

    /// A number drawn as a gauge from its lowest to its highest.
    pub(super) fn gauge_field(&mut self, view: &GaugeView) -> Vec<Field> {
        let GaugeView {
            setting,
            label,
            lowest,
            highest,
            default,
        } = view;
        let number = self
            .written(setting)
            .and_then(Data::as_whole)
            .map_or(*default, |whole| whole as i64);
        let steps = highest - lowest;
        let place = number.to_string();
        let gauge = WordedGauge {
            share: (number - lowest) as f64 / steps.max(1) as f64,
            cells: steps.max(0) as usize,
            value: &place,
            breadth: Breadth::Bare,
        };
        let shown = gauge.shown();
        vec![Field::number(NumberField {
            label,
            number: Some(number),
            lowest: Some(*lowest),
            highest: Some(*highest),
            start: *lowest,
            shown: Some(shown),
        })]
    }

    /// A chord progression, shown as roman numerals in the song's scale, edited in its own editor.
    pub(super) fn progression_field(&mut self, label: &str) -> Vec<Field> {
        let song = self.app.document.song();
        let shape = song
            .get_scale_name()
            .map(|scale| {
                crate::music::patterns::scale_half_steps(self.app.document.get_setlist(), &scale)
            })
            .filter(|shape| !shape.is_empty())
            .unwrap_or_else(|| MAJOR_SHAPE.to_vec());
        let chords: Vec<i64> =
            self.written(words::CHORDS)
                .and_then(Data::as_list)
                .map_or(vec![1], |chords| {
                    chords
                        .iter()
                        .filter_map(Data::as_whole)
                        .map(|whole| whole as i64)
                        .collect()
                });
        let accidentals: Vec<Option<String>> = self
            .written(words::ACCIDENTALS)
            .and_then(Data::as_list)
            .map_or(Vec::new(), |items| {
                items
                    .iter()
                    .map(|item| item.as_str().map(str::to_string))
                    .collect()
            });
        let numerals: Vec<String> = chords
            .iter()
            .enumerate()
            .map(|(place, degree)| {
                roman_numeral(
                    &shape,
                    *degree,
                    accidentals.get(place).cloned().flatten().as_deref(),
                )
            })
            .collect();
        vec![
            Field::custom(label, &numerals.join(marks::MSG_NUMERALS_SEPARATOR))
                .with_enter(legends::What::EDIT),
        ]
    }

    /// A choice whose first entry takes the value from above, shown with what it takes.
    pub(super) fn inherited_choice_field(&mut self, view: &InheritedChoiceView) -> Vec<Field> {
        let InheritedChoiceView {
            setting,
            label,
            choices,
            inherited_choice,
            inherited_shown,
            inherited_what,
        } = view;
        let value = self.musician_own(setting);
        let (current, shown) = if self.written(setting).is_none() {
            (
                inherited_choice.to_string(),
                named(inherited_shown, &[(fill::VALUE, value.as_str().into())]),
            )
        } else {
            (value.clone(), value)
        };
        let mut offered = vec![inherited_choice.to_string()];
        offered.extend(choices.iter().map(plain_text));
        vec![Field::choice(ChoiceField {
            label,
            choices: offered,
            current: &current,
            shown: Some(shown),
        })
        .with_clear(inherited_what)]
    }
}
