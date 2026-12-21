// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one declaration of a setting: its word in the file, its labels, its kind with its limits, the value it starts
//! on, the text it refuses a value with, and how a front end is hinted to draw it. Every crate reads and writes the
//! setting through this declaration.

use crate::data::Data;
use crate::editing::control::ControlKind;
use crate::editing::format::Format;
use crate::editing::kind::ValueKind;
use crate::editing::value_error::{NearestValueError, ValueError};

/// How a setting's refusals name it: its word in the file, and the text it refuses a value with, where it has its own;
/// otherwise its kind's.
#[derive(Clone, Copy, Debug)]
pub struct Wording {
    pub name: &'static str,
    pub text: Option<&'static str>,
}

impl Wording {
    /// The setting's own text, else the kind's.
    pub fn text_or(&self, kind_text: &'static str) -> &'static str {
        self.text.unwrap_or(kind_text)
    }
}

/// A setting named with its kind set aside, so that settings of several kinds stand in one list; one place of a list setting,
/// such as one of a drum's knobs, is named apart from the list's other places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SettingId {
    name: &'static str,
    place: Option<usize>,
}

impl SettingId {
    /// The setting's word in the file.
    pub fn name(self) -> &'static str {
        self.name
    }

    /// The id of one place of the list setting, counted from 0.
    pub const fn at(self, place: usize) -> SettingId {
        SettingId { name: self.name, place: Some(place) }
    }

    /// The id of the setting's second entry, standing again elsewhere on its object's page.
    pub const fn again(self) -> SettingId {
        self.at(SECOND_ENTRY)
    }
}

/// The place that names apart the second entry of a setting.
const SECOND_ENTRY: usize = 1;

/// Whether a setting plays a start of its own when left out, or nothing of its own, such as a scene's tempo, which
/// plays its song's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unset {
    PlaysItsDefault,
    PlaysNothing,
}

#[derive(Clone, Copy)]
pub struct Setting<K: ValueKind> {
    name: &'static str,
    label: &'static str,
    short_label: Option<&'static str>,
    remark: Option<&'static str>,
    kind: K,
    default: Option<K::Default>,
    unset_value: Option<K::Default>,
    unset: Unset,
    error_text: Option<&'static str>,
    control: Option<ControlKind>,
    format: Format,
}

impl<K: ValueKind> Setting<K> {
    pub const fn new(name: &'static str, label: &'static str, kind: K) -> Setting<K> {
        Setting {
            name,
            label,
            short_label: None,
            remark: None,
            kind,
            default: None,
            unset_value: None,
            unset: Unset::PlaysItsDefault,
            error_text: None,
            control: None,
            format: Format::plain(),
        }
    }

    /// A setting that plays nothing of its own when left out: it is written whenever it is set, whatever it holds.
    pub const fn optional(name: &'static str, label: &'static str, kind: K) -> Setting<K> {
        Setting { unset: Unset::PlaysNothing, ..Setting::new(name, label, kind) }
    }

    pub const fn defaulting_to(self, default: K::Default) -> Setting<K> {
        Setting { default: Some(default), ..self }
    }

    /// What an optional setting shows and steps from while it is left out, such as a loudness of 100%; it is no
    /// default, so the setting stays written at that value.
    pub const fn with_unset_value(self, unset_value: K::Default) -> Setting<K> {
        Setting { unset_value: Some(unset_value), ..self }
    }

    /// The shorter label a column shows beside the value.
    pub const fn short(self, short_label: &'static str) -> Setting<K> {
        Setting { short_label: Some(short_label), ..self }
    }

    /// The text the setting refuses a value with, in place of its kind's.
    pub const fn error_text(self, text: &'static str) -> Setting<K> {
        Setting { error_text: Some(text), ..self }
    }

    /// A control other than the kind's own, such as a gauge.
    pub const fn drawn(self, control: ControlKind) -> Setting<K> {
        Setting { control: Some(control), ..self }
    }

    /// The line a page shows directly under the setting's field, such as which sound uses it.
    pub const fn with_remark(self, remark: &'static str) -> Setting<K> {
        Setting { remark: Some(remark), ..self }
    }

    pub const fn formatted_as(self, format: Format) -> Setting<K> {
        Setting { format, ..self }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub const fn id(&self) -> SettingId {
        SettingId { name: self.name, place: None }
    }

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn short_label(&self) -> Option<&'static str> {
        self.short_label
    }

    pub fn remark(&self) -> Option<&'static str> {
        self.remark
    }

    pub fn kind(&self) -> &K {
        &self.kind
    }

    pub(crate) fn control(&self) -> ControlKind {
        self.control.unwrap_or_else(|| self.kind.control())
    }

    pub fn format(&self) -> Format {
        self.format
    }

    pub(crate) fn wording(&self) -> Wording {
        Wording { name: self.name, text: self.error_text }
    }

    /// Whether the setting plays nothing of its own when left out.
    pub(crate) fn is_optional(&self) -> bool {
        self.unset == Unset::PlaysNothing
    }

    /// The value the setting plays where it is left out; an optional setting's kind's default, which a caller of an
    /// optional setting reads through its own value instead.
    pub fn default_value(&self) -> K::Value {
        self.default
            .map_or_else(|| self.kind.kind_default(), |default| self.kind.default_value(default))
    }

    /// What the setting shows and steps from while it is left out, where it names a value for that.
    pub(crate) fn unset_value(&self) -> Option<K::Value> {
        self.unset_value.map(|unset_value| self.kind.default_value(unset_value))
    }

    /// The value some data gives, where the setting takes it; otherwise its refusal, with the nearest value it takes.
    pub fn taken(&self, data: &Data) -> Result<K::Value, NearestValueError> {
        self.kind.taken(&self.wording(), data)
    }

    /// What it plays in some data of settings by name, such as a part's or a mixer's: the value the data holds for it
    /// where the setting takes that, else its default.
    pub fn value_in(&self, data: &Data) -> K::Value {
        self.held_in(data).unwrap_or_else(|| self.default_value())
    }

    /// The value some data of settings by name holds for it, where the setting takes that; None where it holds none.
    pub fn held_in(&self, data: &Data) -> Option<K::Value> {
        data.get(self.name).and_then(|held| self.taken(held).ok())
    }

    /// The value, where the setting takes it; otherwise its refusal.
    pub(crate) fn checked(&self, value: &K::Value) -> Result<K::Value, ValueError> {
        self.taken(&self.kind.written(value)).map_err(|error| error.error)
    }
}
