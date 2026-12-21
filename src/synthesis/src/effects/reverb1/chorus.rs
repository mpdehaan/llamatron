// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chorus program: moving taps of the sound, with nothing fed back.

use super::arithmetic::{word_of, Allotment, LowPass, Memory, Region, Triangle, ONE};
use super::machine_settings::Reverb1Values;
use super::programs::HALVES;
use crate::dsp::smoother::{EditShare, GlidingValue};

const VOICES: usize = 4;
/// Where each voice stands, in samples after the pre-delay, and how long its swing takes.
const PLACES: [[usize; VOICES]; HALVES] = [[211, 337, 463, 619], [241, 307, 499, 571]];
const PERIODS: [[i32; VOICES]; HALVES] =
    [[31_013, 41_017, 53_003, 67_003], [33_013, 43_013, 49_003, 71_011]];
/// How far a voice swings at the most depth, in thirty-seconds of a sample.
const MOST_SWING: f64 = 5_120.0;
const SWING_SAMPLES: usize = 162;
const FARTHEST: usize = 619;
/// Each voice's level, in thirty-seconds.
const VOICE_LEVEL: i32 = 12;

struct ChorusSide {
    region: Region,
    voices: [Triangle; VOICES],
    treble: LowPass,
}

pub(super) struct Reverb1Chorus {
    memory: Memory,
    sides: [ChorusSide; HALVES],
    pre_delay: usize,
    swing: i32,
    /// The swing as set, gliding from where an edit found it, which the word above follows, rounded, a sample at a
    /// time while the edit's move runs out.
    swing_set: GlidingValue,
    edit: EditShare,
}

impl Reverb1Chorus {
    pub(super) fn new(settings: &Reverb1Values) -> Reverb1Chorus {
        let mut allotment = Allotment::default();
        let reach = FARTHEST + SWING_SAMPLES;
        let swing = (settings.depth * MOST_SWING) as i32;
        Reverb1Chorus {
            swing_set: GlidingValue::new(swing as f64),
            edit: EditShare::settled(super::INNER_RATE),
            memory: Memory::new(),
            sides: std::array::from_fn(|index| ChorusSide {
                region: allotment.region(super::LONGEST_PRE_DELAY, reach),
                voices: PERIODS[index].map(Triangle::new),
                treble: LowPass::new(settings.treble),
            }),
            pre_delay: settings.pre_delay,
            swing,
        }
    }

    /// Go on from the chorus an edit replaces: its memory's words taken over, the other taking this one's, each
    /// side's voices and treble where they stood, and its swing gliding from the other's.
    pub(super) fn carry(&mut self, from: &mut Reverb1Chorus) {
        self.swing_set.glide_from(from.swing_set, from.edit.left());
        self.edit.start();
        std::mem::swap(&mut self.memory, &mut from.memory);
        for (side, old) in self.sides.iter_mut().zip(&from.sides) {
            side.treble.carry(&old.treble);
            for (voice, was) in side.voices.iter_mut().zip(&old.voices) {
                voice.carry(was);
            }
        }
    }

    pub(super) fn reset(&mut self) {
        self.memory.reset();
        for side in self.sides.iter_mut() {
            side.treble.reset();
        }
    }

    #[inline]
    pub(super) fn process(&mut self, input: [i32; HALVES]) -> [i32; HALVES] {
        if self.edit.is_moving() {
            self.swing = self.swing_set.value(self.edit.next_left()).round() as i32;
        }
        self.memory.advance();
        let mut heard = [0; HALVES];
        for (index, side) in self.sides.iter_mut().enumerate() {
            self.memory.write(side.region, input[index]);
            let mut sum = 0;
            for (voice, triangle) in side.voices.iter_mut().enumerate() {
                let ago = self.pre_delay + PLACES[index][voice];
                let moved = triangle.next(self.swing);
                sum += self.memory.read_between(side.region, ago, moved) * VOICE_LEVEL;
            }
            heard[index] = side.treble.process(word_of(sum.clamp(-FULL, FULL)));
        }
        heard
    }
}

/// The largest sum of products a word holds.
const FULL: i32 = 32_767 * ONE;
