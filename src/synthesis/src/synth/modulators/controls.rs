// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's MIDI CCs, each gliding from its last value to the one its newest message sets, worked out a sample at a
//! time for the CCs its Mod Matrix reads, so that a CC moves what it modulates without steps.

use std::ops::Range;

use llamatron_core::data::Data;

use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::{HIGHEST_CONTROL, MAX_CC_VALUE, MOST_FRAMES};
use crate::synth::matrix;

/// How many MIDI CCs there are.
pub const CONTROL_COUNT: usize = HIGHEST_CONTROL as usize + 1;

/// Each CC's glide, and what each CC the matrix reads gave each sample of the chunk now playing.
pub struct ControlBank {
    glides: [Smoother; CONTROL_COUNT],
    /// The CCs the matrix reads, by number, and each one's place among them, none for a CC it does not read.
    read: Vec<u8>,
    places: [Option<u8>; CONTROL_COUNT],
    now: Vec<Vec<f64>>,
    rate: f64,
}

impl ControlBank {
    /// The CCs of an instrument whose Mod Matrix has these slots, every CC at 0.
    pub fn compiled(slots: &[Data], rate: f64) -> ControlBank {
        let read = matrix::controls_read(slots);
        let mut places = [None; CONTROL_COUNT];
        for (place, number) in read.iter().enumerate() {
            places[*number as usize] = Some(place as u8);
        }
        ControlBank {
            glides: [Smoother::at(0.0, GLIDE_SECONDS, rate); CONTROL_COUNT],
            now: vec![vec![0.0; MOST_FRAMES]; read.len()],
            read,
            places,
            rate,
        }
    }

    /// Take a CC's new value, 0 to 127: one the matrix reads glides there from where it stands; any other stands there
    /// at once, so that a route an edit adds starts from it.
    pub fn set(&mut self, number: usize, value: f64) {
        let Some(glide) = self.glides.get_mut(number) else {
            return;
        };
        let value = (value / MAX_CC_VALUE).clamp(0.0, 1.0);
        match self.places[number] {
            Some(_) => glide.set_target(value),
            None => *glide = Smoother::at(value, GLIDE_SECONDS, self.rate),
        }
    }

    /// Go on from the CCs of the sound an edit replaces: each where it stood, gliding on to where it was going, and one
    /// this sound does not read standing at its newest value.
    pub fn carry(&mut self, from: &ControlBank) {
        for (number, glide) in self.glides.iter_mut().enumerate() {
            let old = &from.glides[number];
            *glide = match self.places[number] {
                Some(_) => *old,
                None => Smoother::at(old.target(), GLIDE_SECONDS, self.rate),
            };
        }
    }

    /// Work out a part of the chunk of every CC the matrix reads, its places from where the last part ended.
    pub fn advance(&mut self, part: Range<usize>) {
        let part = part.start.min(MOST_FRAMES)..part.end.min(MOST_FRAMES);
        for (number, values) in self.read.iter().zip(self.now.iter_mut()) {
            let glide = &mut self.glides[*number as usize];
            for value in &mut values[part.clone()] {
                glide.advance();
                *value = glide.value();
            }
        }
    }

    /// A CC's value, from 0 to 1, at a sample of the chunk now playing.
    #[inline]
    pub fn at(&self, number: u8, sample: usize) -> f64 {
        let number = number as usize;
        match self.places.get(number).copied().flatten() {
            Some(place) => self.now[place as usize].get(sample).copied().unwrap_or(0.0),
            None => self.glides.get(number).map_or(0.0, Smoother::value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::RATE;

    /// The slots of a matrix with one route, from the mod wheel to the cutoff.
    fn wheel_on_cutoff() -> Vec<Data> {
        let (wheel_source, amount) = ("cc1", 50);
        vec![Data::map_of(vec![
            (spec::SOURCE, Data::text(wheel_source)),
            (spec::VIA, Data::text(spec::NONE)),
            (spec::DESTINATION, Data::text(spec::CUTOFF)),
            (spec::AMOUNT, Data::Whole(amount)),
        ])]
    }

    /// A CC the matrix reads, sent from 0 to its highest, glides there over about its glide time, never stepping or
    /// passing it; one the matrix does not read stands at its value at once.
    #[test]
    fn a_read_cc_glides_to_its_value_and_another_stands_there() {
        let (wheel, other) = (1, 2);
        let mut bank = ControlBank::compiled(&wheel_on_cutoff(), RATE);
        bank.set(wheel, MAX_CC_VALUE);
        bank.set(other, MAX_CC_VALUE);
        let time = (GLIDE_SECONDS * RATE) as usize;
        bank.advance(0..time);
        let one_time_constant = 1.0 - (-1.0f64).exp();
        let near = 0.01;
        let reached = bank.at(wheel as u8, time - 1);
        assert!((reached - one_time_constant).abs() < near, "{reached}");
        let most_step = 1.0 / time as f64;
        for sample in 1..time {
            let step = bank.at(wheel as u8, sample) - bank.at(wheel as u8, sample - 1);
            assert!((0.0..=most_step).contains(&step), "{step} at {sample}");
        }
        assert_eq!(bank.at(other as u8, 0), 1.0);
    }

    /// A sound an edit compiles goes on from the old one's CCs: a read CC from where it stood on its glide, another at
    /// its newest value.
    #[test]
    fn an_edited_sound_goes_on_from_the_old_ones_ccs() {
        let wheel = 1;
        let mut old = ControlBank::compiled(&wheel_on_cutoff(), RATE);
        old.set(wheel, MAX_CC_VALUE);
        let partway = 100;
        old.advance(0..partway);
        let stood = old.at(wheel as u8, partway - 1);
        let mut new = ControlBank::compiled(&wheel_on_cutoff(), RATE);
        new.carry(&old);
        new.advance(0..1);
        assert!(new.at(wheel as u8, 0) > stood && new.at(wheel as u8, 0) < 1.0);
        let mut edited = ControlBank::compiled(&[], RATE);
        edited.carry(&old);
        assert_eq!(edited.at(wheel as u8, 0), 1.0);
    }
}
