// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Reverb 2's programs are made of: the lengths of their delays, in samples at its own rate, and their levels.

pub(super) const LINES: usize = 8;
pub(super) const DIFFUSERS: usize = 4;
pub(super) const EARLY_TAPS: usize = 8;

pub(super) struct EarlyTap {
    pub(super) delay: usize,
    pub(super) level: f64,
}

const fn tap(delay: usize, level: f64) -> EarlyTap {
    EarlyTap { delay, level }
}

/// One program's structure.
pub(super) struct Reverb2Structure {
    /// The network's delays, all primes.
    pub(super) lines: [usize; LINES],
    /// An all-pass in each delay, for density, or none at zero.
    pub(super) line_diffusers: [usize; LINES],
    pub(super) line_diffusion: f64,
    pub(super) diffusers_left: [usize; DIFFUSERS],
    pub(super) diffusers_right: [usize; DIFFUSERS],
    pub(super) early_left: [EarlyTap; EARLY_TAPS],
    pub(super) early_right: [EarlyTap; EARLY_TAPS],
    /// How much of each side's early reflections the other hears.
    pub(super) early_crossing: f64,
    pub(super) early_level: f64,
    pub(super) late_level: f64,
    /// What the program's wet sound is turned by, in decibels, so that every program of both reverbs, at its
    /// defaults, plays short plucked notes 8 dB under the notes themselves; measured, not worked out.
    pub(super) heard_decibels: f64,
}

pub(super) static STEREO_ROOM: Reverb2Structure = Reverb2Structure {
    lines: [1499, 1753, 2011, 2311, 2591, 2903, 3229, 3571],
    line_diffusers: [0; LINES],
    line_diffusion: 0.0,
    diffusers_left: [191, 283, 419, 617],
    diffusers_right: [211, 307, 389, 647],
    early_left: [
        tap(331, 0.84),
        tap(577, -0.62),
        tap(821, 0.71),
        tap(1087, 0.48),
        tap(1453, -0.53),
        tap(1867, 0.41),
        tap(2281, 0.33),
        tap(2789, -0.27),
    ],
    early_right: [
        tap(379, 0.82),
        tap(541, 0.65),
        tap(877, -0.69),
        tap(1151, 0.5),
        tap(1399, 0.51),
        tap(1931, -0.43),
        tap(2203, 0.35),
        tap(2861, 0.26),
    ],
    early_crossing: 0.35,
    early_level: 0.34,
    late_level: 0.37,
    heard_decibels: -5.4,
};

pub(super) static ROOM: Reverb2Structure = Reverb2Structure {
    lines: [887, 1063, 1237, 1409, 1597, 1789, 1993, 2207],
    line_diffusers: [0; LINES],
    line_diffusion: 0.0,
    diffusers_left: [113, 173, 251, 367],
    diffusers_right: [127, 167, 271, 353],
    early_left: [
        tap(149, 0.86),
        tap(271, 0.64),
        tap(443, -0.66),
        tap(619, 0.52),
        tap(829, 0.47),
        tap(1021, -0.39),
        tap(1291, 0.31),
        tap(1567, 0.25),
    ],
    early_right: [
        tap(179, 0.84),
        tap(293, -0.63),
        tap(409, 0.68),
        tap(653, 0.49),
        tap(797, -0.48),
        tap(1069, 0.37),
        tap(1249, 0.32),
        tap(1609, -0.24),
    ],
    early_crossing: 0.0,
    early_level: 0.25,
    late_level: 0.28,
    heard_decibels: -6.7,
};

const NO_EARLY: [EarlyTap; EARLY_TAPS] = [
    tap(0, 0.0),
    tap(0, 0.0),
    tap(0, 0.0),
    tap(0, 0.0),
    tap(0, 0.0),
    tap(0, 0.0),
    tap(0, 0.0),
    tap(0, 0.0),
];

pub(super) static PLATE: Reverb2Structure = Reverb2Structure {
    lines: [613, 733, 859, 967, 1091, 1217, 1361, 1511],
    line_diffusers: [149, 173, 199, 223, 251, 281, 307, 337],
    line_diffusion: 0.55,
    diffusers_left: [37, 59, 89, 131],
    diffusers_right: [41, 61, 83, 137],
    early_left: NO_EARLY,
    early_right: NO_EARLY,
    early_crossing: 0.0,
    early_level: 0.0,
    late_level: 0.17,
    heard_decibels: -1.2,
};

pub(super) static DENSE_PLATE: Reverb2Structure = Reverb2Structure {
    lines: [1201, 1423, 1657, 1879, 2129, 2381, 2657, 2939],
    line_diffusers: [307, 353, 397, 443, 499, 557, 613, 673],
    line_diffusion: 0.62,
    diffusers_left: [53, 83, 127, 193],
    diffusers_right: [59, 79, 139, 181],
    early_left: NO_EARLY,
    early_right: NO_EARLY,
    early_crossing: 0.0,
    early_level: 0.0,
    late_level: 0.27,
    heard_decibels: -7.4,
};
