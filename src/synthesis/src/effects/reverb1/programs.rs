// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Reverb 1's programs are made of: the lengths of their delays, in samples at its own rate, and their coefficients.

use super::constants;

pub(super) const HALVES: usize = 2;
pub(super) const DIFFUSERS: usize = 3;
/// How many places of the tank each side hears, near and far.
pub(super) const TAPS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Input {
    Averaged,
    Stereo,
}

/// One half of the tank.
pub(super) struct HalfLengths {
    pub(super) first_all_pass: usize,
    pub(super) first_delay: usize,
    pub(super) second_all_pass: usize,
    pub(super) second_delay: usize,
}

pub(super) struct Reverb1Structure {
    pub(super) name: &'static str,
    pub(super) input: Input,
    pub(super) diffusers: [[usize; DIFFUSERS]; HALVES],
    pub(super) halves: [HalfLengths; HALVES],
    /// The tank's own diffusion, in thirty-seconds.
    pub(super) first_diffusion: i32,
    pub(super) second_diffusion: i32,
    /// Where each side hears the first delays from, near, and the second delays, far, as shares of their lengths.
    pub(super) near: [f64; TAPS],
    pub(super) far: [f64; TAPS],
    /// What the program's wet sound is turned by, in decibels, so that every program of both reverbs, at its
    /// defaults, plays short plucked notes 8 dB under the notes themselves; measured, not worked out.
    pub(super) heard_decibels: f64,
}

const fn half(
    first_all_pass: usize,
    first_delay: usize,
    second_all_pass: usize,
    second_delay: usize,
) -> HalfLengths {
    HalfLengths { first_all_pass, first_delay, second_all_pass, second_delay }
}

pub(super) static PROGRAMS: [Reverb1Structure; 8] = [
    Reverb1Structure {
        name: constants::SMALL_HALL,
        heard_decibels: -13.2,
        input: Input::Stereo,
        diffusers: [[97, 173, 251], [103, 163, 269]],
        halves: [half(457, 1709, 811, 1493), half(491, 1777, 769, 1427)],
        first_diffusion: 18,
        second_diffusion: 16,
        near: [0.11, 0.37, 0.71],
        far: [0.23, 0.58, 0.93],
    },
    Reverb1Structure {
        name: constants::VOCAL_PLATE,
        heard_decibels: -11.1,
        input: Input::Averaged,
        diffusers: [[67, 109, 181], [71, 127, 167]],
        halves: [half(389, 967, 683, 1291), half(421, 1031, 641, 1229)],
        first_diffusion: 21,
        second_diffusion: 19,
        near: [0.03, 0.21, 0.47],
        far: [0.09, 0.39, 0.82],
    },
    Reverb1Structure {
        name: constants::LARGE_HALL,
        heard_decibels: -8.4,
        input: Input::Stereo,
        diffusers: [[127, 211, 313], [139, 199, 331]],
        halves: [half(557, 2203, 953, 1759), half(601, 2111, 907, 1811)],
        first_diffusion: 16,
        second_diffusion: 16,
        near: [0.19, 0.46, 0.83],
        far: [0.31, 0.64, 0.97],
    },
    Reverb1Structure {
        name: constants::CHAMBER,
        heard_decibels: -9.3,
        input: Input::Averaged,
        diffusers: [[83, 149, 227], [89, 137, 239]],
        halves: [half(433, 1301, 719, 1153), half(409, 1259, 743, 1213)],
        first_diffusion: 19,
        second_diffusion: 18,
        near: [0.06, 0.27, 0.55],
        far: [0.17, 0.49, 0.88],
    },
    Reverb1Structure {
        name: constants::PERCUSSION_PLATE,
        heard_decibels: -12.1,
        input: Input::Averaged,
        diffusers: [[41, 79, 113], [43, 73, 131]],
        halves: [half(311, 1087, 547, 1373), half(337, 1063, 569, 1409)],
        first_diffusion: 23,
        second_diffusion: 22,
        near: [0.01, 0.07, 0.19],
        far: [0.05, 0.29, 0.61],
    },
    Reverb1Structure {
        name: constants::SMALL_HALL_2,
        heard_decibels: -11.0,
        input: Input::Stereo,
        diffusers: [[113, 157, 283], [107, 179, 263]],
        halves: [half(523, 1607, 673, 1663), half(499, 1559, 701, 1733)],
        first_diffusion: 15,
        second_diffusion: 19,
        near: [0.08, 0.31, 0.59],
        far: [0.15, 0.44, 0.79],
    },
    Reverb1Structure {
        name: constants::ROOM,
        heard_decibels: -18.4,
        input: Input::Stereo,
        diffusers: [[53, 101, 151], [59, 97, 157]],
        halves: [half(293, 1117, 487, 1409), half(307, 1151, 467, 1361)],
        first_diffusion: 17,
        second_diffusion: 15,
        near: [0.02, 0.13, 0.28],
        far: [0.07, 0.22, 0.53],
    },
    Reverb1Structure {
        name: constants::CONSTANT_PLATE,
        heard_decibels: -12.9,
        input: Input::Averaged,
        diffusers: [[61, 131, 193], [73, 137, 179]],
        halves: [half(613, 1013, 1009, 1087), half(587, 977, 1051, 1123)],
        first_diffusion: 23,
        second_diffusion: 23,
        near: [0.04, 0.17, 0.33],
        far: [0.11, 0.36, 0.69],
    },
];
