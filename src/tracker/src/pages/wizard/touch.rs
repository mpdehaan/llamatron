// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A player's Musician touch settings on the Band tab's player panel, walked from the Musician page's own table: each
//! shows the value the player's type sets, marked as coming from the type, until a person sets it, and Bksp gives it
//! back. The settings that say what plays and what it reads (the instrument, the tracks it follows, the sections
//! table) are the wizard's own and are left out.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_model::schema::validation::plain_data;
use llamatron_names::file_format::TrackSetting;
use llamatron_names::generator_names::MUSICIAN;
use llamatron_strings::legends;
use llamatron_wizard::band_choices::{PlayerChoice, TouchSetting};

use super::marked_choice::MarkedChoice;
use super::names::from;
use super::SharedState;
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
use crate::fields::gauges::{bounded_gauge_text, BoundedNumber};
use crate::tables::generator_views::{view_of, SettingView};
use crate::widgets::controls::from_above::Above;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// One touch setting as the Musician's page shows it: its setting and label, and its choices or its range.
struct TouchView {
    setting: &'static str,
    label: &'static str,
    values: TouchValues,
}

enum TouchValues {
    Choices(ChoiceValues),
    Gauge(GaugeValues),
}

/// A choice's values and the one it has where nothing sets it.
struct ChoiceValues {
    choices: &'static [Plain],
    default: String,
}

/// A gauge's range and the value it has where nothing sets it.
#[derive(Clone, Copy)]
struct GaugeValues {
    lowest: i64,
    highest: i64,
    default: i64,
}

impl TouchValues {
    /// What Bksp brings back where the type does not set the setting: the Musician's own value.
    fn default_text(&self) -> String {
        match self {
            TouchValues::Choices(values) => values.default.clone(),
            TouchValues::Gauge(values) => values.default.to_string(),
        }
    }
}

/// The touch view of a setting of the Musician's page, or None for a setting the wizard sets itself.
fn touch_view(view: &'static SettingView) -> Option<TouchView> {
    match view {
        SettingView::When(when) => touch_view(when.view),
        SettingView::Choice(choice) if choice.setting != TrackSetting::INSTRUMENT => {
            Some(TouchView {
                setting: choice.setting,
                label: choice.label,
                values: TouchValues::Choices(ChoiceValues {
                    choices: choice.choices,
                    default: plain_data(&choice.default).as_written(),
                }),
            })
        }
        SettingView::InheritedChoice(choice) => Some(TouchView {
            setting: choice.setting,
            label: choice.label,
            values: TouchValues::Choices(ChoiceValues {
                choices: choice.choices,
                default: choice.inherited_choice.to_string(),
            }),
        }),
        SettingView::Gauge(gauge) => Some(TouchView {
            setting: gauge.setting,
            label: gauge.label,
            values: TouchValues::Gauge(GaugeValues {
                lowest: gauge.lowest,
                highest: gauge.highest,
                default: gauge.default,
            }),
        }),
        _ => None,
    }
}

/// Every touch setting of the Musician's page, in the page's order.
fn touch_views() -> Vec<TouchView> {
    let Some(view) = view_of(MUSICIAN) else {
        return Vec::new();
    };
    view.every_setting()
        .into_iter()
        .filter_map(touch_view)
        .collect()
}

/// A setting's value in a list of settings.
fn value_in(settings: &[TouchSetting], setting: &str) -> Option<Data> {
    settings
        .iter()
        .find(|(name, _)| *name == setting)
        .map(|(_, value)| value.clone())
}

/// One player and where its touch settings come from: the page's state, the player's place, a person's choices and
/// what the player's type sets.
pub(super) struct PlayerTouch<'a> {
    pub(super) state: &'a SharedState,
    pub(super) player: usize,
    pub(super) choice: &'a PlayerChoice,
    pub(super) from_type: &'a [TouchSetting],
}

impl PlayerTouch<'_> {
    pub(super) fn fields(&self) -> Vec<Field> {
        touch_views().iter().map(|view| self.field(view)).collect()
    }

    fn field(&self, view: &TouchView) -> Field {
        let typed = value_in(self.from_type, view.setting);
        let field = match &view.values {
            TouchValues::Choices(values) => self.choice_field(view, values, typed.as_ref()),
            TouchValues::Gauge(values) => self.gauge_field(view, *values, typed.as_ref()),
        };
        let (state, player, setting) = (self.state.clone(), self.player, view.setting);
        let field = field.on_clear(move |_| set_touch(&state, player, setting, None));
        if self.choice.touch_of(view.setting).is_none() {
            return field;
        }
        match typed {
            Some(_) => field.with_clear(legends::MSG_FROM_TYPE_WHAT),
            None => field.with_clear(&view.values.default_text()),
        }
    }

    fn choice_field(&self, view: &TouchView, values: &ChoiceValues, typed: Option<&Data>) -> Field {
        let chosen = self.choice.touch_of(view.setting).map(Data::as_written);
        let named: Vec<(String, String)> = values
            .choices
            .iter()
            .map(|choice| {
                (
                    plain_data(choice).as_written(),
                    plain_data(choice).as_written(),
                )
            })
            .collect();
        let field = match typed {
            Some(typed) => MarkedChoice {
                label: view.label,
                above: Above::Type,
                given: typed.as_written(),
                given_name: typed.as_written(),
                chosen,
                values: named,
            }
            .field(),
            None => {
                let current = chosen.unwrap_or_else(|| values.default.clone());
                let choices = named.into_iter().map(|(value, _)| value).collect();
                Field::choice(ChoiceField {
                    label: view.label,
                    choices,
                    current: &current,
                    ..ChoiceField::default()
                })
            }
        };
        let (state, player, setting) = (self.state.clone(), self.player, view.setting);
        field.on_change(move |_, edit| choose_touch(&state, player, setting, edit))
    }

    fn gauge_field(&self, view: &TouchView, values: GaugeValues, typed: Option<&Data>) -> Field {
        let chosen = self.choice.touch_of(view.setting).and_then(Data::as_i64);
        let from_type = typed.and_then(Data::as_i64);
        let number = chosen.or(from_type).unwrap_or(values.default);
        let value = if chosen.is_none() && from_type.is_some() {
            from(Above::Type, &number.to_string())
        } else {
            number.to_string()
        };
        let steps = (values.highest - values.lowest).max(1) as usize;
        let shown = bounded_gauge_text(&BoundedNumber {
            number,
            lowest: values.lowest,
            highest: values.highest,
            value: &value,
            layout: GaugeLayout::Bare(steps),
        });
        let (state, player, setting) = (self.state.clone(), self.player, view.setting);
        Field::number(NumberField {
            label: view.label,
            number: Some(number),
            lowest: Some(values.lowest),
            highest: Some(values.highest),
            start: number,
            shown: Some(shown),
            ..NumberField::default()
        })
        .on_change(move |_, edit| choose_touch(&state, player, setting, edit))
    }
}

fn set_touch(state: &SharedState, player: usize, setting: &'static str, value: Option<Data>) {
    state.borrow_mut().set_touch(player, setting, value);
}

fn choose_touch(state: &SharedState, player: usize, setting: &'static str, edit: &Edit) {
    let value = match edit {
        Edit::Choice(chosen) => Data::text(chosen),
        Edit::Number(number) => Data::whole(*number),
        _ => return,
    };
    set_touch(state, player, setting, Some(value));
}
