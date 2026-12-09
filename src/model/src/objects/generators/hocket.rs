// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hocket generator's settings: the track whose notes it deals out among the tracks that play it.

use llamatron_description::refusal::Refusal;

use crate::file::data::Data;
use crate::objects::generators::names::generator_names;
use crate::objects::generators::GeneratorSettings;

/// A Hocket's settings, through its generator's settings.
pub trait HocketSettings {
    /// The track whose notes the Hocket deals out; None where it names none.
    fn source(&self) -> Option<String>;
    fn set_source(&mut self, track: Option<String>) -> Result<(), Refusal>;
}

impl HocketSettings for GeneratorSettings {
    fn source(&self) -> Option<String> {
        self.written_text(generator_names::SOURCE)
    }

    fn set_source(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::SOURCE, Data::optional_text(track))
    }
}
