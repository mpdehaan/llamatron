// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scale an instrument's clip plays in, as the tracker sends it to the effects that follow it: its root and which
//! pitch classes above the root it holds.

use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

/// How many MIDI values carry a scale, the root and two of pitch classes; the last sets it, the others wait for it.
pub const SCALE_PARTS: usize = 3;
pub const WAITING_PARTS: usize = SCALE_PARTS - 1;
/// How many pitch classes one MIDI value carries, as bits, and those bits.
const BITS_A_PART: u32 = 7;
const PART_BITS: u16 = 0x7F;

/// A scale by its root's pitch class, counted in half steps above C, and the half steps above the root it holds, a bit
/// each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipScale {
    root: i64,
    members: u16,
}

impl ClipScale {
    /// A scale from its root's pitch class and the half steps above the root it holds, such as a major scale's 0, 2, 4,
    /// 5, 7, 9 and 11.
    pub fn new(root: i64, shape: &[i64]) -> ClipScale {
        let mut members = 0;
        for half_steps in shape {
            members |= 1 << half_steps.rem_euclid(HALF_STEPS_PER_OCTAVE);
        }
        ClipScale {
            root: root.rem_euclid(HALF_STEPS_PER_OCTAVE),
            members,
        }
    }

    /// The scale from the three MIDI values that carry it: its root, then its lower seven pitch classes, then its upper
    /// five.
    pub fn from_parts(root: u8, lower: u8, upper: u8) -> ClipScale {
        let members = u16::from(lower) & PART_BITS | (u16::from(upper) & PART_BITS) << BITS_A_PART;
        ClipScale {
            root: i64::from(root).rem_euclid(HALF_STEPS_PER_OCTAVE),
            members: members | 1,
        }
    }

    /// The three MIDI values that carry it.
    pub fn parts(self) -> [u8; SCALE_PARTS] {
        let lower = (self.members & PART_BITS) as u8;
        let upper = (self.members >> BITS_A_PART & PART_BITS) as u8;
        [self.root as u8, lower, upper]
    }

    /// How many notes an octave of it holds.
    pub fn note_count(self) -> u32 {
        self.members.count_ones()
    }

    /// Whether it holds a note's pitch class.
    pub fn holds(self, pitch: i64) -> bool {
        let above_root = (pitch - self.root).rem_euclid(HALF_STEPS_PER_OCTAVE);
        self.members >> above_root & 1 == 1
    }

    /// The note some of its steps from a note, up or down: counted from the nearest note of the scale at or below it,
    /// keeping the note's half steps above that one, so that a note outside the scale moves with its neighbor.
    pub fn stepped(self, pitch: i64, steps: i64) -> i64 {
        let mut base = pitch;
        while !self.holds(base) {
            base -= 1;
        }
        let outside = pitch - base;
        let direction = steps.signum();
        for _ in 0..steps.abs() {
            base += direction;
            while !self.holds(base) {
                base += direction;
            }
        }
        base + outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAJOR: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
    const PENTATONIC: [i64; 5] = [0, 2, 4, 7, 9];
    const C: i64 = 0;
    const A: i64 = 9;
    const MIDDLE_C: i64 = 60;

    #[test]
    fn a_scale_reaches_its_instrument_whole_through_its_three_parts() {
        for scale in [ClipScale::new(A, &MAJOR), ClipScale::new(C, &PENTATONIC)] {
            let [root, lower, upper] = scale.parts();
            assert_eq!(ClipScale::from_parts(root, lower, upper), scale);
        }
    }

    #[test]
    fn steps_move_along_the_scale_and_a_note_outside_it_moves_with_its_neighbor() {
        let c_major = ClipScale::new(C, &MAJOR);
        let (e, g, f_sharp, a_sharp, b_below) = (64, 67, 66, 70, 59);
        let third_up = 2;
        let fifth_up = 4;
        let second_down = -1;
        assert_eq!(c_major.stepped(MIDDLE_C, third_up), e);
        assert_eq!(c_major.stepped(e, third_up), g);
        assert_eq!(c_major.stepped(MIDDLE_C, second_down), b_below);
        assert_eq!(c_major.stepped(MIDDLE_C + 1, fifth_up), g + 1);
        assert_eq!(c_major.stepped(f_sharp, third_up), a_sharp);
        assert_eq!(c_major.note_count(), MAJOR.len() as u32);
    }
}
