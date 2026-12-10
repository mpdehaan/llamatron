// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one declaration of a setting: its word in the file, its labels, its kind with its limits, the value it starts
//! on, and how a front end is hinted to draw it. Every crate reads and writes the setting through its key.

use crate::editing::control::Control;
use crate::editing::format::Format;
use crate::editing::kind::Kind;
use crate::editing::refusal::Refusal;

#[derive(Clone, Copy)]
pub struct Key<K: Kind> {
    name: &'static str,
    label: &'static str,
    short_label: Option<&'static str>,
    kind: K,
    start: Option<K::Start>,
    control: Option<Control>,
    format: Format,
}

impl<K: Kind> Key<K> {
    pub const fn new(name: &'static str, label: &'static str, kind: K) -> Key<K> {
        Key {
            name,
            label,
            short_label: None,
            kind,
            start: None,
            control: None,
            format: Format::plain(),
        }
    }

    pub const fn starting(self, start: K::Start) -> Key<K> {
        Key { start: Some(start), ..self }
    }

    /// The shorter label a column shows beside the value.
    pub const fn short(self, short_label: &'static str) -> Key<K> {
        Key { short_label: Some(short_label), ..self }
    }

    /// A control other than the kind's own, such as a gauge.
    pub const fn drawn(self, control: Control) -> Key<K> {
        Key { control: Some(control), ..self }
    }

    pub const fn shown_as(self, format: Format) -> Key<K> {
        Key { format, ..self }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn short_label(&self) -> Option<&'static str> {
        self.short_label
    }

    pub fn kind(&self) -> &K {
        &self.kind
    }

    pub fn control(&self) -> Control {
        self.control.unwrap_or_else(|| self.kind.control())
    }

    pub fn format(&self) -> Format {
        self.format
    }

    /// The value the setting plays where it is left out.
    pub fn start(&self) -> K::Value {
        self.start.map_or_else(|| self.kind.unset(), |start| self.kind.started(start))
    }

    /// The value, where the key takes it; otherwise its refusal.
    pub fn checked(&self, value: K::Value) -> Result<K::Value, Refusal> {
        self.kind.checked(self.name, &value)?;
        Ok(value)
    }
}
