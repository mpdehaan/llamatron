// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether something in a sound uses an envelope or a modulator, its Amp, its filter or a route of its Mod Matrix, and
//! what a part is called for what it is connected to.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::utils::pairs::lookup;

use super::settings::{DISCONNECT_AMP, DISCONNECT_FILTER};
use super::SynthSound;
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::matrix::{SOURCE, VIA};
use crate::synth::text::{MSG_PART_HEADINGS, MSG_PART_NAMES};
use crate::synth::{filters, modulators};

/// The setting of the connection that an envelope has of its own: Env 1's to the Amp, and Env 2's to the filter.
pub fn envelope_connection(part: &str) -> Option<&'static Setting<FlagKind>> {
    match part {
        spec::ENV1 => Some(&DISCONNECT_AMP),
        spec::ENV2 => Some(&DISCONNECT_FILTER),
        _ => None,
    }
}

impl SynthSound {
    /// Whether something uses an envelope, by its part's word: Env 1 opens the Amp, Env 2 moves the filter, or a Mod
    /// Matrix route reads it. A connection switched off by hand counts too, so that the envelope stays as it is.
    pub(super) fn uses_envelope(&self, part: &str) -> bool {
        let is_connected = match part {
            spec::ENV2 if !self.has_filter() => false,
            _ => envelope_connection(part).is_some_and(|own| self.is_on_or_set_by_hand(own)),
        };
        is_connected || self.has_route_reading(|word| word == part)
    }

    /// Whether a connection is on, or off since a person switched it off and not since a part's type does.
    fn is_on_or_set_by_hand(&self, connection: &Setting<FlagKind>) -> bool {
        self.own(connection).is_some() || !self.connection_off(connection)
    }

    /// Whether a part is an envelope whose own connection is switched off.
    pub fn is_disconnected(&self, part: &str) -> bool {
        envelope_connection(part).is_some_and(|own| self.connection_off(own))
    }

    /// What a part is called over its settings: an envelope by its name and what it is connected to, and by its name
    /// alone while its connection is off.
    pub fn part_title(&self, part: &str) -> &'static str {
        let titles = match self.is_disconnected(part) {
            true => MSG_PART_NAMES,
            false => MSG_PART_HEADINGS,
        };
        lookup(titles, &part).copied().unwrap_or_default()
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
