// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Reverb 1 (../llamatron_designs/notes/synthesis/EFFECTS_RESEARCH.md, 7.8): a small tank of sixteen-bit words at 20 kHz,
//! behind steep filters and ranging converters.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet as _;

use super::chorus::Reverb1Chorus;
use super::converter::{to_sample, to_word};
use super::filters::{Elliptic, EMPHASIS};
use super::machine_settings::Reverb1Values;
use super::programs::{Reverb1Structure, HALVES, PROGRAMS};
use super::settings::{Reverb1Effect, Reverb1Program};
use super::tank::Reverb1Tank;
use super::{INNER_RATE, PROGRAM};
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::resample::{Resampler, StereoPair};
use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};
use crate::effects::pictures::{tail_picture, TailBounds};
use crate::pictures::Picture;

/// The sample the converter's top stands for.
const FULL_SCALE: f64 = 2.0;
/// What the Chorus program's sound is turned by: nothing, since it is heard as loud as the sound it takes.
const CHORUS_HEARD: f64 = 1.0;

enum Reverb1Mode {
    Reverb(Box<Reverb1Tank>),
    Chorus(Box<Reverb1Chorus>),
}

/// One side's filters, into the converters or out of them.
struct SideFilters {
    emphasis: FirstOrderShelf,
    elliptic: Elliptic,
}

pub(crate) struct Reverb1 {
    resampler: Resampler,
    machine: Reverb1Mode,
    input: [SideFilters; HALVES],
    output: [SideFilters; HALVES],
    tail_seconds: f64,
    rate: f64,
    /// What its program's wet sound is turned by, as a gain.
    heard: f64,
}

impl SideFilters {
    fn new(emphasis: ShelfCorners, rate: f64) -> SideFilters {
        SideFilters {
            emphasis: FirstOrderShelf::new(emphasis, rate),
            elliptic: Elliptic::new(rate),
        }
    }

    fn reset(&mut self) {
        self.emphasis.reset();
        self.elliptic.reset();
    }

    #[inline]
    fn process(&mut self, sample: f64) -> f64 {
        self.elliptic.process(self.emphasis.process(sample))
    }
}

/// The program a name stands for; the Chorus program is none of them.
fn program_of(chosen: Reverb1Program) -> Option<&'static Reverb1Structure> {
    PROGRAMS.iter().find(|program| program.name == chosen.word())
}

/// The highest frequency that its converters pass whole, in hertz: past it their filters fall steeply.
const TOP_HERTZ: f64 = 7_000.0;

/// The picture of a Reverb 1's tail: its pre-delay, then each frequency's fall round its tank, or the Chorus program's
/// last voice.
pub(super) fn tail_of(effect: &Reverb1Effect) -> Picture {
    let settings = Reverb1Values::of(effect);
    let bounds =
        TailBounds { begins: settings.pre_delay as f64 / INNER_RATE, top_hertz: TOP_HERTZ };
    match program_of(effect.get(&PROGRAM)) {
        Some(program) => {
            let tank = Reverb1Tank::new(program, &settings);
            tail_picture(bounds, |hertz| tank.tail_seconds(hertz))
        }
        None => {
            let ended = Reverb1Chorus::new(&settings).tail_seconds();
            tail_picture(bounds, |_| ended)
        }
    }
}

impl Reverb1 {
    /// Reverb 1 from its object, at a sample rate.
    pub(crate) fn compiled(effect: &Reverb1Effect, rate: f64) -> Reverb1 {
        let settings = Reverb1Values::of(effect);
        let program = program_of(effect.get(&PROGRAM));
        let heard = program.map_or(CHORUS_HEARD, |program| {
            DECIBEL_BASE.powf(program.heard_decibels / DECIBELS_A_DECADE)
        });
        let (machine, tail_seconds) = match program {
            Some(program) => (
                Reverb1Mode::Reverb(Box::new(Reverb1Tank::new(program, &settings))),
                settings.longest_seconds(),
            ),
            None => {
                (Reverb1Mode::Chorus(Box::new(Reverb1Chorus::new(&settings))), CHORUS_TAIL_SECONDS)
            }
        };
        Reverb1 {
            resampler: Resampler::new(INNER_RATE, rate),
            machine,
            input: std::array::from_fn(|_| SideFilters::new(EMPHASIS, rate)),
            output: std::array::from_fn(|_| SideFilters::new(EMPHASIS.turned_round(), rate)),
            tail_seconds,
            rate,
            heard,
        }
    }

    pub(crate) fn tail_samples(&self) -> usize {
        (self.tail_seconds * self.rate) as usize
    }

    /// Go on from the Reverb 1 an edit replaces: its converters and their filters, which no setting moves, taken over
    /// whole, and its machine's sound where it runs the same mode, so that the tail rings on.
    pub(crate) fn carry(&mut self, from: &mut Reverb1) {
        std::mem::swap(&mut self.resampler, &mut from.resampler);
        std::mem::swap(&mut self.input, &mut from.input);
        std::mem::swap(&mut self.output, &mut from.output);
        match (&mut self.machine, &mut from.machine) {
            (Reverb1Mode::Reverb(tank), Reverb1Mode::Reverb(old)) => tank.carry(old),
            (Reverb1Mode::Chorus(chorus), Reverb1Mode::Chorus(old)) => chorus.carry(old),
            _ => {}
        }
    }

    pub(crate) fn reset(&mut self) {
        self.resampler.reset();
        for filters in self.input.iter_mut().chain(self.output.iter_mut()) {
            filters.reset();
        }
        match &mut self.machine {
            Reverb1Mode::Reverb(tank) => tank.reset(),
            Reverb1Mode::Chorus(chorus) => chorus.reset(),
        }
    }

    #[inline]
    pub(crate) fn process(&mut self, input: StereoPair) -> StereoPair {
        let [left, right] = &mut self.input;
        let filtered =
            StereoPair { left: left.process(input.left), right: right.process(input.right) };
        let machine = &mut self.machine;
        let heard = self.resampler.process(filtered, |sides| machine.process(sides));
        let [left, right] = &mut self.output;
        StereoPair {
            left: left.process(heard.left) * self.heard,
            right: right.process(heard.right) * self.heard,
        }
    }
}

const CHORUS_TAIL_SECONDS: f64 = 0.2;

impl Reverb1Mode {
    #[inline]
    fn process(&mut self, sides: StereoPair) -> StereoPair {
        let words = [to_word(sides.left / FULL_SCALE), to_word(sides.right / FULL_SCALE)];
        let [left, right] = match self {
            Reverb1Mode::Reverb(tank) => tank.process(words),
            Reverb1Mode::Chorus(chorus) => chorus.process(words),
        };
        StereoPair { left: to_sample(left) * FULL_SCALE, right: to_sample(right) * FULL_SCALE }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::testing::{decibels, plucked_level, rms, sine, RATE, SECOND, TENTH_SECOND};
    use crate::effects::reverb1::constants;
    use crate::effects::{REVERB_NOTES_DECIBELS, REVERB_NOTES_NEAR};

    const TONE_HERTZ: f64 = 1_000.0;
    const TENTHS: f64 = 10.0;

    /// Reverb 1 as a set holds it, both decays the seconds given, no pre-delay and neither switch on.
    fn reverb(program: &str, seconds: f64) -> Reverb1 {
        let (crossover, treble, depth, diffusion) = (500, 8_000, 35, 40);
        let tenths = Data::whole((seconds * TENTHS).round() as i64);
        let spec = vec![
            (Data::from(constants::PROGRAM), Data::from(program)),
            (constants::BASS.into(), tenths.clone()),
            (constants::MID.into(), tenths),
            (constants::CROSSOVER.into(), Data::whole(crossover)),
            (constants::TREBLE_DECAY.into(), Data::whole(treble)),
            (constants::DEPTH.into(), Data::whole(depth)),
            (constants::PRE_DELAY.into(), Data::whole(0)),
            (constants::DIFFUSION.into(), Data::whole(diffusion)),
            (constants::MODE_ENHANCE.into(), Data::Bool(false)),
            (constants::DECAY_OPTIMUM.into(), Data::Bool(false)),
        ];
        Reverb1::compiled(&Reverb1Effect::from_data(&Data::Map(spec)), RATE)
    }

    /// What it plays of a short tone, on each side.
    fn struck(program: &str, decay: f64, seconds: usize) -> (Vec<f32>, Vec<f32>) {
        let mut reverb = reverb(program, decay);
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for place in 0..seconds * SECOND {
            let sample = if place < TENTH_SECOND { sine(TONE_HERTZ, 1.0, place) } else { 0.0 };
            let out = reverb.process(StereoPair { left: sample, right: sample });
            left.push(out.left as f32);
            right.push(out.right as f32);
        }
        (left, right)
    }

    #[test]
    fn every_program_falls_by_its_decay() {
        let (decay, seconds) = (2.0, 3);
        for program in &PROGRAMS {
            let (left, _) = struck(program.name, decay, seconds);
            let level = |from: usize| decibels(rms(&left[from..from + TENTH_SECOND]));
            let fallen = level(SECOND / HALVES) - level(SECOND + SECOND / HALVES);
            // 30 dB a second, and a little more for the treble's loss.
            let (least, most) = (18.0, 45.0);
            let name = program.name;
            assert!((least..most).contains(&fallen), "{name}: {fallen:.1} dB");
        }
    }

    #[test]
    fn every_program_is_stereo_and_falls_silent() {
        let (decay, seconds) = (0.5, 4);
        for program in &PROGRAMS {
            let (left, right) = struck(program.name, decay, seconds);
            let apart: Vec<f32> = left.iter().zip(&right).map(|(a, b)| a - b).collect();
            let share = 0.3;
            assert!(rms(&apart) > rms(&left) * share, "{}", program.name);
            let last = &left[left.len() - TENTH_SECOND..];
            let silent = 0.000_1;
            assert!(rms(last) < silent, "{}: {}", program.name, rms(last));
        }
    }

    /// Every program, as a new Reverb 1 stands with it chosen, plays short plucked notes at the reverbs' one level, so
    /// that a Mix means the same amount of reverb whichever program is chosen.
    #[test]
    fn every_program_plays_plucked_notes_at_the_reverbs_one_level() {
        for program in &PROGRAMS {
            let spec = Data::map_of(vec![(constants::PROGRAM, Data::text(program.name))]);
            let mut reverb = Reverb1::compiled(&Reverb1Effect::from_data(&spec), RATE);
            let level = plucked_level(|sides| reverb.process(sides));
            let name = program.name;
            assert!(
                (level - REVERB_NOTES_DECIBELS).abs() < REVERB_NOTES_NEAR,
                "{name}: {level:.1} dB"
            );
        }
    }

    #[test]
    fn the_chorus_program_dies_at_once() {
        let (left, _) = struck(constants::CHORUS, 1.0, 1);
        let silent = 0.000_1;
        assert!(rms(&left[..TENTH_SECOND]) > silent);
        assert!(rms(&left[SECOND / HALVES..]) < silent);
    }
}
