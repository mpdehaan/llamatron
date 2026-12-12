// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the object privacy check's test, inside the settings library, which reaches every object's values by
//! their words: only a getter of its own on an object with settings is reported, by the mark `flagged`.

impl HasSettings for Panel {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl Panel {
    pub fn level(&self) -> i64 { // flagged
        self.get(&LEVEL)
    }
}

fn written(settings: &Settings, setting: &SettingDeclaration<WholeKind>) -> Option<Data> {
    let held = settings.held(LEVEL.name())?;
    settings.held(setting.name()).cloned().or(Some(held.clone()))
}
