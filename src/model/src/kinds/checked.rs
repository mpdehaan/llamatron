// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value held to one of the model's own checks (`validation.rs`), such as a scale's name, a groove, a list of chains
//! or a shape's length, refused in the check's own words; a check that looks a name up in the set is asked again with
//! the set once the object is read.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_core::editing::setting_declaration::{SettingDeclaration, Wording};
use llamatron_core::editing::settings::Settings;

use crate::schema::tables::settings::{Check, Plain};
use crate::schema::validation::{checked, KnownNames};

/// A value of a typed kind, held to one of the model's checks.
pub struct CheckedKind<V> {
    check: Check,
    longest: Option<usize>,
    value: PhantomData<fn() -> V>,
}

impl<V> Clone for CheckedKind<V> {
    fn clone(&self) -> CheckedKind<V> {
        *self
    }
}

impl<V> Copy for CheckedKind<V> {}

impl<V> CheckedKind<V> {
    pub const fn by(check: Check) -> CheckedKind<V> {
        CheckedKind { check, longest: None, value: PhantomData }
    }

    /// The kind, a typed text of it taking at most so many characters, such as a clip's name.
    pub(crate) const fn at_most(self, longest: usize) -> CheckedKind<V> {
        CheckedKind { longest: Some(longest), ..self }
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

    fn taken(&self, _wording: &Wording, data: &Data) -> Result<V, RefusalWithNearest> {
        checked(self.check, &[], data, None)?;
        let value = V::from_plain(&PlainValue::of(Some(data)));
        value.ok_or_else(|| RefusalWithNearest::without_nearest(Refusal::wrong_kind()))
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
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }

    fn longest(&self) -> Option<usize> {
        self.longest
    }

    fn typed(&self, text: &str) -> Result<V, Refusal> {
        V::typed(text)
    }
}

/// A value kept as its data, held to one of the model's checks, such as a built-in synth's sound, which no page shows
/// as one value: it has no plain value, and its object stores it whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckedDataKind {
    check: Check,
    arguments: &'static [Plain],
}

impl CheckedDataKind {
    pub(crate) const fn by(check: Check) -> CheckedDataKind {
        CheckedDataKind { check, arguments: &[] }
    }

    /// Data held to a check that takes the values given, such as a progression's row of the values each chord may name.
    pub(crate) const fn among(check: Check, arguments: &'static [Plain]) -> CheckedDataKind {
        CheckedDataKind { check, arguments }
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
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Data, RefusalWithNearest> {
        checked(self.check, self.arguments, data, None)?;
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

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }
}

/// The settings with a checked setting left out where a name it holds is none the set it is read in has, for a check
/// that looks a name up there, such as a scene's scale.
pub(crate) fn leave_out_unnamed<V>(
    settings: &mut Settings,
    key: &SettingDeclaration<CheckedKind<V>>,
    set: &dyn KnownNames,
) where
    V: AsPlain + Clone + PartialEq + Default + 'static,
{
    let value = key.kind().written(&settings.get(key));
    if checked(key.kind().check, &[], &value, Some(set)).is_err() {
        // Taking a setting out is never refused, and changes nothing where the setting is left out.
        let _ = settings.set(key, None);
    }
}

/// The settings with a name taken out of a checked list of names, the list left out where none is left, such as a
/// generator taken out of a scene's chains.
pub(crate) fn leave_out_listed(
    settings: &mut Settings,
    key: &SettingDeclaration<CheckedKind<Vec<String>>>,
    name: &str,
) {
    let mut names = settings.get(key);
    names.retain(|each| each != name);
    // The names left are names the setting held, which it takes.
    let _ = settings.set(key, Some(names).filter(|names| !names.is_empty()));
}
