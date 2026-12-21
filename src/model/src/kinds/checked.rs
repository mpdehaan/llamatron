// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value held to its setting's own check, declared beside its object, such as a scale's name, a groove, a list of generators
//! or a shape's length, refused in the check's own words; a check that looks a name up in the set is asked again with
//! the set once the object is read.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::{KindValues, LabeledChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::setting::{Setting, Wording};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::schema::validation::{Check, KnownNames};

/// A value of a typed kind, held to one of the model's checks.
pub struct CheckedKind<V> {
    check: Check,
    longest: Option<usize>,
    listed: Option<&'static [&'static str]>,
    value: PhantomData<fn() -> V>,
}

impl<V> Clone for CheckedKind<V> {
    fn clone(&self) -> CheckedKind<V> {
        *self
    }
}

impl<V> Copy for CheckedKind<V> {}

impl<V> CheckedKind<V> {
    pub(crate) const fn by(check: Check) -> CheckedKind<V> {
        CheckedKind { check, longest: None, listed: None, value: PhantomData }
    }

    /// The kind, a typed text of it taking at most so many characters, such as a clip's name.
    pub(crate) const fn at_most(self, longest: usize) -> CheckedKind<V> {
        CheckedKind { longest: Some(longest), ..self }
    }

    /// The kind, picked from a list of its values as the file writes them, such as a time signature's.
    pub(crate) const fn listing(self, words: &'static [&'static str]) -> CheckedKind<V> {
        CheckedKind { listed: Some(words), ..self }
    }
}

impl<V: AsPlain + Clone + PartialEq + Default + 'static> ValueKind for CheckedKind<V> {
    type Value = V;
    /// A default made by a function, as a typed value such as a song's tempo cannot be a constant.
    type Default = fn() -> V;

    fn default_value(&self, default: fn() -> V) -> V {
        default()
    }

    fn kind_default(&self) -> V {
        V::default()
    }

    fn taken(&self, _wording: &Wording, data: &Data) -> Result<V, NearestValueError> {
        (self.check)(data, None)?;
        let value = V::from_plain(&PlainValue::of(Some(data)));
        value.ok_or_else(|| NearestValueError::without_nearest(ValueError::wrong_kind()))
    }

    fn written(&self, value: &V) -> Data {
        value.to_plain().into_data().unwrap_or(Data::Null)
    }

    fn to_plain(&self, value: &V) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<V> {
        V::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        match self.listed {
            Some(words) => KindValues::Listed(
                words.iter().map(|word| LabeledChoice::word(word, (*word).to_string())).collect(),
            ),
            None => KindValues::Text,
        }
    }

    fn control(&self) -> ControlKind {
        match self.listed {
            Some(_) => ControlKind::Chosen,
            None => ControlKind::Typed,
        }
    }

    fn longest(&self) -> Option<usize> {
        self.longest
    }

    /// The value a typed text stands for; refused where it is longer than the kind takes typed.
    fn typed(&self, text: &str) -> Result<V, ValueError> {
        let count = text.chars().count();
        match self.longest {
            Some(most) if count > most => Err(ValueError::new(named(
                errors::ERR_NAME_TOO_LONG,
                &[(fill::MOST, most.into()), (fill::COUNT, count.into())],
            ))),
            _ => V::typed(text),
        }
    }
}

/// A value kept as its data, held to one of the model's checks, such as a built-in synth's sound, which no page shows
/// as one value: it has no plain value, and its object stores it whole.
#[derive(Clone, Copy, Debug)]
pub struct CheckedDataKind {
    check: Check,
}

impl CheckedDataKind {
    pub(crate) const fn by(check: Check) -> CheckedDataKind {
        CheckedDataKind { check }
    }
}

impl ValueKind for CheckedDataKind {
    type Value = Data;
    type Default = ();

    fn default_value(&self, _default: ()) -> Data {
        Data::Null
    }

    fn kind_default(&self) -> Data {
        Data::Null
    }

    /// The data, where the check takes it; otherwise the check's refusal, with the nearest value the check names.
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Data, NearestValueError> {
        (self.check)(data, None)?;
        Ok(data.clone())
    }

    fn written(&self, value: &Data) -> Data {
        value.clone()
    }

    fn to_plain(&self, _value: &Data) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<Data> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    /// No page types data kept as it is, which has an editor of its own.
    fn control(&self) -> ControlKind {
        ControlKind::OwnEditor
    }
}

/// The settings with a checked setting left out where a name it holds is none the set it is read in has, for a check
/// that looks a name up there, such as a scene's scale.
pub(crate) fn leave_out_unnamed<V>(
    settings: &mut Settings,
    key: &Setting<CheckedKind<V>>,
    set: &dyn KnownNames,
) where
    V: AsPlain + Clone + PartialEq + Default + 'static,
{
    let value = key.kind().written(&settings.get(key));
    if (key.kind().check)(&value, Some(set)).is_err() {
        settings.unset(key);
    }
}

/// The settings with a name taken out of a checked list of names, the list left out where none is left, such as a
/// generator taken out of a scene's generators.
pub(crate) fn leave_out_listed(
    settings: &mut Settings,
    key: &Setting<CheckedKind<Vec<String>>>,
    name: &str,
) -> Result<(), ValueError> {
    let mut names = settings.get(key);
    names.retain(|each| each != name);
    settings.set(key, Some(names).filter(|names| !names.is_empty()))
}

/// Whether a checked list of names holds a name, as `get` reads the list, without copying the names where the store
/// holds them as the check takes them, as a clip's patterns are asked of every clip for each pattern shown.
pub(crate) fn is_listed(
    settings: &Settings,
    key: &Setting<CheckedKind<Vec<String>>>,
    name: &str,
) -> bool {
    let held = settings.written(key).filter(|held| (key.kind().check)(held, None).is_ok());
    let is_name =
        |item: &Data| item.as_str().map_or_else(|| item.as_written() == name, |text| text == name);
    match held.and_then(Data::as_list) {
        Some(items) => items.iter().any(is_name),
        None => settings.get(key).iter().any(|each| each == name),
    }
}
