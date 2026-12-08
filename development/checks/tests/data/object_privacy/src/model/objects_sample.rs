// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the object privacy check's test, inside the model: each line the check must report carries the mark
//! `flagged`.

impl Clip {
    pub fn stored_value(&self, name: &str) -> Option<&Data> { // flagged
        self.settings.get(name)
    }

    pub(crate) fn set_written(&mut self, name: &str, value: Option<Data>) { // flagged
        self.settings.put(name, value);
    }
}

impl Scene {
    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    pub fn name(&self) -> Option<String> {
        self.stored_value(NAME).and_then(Data::as_text)
    }
}

impl GeneratorSettings {
    pub fn stored_value(&self, name: &str) -> Option<&Data> { // flagged
        self.data.get(name)
    }
}
