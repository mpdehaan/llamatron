// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the object privacy check's test, outside the settings library: each line the check must report carries
//! the mark `flagged`.

impl HasSettings for Clip {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl Clip {
    pub fn repeat(&self) -> i64 { // flagged
        self.get(&REPEAT)
    }

    pub(crate) fn set_repeat(&mut self, repeat: Option<i64>) -> Result<(), ValueError> { // flagged
        self.settings.set(&REPEAT, repeat)
    }

    pub fn own_scale(&self) -> Option<String> { // flagged
        self.settings().own(&SCALE)
    }

    fn loops(&self) -> bool {
        self.get(&LOOP)
    }

    pub fn plays_twice(&self) -> bool {
        self.get(&REPEAT) == 2
    }

    pub fn set_patterns(&mut self, patterns: Option<Vec<String>>) -> Result<(), ValueError> {
        self.forget_morph();
        self.set(&PATTERNS, patterns)
    }

    pub fn renamed(&mut self, rename: &Rename) {
        self.settings.change(&SCALE, |scale| rename.follow_in(scale)); // flagged
    }

    pub fn built_in(&self) -> Option<&Data> {
        self.settings.held(BUILT_IN.name()) // flagged
    }
}

impl Scene {
    pub fn tempo(&self) -> i64 {
        self.get(&TEMPO)
    }
}

fn written(clip: &Clip, settings: &Settings, envelope: &Envelope, rate: f64) -> Vec<Data> {
    let word = scene::TEMPO.id().name(); // flagged
    let heading = Data::map_of(vec![(TYPE.name(), Data::text(word))]); // flagged
    let held = settings.held(word); // flagged
    let level = envelope.held(rate);
    let entry = ENTRY.shown_name();
    vec![heading, held, level, entry, clip.name()]
}

#[cfg(test)]
mod tests {
    fn sample(settings: &Settings) -> Option<&Data> {
        settings.held(REPEAT.name())
    }
}
