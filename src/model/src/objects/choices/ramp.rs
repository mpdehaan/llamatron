// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ramps a clip's velocity and a scene's tempo take in and out: a ramp's keys.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};

/// A ramp's three keys: the percent it starts and ends at, of a kind of its own, and the bars it takes.
pub struct RampSettings<K: ValueKind> {
    pub start: SettingDeclaration<K>,
    pub end: SettingDeclaration<K>,
    pub over: SettingDeclaration<WholeKind>,
}

impl<K: ValueKind> RampSettings<K> {
    /// The keys of its parts, in the file's order.
    pub(crate) fn ids(&self) -> Vec<SettingId> {
        vec![self.start.id(), self.end.id(), self.over.id()]
    }

    /// The ramp's entries, in the file's order.
    pub(crate) fn entries<O: HasSettings, C>(&'static self) -> Vec<ObjectSetting<O, C>> {
        vec![
            ObjectSetting::of(&self.start),
            ObjectSetting::of(&self.end),
            ObjectSetting::of(&self.over),
        ]
    }
}
