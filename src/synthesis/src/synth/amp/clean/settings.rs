// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Clean amp's settings as an object: its Response and its Character, set only in the file, so that it draws no
//! rows of its own.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::AMP_CHARACTER;
use crate::constants::spec;
use crate::settings::{part_data, Whole, Written};
use crate::synth::amp::{amp_tab, AmpKind, AmpPart, RESPONSE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CleanAmp {
    response: Whole,
    character: Whole,
}

impl CleanAmp {
    /// How Env 1 opens it, in percent from linear to exponential.
    pub fn response(&self) -> i64 {
        self.response.played()
    }

    pub fn set_response(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.response.set(percent)
    }

    /// How warmly it rounds off its loudest moments, in percent.
    pub fn character(&self) -> i64 {
        self.character.played()
    }

    pub fn set_character(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.character.set(percent)
    }

    /// The Amp as the voice, or a mixer holding it open, plays it.
    pub fn compiled(&self) -> AmpPart {
        AmpPart::of(AmpKind::Clean, self.response.as_read(), 0.0, self.character.as_read())
    }
}

impl Edited for CleanAmp {
    fn from_data(data: &Data) -> CleanAmp {
        CleanAmp {
            response: Whole::read(&RESPONSE, data),
            character: Whole::read(&AMP_CHARACTER, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.response.write(&mut written);
        self.character.write(&mut written);
        part_data(spec::CLEAN, written)
    }

    fn tabs(&self) -> Vec<Tab<CleanAmp, ()>> {
        amp_tab()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_clean_amps_settings_come_back_from_their_data_with_defaults_left_out() {
        let warm = 40;
        let set = part_of(spec::CLEAN, &[(spec::AMP_CHARACTER, Data::whole(warm))]);
        a_round_trip_keeps_what_is_set::<CleanAmp>(&set);
        let starting = CleanAmp::from_data(&part_of(spec::CLEAN, &[]));
        assert_eq!(starting.to_data(), part_of(spec::CLEAN, &[]));
    }

    #[test]
    fn a_clean_amps_character_refuses_more_than_full() {
        let mut amp = CleanAmp::from_data(&part_of(spec::CLEAN, &[]));
        let (full, past_it) = (100, 101);
        assert!(amp.set_character(Some(full)).is_ok());
        assert!(amp.set_character(Some(past_it)).is_err());
        assert_eq!(amp.character(), full);
    }
}
