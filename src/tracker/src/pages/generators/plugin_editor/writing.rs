// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a generator's setting takes: the value a view's edit writes, checked against the setting's limits and its
//! choices.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{GENERATOR_RESTART, RESTARTS};
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::schema::tables::settings::{Described, Plain};
use llamatron_names::file_format;
use llamatron_strings::marks;

use super::made::setting_name;
use crate::fields::field::Edit;
use crate::tables::generator_views::{
    ChoiceView, GaugeView, InheritedChoiceView, NumberView, SettingView, ToggleView,
};
use crate::ui::app::App;

pub(super) fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn plain_data(value: &Plain) -> Data {
    match value {
        Plain::Text(text) => Data::text(text),
        Plain::Whole(whole) => Data::whole(*whole),
        Plain::Float(number) => Data::Float(*number),
        Plain::Flag(flag) => Data::Bool(*flag),
        Plain::Null => Data::Null,
        Plain::List(items) => Data::List(items.iter().map(plain_data).collect()),
    }
}

/// The setting an edit of a view writes and the value it writes there, None leaving it out of the file where the value is
/// the one the generator takes unwritten; or None where the edit writes nothing of the view's own.
pub fn view_write(
    view: &SettingView,
    edit: &Edit,
    mode: Option<&str>,
) -> Option<(&'static str, Option<Data>)> {
    if let SettingView::When { view, .. } = view {
        return view_write(view, edit, mode);
    }
    if *edit == Edit::Clear {
        return setting_name(view).map(|setting| (setting, None));
    }
    let written = match (view, edit) {
        (
            SettingView::Choice(ChoiceView {
                setting,
                choices,
                default,
                ..
            }),
            Edit::Choice(chosen),
        ) => {
            let value = choices
                .iter()
                .find(|choice| plain_text(choice) == *chosen)
                .map_or_else(|| Data::text(chosen), plain_data);
            (*setting, (value != plain_data(default)).then_some(value))
        }
        (
            SettingView::InheritedChoice(InheritedChoiceView {
                setting,
                inherited_choice,
                ..
            }),
            Edit::Choice(chosen),
        ) => (
            *setting,
            (chosen != inherited_choice).then(|| Data::text(chosen)),
        ),
        (SettingView::Track { setting, .. }, Edit::Choice(chosen)) => (
            *setting,
            (chosen != marks::MSG_NONE_SHOWN).then(|| Data::text(chosen)),
        ),
        (
            SettingView::Number(NumberView {
                setting, default, ..
            }),
            Edit::Number(number),
        ) => {
            let unwritten = match default {
                Some(default) => plain_data(default) == Data::whole(*number),
                None => *number == 0,
            };
            (*setting, (!unwritten).then_some(Data::whole(*number)))
        }
        (
            SettingView::Gauge(GaugeView {
                setting, default, ..
            }),
            Edit::Number(number),
        ) => (
            *setting,
            (number != default).then_some(Data::whole(*number)),
        ),
        (
            SettingView::Octave {
                setting, default, ..
            },
            Edit::Number(number),
        ) => (
            *setting,
            (number != default).then_some(Data::whole(*number)),
        ),
        (
            SettingView::Toggle(ToggleView {
                setting,
                default,
                by_mode,
                ..
            }),
            Edit::Toggle(on),
        ) => {
            let in_mode = by_mode
                .and_then(|by_mode| {
                    by_mode
                        .iter()
                        .find(|(chosen, _)| Some(plain_text(chosen).as_str()) == mode)
                })
                .map_or(*default, |(_, on)| *on);
            (*setting, (*on != in_mode).then_some(Data::Bool(*on)))
        }
        (SettingView::Time { setting, first, .. }, Edit::Choice(chosen)) => (
            *setting,
            (Some(chosen.as_str()) != *first).then(|| Data::text(chosen)),
        ),
        (SettingView::Restart, Edit::Choice(chosen)) => (
            GENERATOR_RESTART,
            (chosen != RESTARTS[0]).then(|| Data::text(chosen)),
        ),
        _ => return None,
    };
    Some(written)
}

/// The lowest and highest number a generator's setting may hold, as its table of settings describes it.
pub(super) fn setting_limits(kind: &str, setting: &str) -> (i64, i64) {
    let table = llamatron_model::objects::named::plugin_table(kind).unwrap_or(&[]);
    match table
        .iter()
        .find(|found| found.name == setting)
        .map(|found| found.described)
    {
        Some(Described::WholeNumber {
            lowest, highest, ..
        }) => (lowest.unwrap_or(i64::MIN), highest.unwrap_or(i64::MAX)),
        _ => (i64::MIN, i64::MAX),
    }
}

/// What a drift's scale or root may be, (none) aside: the set's scales by name, or the roots.
pub(super) fn drift_choices(app: &App, setting: &str) -> Vec<String> {
    if setting.ends_with("_scale") {
        let names: Vec<String> = app
            .document
            .get_setlist()
            .items(file_format::Section::SCALES)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        return crate::settings::sorted_names(&names);
    }
    llamatron_model::values::tables::note::ROOT_NAMES
        .iter()
        .map(|name| name.to_string())
        .collect()
}

/// The lowest and highest octave a generator's setting may hold, as its table of settings describes it.
pub(crate) fn octave_limits(kind: &str, setting: &str) -> (i64, i64) {
    let table = llamatron_model::objects::named::plugin_table(kind).unwrap_or(&[]);
    match table
        .iter()
        .find(|found| found.name == setting)
        .map(|found| found.described)
    {
        Some(Described::WholeNumber {
            lowest, highest, ..
        }) => (lowest.unwrap_or(MIN_OCTAVE), highest.unwrap_or(MAX_OCTAVE)),
        _ => (MIN_OCTAVE, MAX_OCTAVE),
    }
}

pub(super) fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
    }
}
