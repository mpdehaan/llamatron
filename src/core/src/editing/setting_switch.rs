// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A switch that turns other settings of its object off: while it is off, they do nothing and cannot be changed.

use crate::editing::described::HasSettings;
use crate::editing::kinds::flag::FlagKind;
use crate::editing::setting::Setting;
use crate::editing::visibility::Visibility;

/// It turns its settings off only where it shows: a setting that two modes of an object share follows the switch of the
/// mode that the object is in.
pub(crate) struct SettingSwitch<O, C> {
    pub(crate) setting: &'static Setting<FlagKind>,
    pub(crate) visibility: Visibility<O, C>,
}

impl<O: HasSettings, C> SettingSwitch<O, C> {
    pub(crate) fn is_off(&self, object: &O, context: &C) -> bool {
        self.visibility.is_visible(object, context) && !object.get(self.setting)
    }
}
