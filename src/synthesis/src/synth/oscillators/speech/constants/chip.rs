// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The talking toys' chip's number tables, which Toy's 4-bit Grain rounds every frame to and reads its voice from.
//!
//! From MAME's sound devices, `src/devices/sound/` (BSD-3-Clause; Frank Palazzolo, Couriersud, Jonathan Gevaryahu): the
//! later chips' energy table, the coefficient tables K1 to K10 shared by the two chips, the later chirp and the
//! interpolation shifts (`../llamatron_designs/notes/synthesis/SPEECH.md` 7.1). Every value is in units of 1/512 but the chirp's,
//! which are signed bytes.

/// A frame's loudness, by its 4-bit index; the last entry, which ends speech on the chip, is never chosen here.
pub(in super::super) const ENERGIES: [i32; 15] =
    [0, 1, 2, 3, 4, 6, 8, 11, 16, 23, 33, 47, 63, 85, 114];

const K1: [i32; 32] = [
    -501, -498, -497, -495, -493, -491, -488, -482, -478, -474, -469, -464, -459, -452, -445, -437,
    -412, -380, -339, -288, -227, -158, -81, -1, 80, 157, 226, 287, 337, 379, 411, 436,
];
const K2: [i32; 32] = [
    -328, -303, -274, -244, -211, -175, -138, -99, -59, -18, 24, 64, 105, 143, 180, 215, 248, 278,
    306, 331, 354, 374, 392, 408, 422, 435, 445, 455, 463, 470, 476, 506,
];
const K3: [i32; 16] =
    [-441, -387, -333, -279, -225, -171, -117, -63, -9, 45, 98, 152, 206, 260, 314, 368];
const K4: [i32; 16] =
    [-328, -273, -217, -161, -106, -50, 5, 61, 116, 172, 228, 283, 339, 394, 450, 506];
const K5: [i32; 16] =
    [-328, -282, -235, -189, -142, -96, -50, -3, 43, 90, 136, 182, 229, 275, 322, 368];
const K6: [i32; 16] =
    [-256, -212, -168, -123, -79, -35, 10, 54, 98, 143, 187, 232, 276, 320, 365, 409];
const K7: [i32; 16] =
    [-308, -260, -212, -164, -117, -69, -21, 27, 75, 122, 170, 218, 266, 314, 361, 409];
const K8: [i32; 8] = [-256, -161, -66, 29, 124, 219, 314, 409];
const K9: [i32; 8] = [-256, -176, -96, -15, 65, 146, 226, 307];
const K10: [i32; 8] = [-205, -132, -59, 14, 87, 160, 234, 307];

/// The reflection coefficients' tables, K1 first.
pub(in super::super) const COEFFICIENTS: [&[i32]; 10] =
    [&K1, &K2, &K3, &K4, &K5, &K6, &K7, &K8, &K9, &K10];

/// The voiced excitation, restarted at each pitch period: a short chirp, zero after its 21st entry.
pub(in super::super) const CHIRP: [i32; 52] = [
    0x00, 0x03, 0x0f, 0x28, 0x4c, 0x6c, 0x71, 0x50, 0x25, 0x26, 0x4c, 0x44, 0x1a, 0x32, 0x3b, 0x13,
    0x37, 0x1a, 0x25, 0x1f, 0x1d, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// How far each of a frame's eight interpolation steps moves the values toward the new frame's, as a right shift; step
/// 0 lands on them.
pub(in super::super) const INTERPOLATION_SHIFTS: [u32; 8] = [0, 3, 3, 3, 2, 2, 1, 1];
