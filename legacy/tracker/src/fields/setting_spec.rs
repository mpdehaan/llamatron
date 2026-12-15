// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Describes how a page draws a setting its own way, beyond what the setting's row says.

use llamatron_core::data::Data;

use crate::fields::field::Field;
use crate::fields::settings_target::SettingsTarget;
use crate::prelude::*;

pub(crate) struct SettingSpec<T: SettingsTarget> {
    pub(crate) setting: T::SettingId,
    pub(crate) store_with: Option<fn(&mut App, &T, Option<Data>)>,
    pub(crate) prompt_initial: Option<fn(&App, &T) -> String>,
    pub(crate) build_with: Option<fn(&App, &T) -> Field>,
}

impl<T: SettingsTarget> Clone for SettingSpec<T> {
    fn clone(&self) -> SettingSpec<T> {
        *self
    }
}

impl<T: SettingsTarget> Copy for SettingSpec<T> {}

impl<T: SettingsTarget> SettingSpec<T> {
    /// The spec of a setting its object's row describes: only how its page draws it, the row giving its label, its
    /// choices, its default, its value from above and what its picker says.
    pub(crate) const fn hints(setting: T::SettingId) -> SettingSpec<T> {
        SettingSpec { setting, store_with: None, prompt_initial: None, build_with: None }
    }

    /// None removes the setting.
    pub(crate) fn store(&self, app: &mut App, target: &T, value: Option<Data>) {
        match self.store_with {
            Some(store) => store(app, target, value),
            None => target.write(app, self.setting, value),
        }
    }
}
