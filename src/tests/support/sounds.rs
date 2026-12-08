// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in sound and its instrument built as data, never written as text.

use llamatron_backend::parts::{Condition, Control, Layout, LayoutItem};
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_names::file_format::{FileLayout, InstrumentKind, InstrumentRole, InstrumentSetting};
use llamatron_names::{part_values, problem_keys};
use llamatron_tracker::tables::sounds::described;

/// Where the drums sound from, which a spec needs and these tests do not.
pub const DRUMS_FROM: i64 = 36;

/// A map of settings, built as data.
pub fn settings(pairs: &[(&str, Data)]) -> Data {
    Data::Map(
        pairs
            .iter()
            .map(|(key, value)| (Data::text(key), value.clone()))
            .collect(),
    )
}

/// A list of settings maps, built as data.
pub fn list(items: Vec<Data>) -> Data {
    Data::List(items)
}

/// A built-in instrument, made up for a test, playing a sound.
pub fn built_in(sound: Data) -> Instrument {
    let instrument = settings(&[
        (FileLayout::NAME, Data::text(problem_keys::TRIED)),
        (
            InstrumentSetting::KIND,
            Data::text(InstrumentKind::BUILT_IN),
        ),
        (InstrumentSetting::ROLE, Data::text(InstrumentRole::NORMAL)),
        (InstrumentSetting::SOUND, sound),
    ]);
    Instrument::from_data(&instrument).expect("the scenario's instrument is valid")
}

/// A type's settings, in order.
pub fn type_settings(kind: &str) -> Vec<&'static str> {
    described(kind).map_or_else(Vec::new, |part| {
        part.settings.iter().map(|setting| setting.key).collect()
    })
}

/// How a type shows one of its settings.
pub fn setting_control(kind: &str, name: &str) -> Option<Control> {
    let setting = described(kind)?.setting(name)?;
    Some(setting.control)
}

/// Whether a setting of a type shows only with the part's Circuit set to Modded.
pub fn modded_only(kind: &str, name: &str) -> bool {
    let Some(Layout::Items(items)) = described(kind).map(|part| part.layout) else {
        return false;
    };
    items.iter().any(|item| {
        matches!(item, LayoutItem::When(Condition::Is(key, value), setting)
            if *key == part_values::CIRCUIT && *value == part_values::MODDED && setting.key == name)
    })
}
