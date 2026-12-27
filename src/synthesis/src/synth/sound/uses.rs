// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether something in a sound uses an envelope or a modulator: its Amp, its filter or a route of its Mod Matrix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::setting::Setting;

use super::settings::{DISCONNECT_AMP, DISCONNECT_FILTER};
use super::SynthSound;
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::matrix::{SOURCE, VIA};
use crate::synth::{filters, modulators};

impl SynthSound {
    /// Whether something uses an envelope, by its part's word: Env 1 opens the Amp, Env 2 moves the filter, or a Mod
    /// Matrix route reads it. A connection switched off by hand counts too, so that the envelope stays as it is.
    pub(super) fn uses_envelope(&self, part: &str) -> bool {
        let is_connected = match part {
            spec::ENV1 => self.is_on_or_set_by_hand(&DISCONNECT_AMP),
            spec::ENV2 => self.has_filter() && self.is_on_or_set_by_hand(&DISCONNECT_FILTER),
            _ => false,
        };
        is_connected || self.has_route_reading(|word| word == part)
    }

    /// Whether a connection is on, or off since a person switched it off and not since a part's type does.
    fn is_on_or_set_by_hand(&self, connection: &Setting<FlagKind>) -> bool {
        self.own(connection).is_some() || !self.connection_off(connection)
    }

    /// Whether a Mod Matrix route reads a modulator, by its slot's number from 1.
    pub(super) fn uses_modulator(&self, number: usize) -> bool {
        self.has_route_reading(|word| modulators::slot_read(word) == Some(number))
    }

    /// Whether its voices pass through a filter.
    fn has_filter(&self) -> bool {
        self.part_type(SoundWords::FILTER) != filters::NO_FILTER
    }

    /// Whether a Mod Matrix route has a Source or a Via that is one of those asked for, by its word.
    fn has_route_reading(&self, is_asked_for: impl Fn(&str) -> bool) -> bool {
        let reads = |route: &Data| {
            let mut read = [&SOURCE, &VIA].into_iter().filter_map(|end| end.held_in(route));
            read.any(|word| is_asked_for(&word))
        };
        self.items(spec::MATRIX).iter().any(reads)
    }
}
