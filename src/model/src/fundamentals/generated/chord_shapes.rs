// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const ROOT: &str = "root";
pub const THIRD: &str = "third";
pub const FIFTH: &str = "fifth";
pub static ROLES_BY_HALF_STEPS: &[(i64, &str)] = &[(0, "root"), (3, "third"), (4, "third"), (6, "fifth"), (7, "fifth"), (8, "fifth")];
pub const HALF_STEPS_PER_OCTAVE: i64 = 12;
pub static POWER: &[i64] = &[7];
pub static OCTAVE: &[i64] = &[12];
pub static MINOR_THIRD: &[i64] = &[3];
pub static MAJOR_THIRD: &[i64] = &[4];
pub static FOURTH: &[i64] = &[5];
pub static MINOR_SIXTH: &[i64] = &[8];
pub static MAJOR_SIXTH: &[i64] = &[9];
pub static MAJOR: &[i64] = &[4, 7];
pub static MINOR: &[i64] = &[3, 7];
pub static DIMINISHED: &[i64] = &[3, 6];
pub static AUGMENTED: &[i64] = &[4, 8];
pub static SUS2: &[i64] = &[2, 7];
pub static SUS4: &[i64] = &[5, 7];
pub static MAJOR6: &[i64] = &[4, 7, 9];
pub static MINOR6: &[i64] = &[3, 7, 9];
pub static DOMINANT7: &[i64] = &[4, 7, 10];
pub static MAJOR7: &[i64] = &[4, 7, 11];
pub static MINOR7: &[i64] = &[3, 7, 10];
pub static MINOR_MAJOR7: &[i64] = &[3, 7, 11];
pub static DIMINISHED7: &[i64] = &[3, 6, 9];
pub static HALF_DIMINISHED7: &[i64] = &[3, 6, 10];
pub static AUGMENTED7: &[i64] = &[4, 8, 10];
pub static AUGMENTED_MAJOR7: &[i64] = &[4, 8, 11];
pub static DOMINANT7_SUS4: &[i64] = &[5, 7, 10];
pub static ADD9: &[i64] = &[4, 7, 14];
pub static MINOR_ADD9: &[i64] = &[3, 7, 14];
pub static DOMINANT9: &[i64] = &[4, 7, 10, 14];
pub static MAJOR9: &[i64] = &[4, 7, 11, 14];
pub static MINOR9: &[i64] = &[3, 7, 10, 14];
pub static DOMINANT11: &[i64] = &[4, 7, 10, 14, 17];
pub static MAJOR11: &[i64] = &[4, 7, 11, 14, 17];
pub static MINOR11: &[i64] = &[3, 7, 10, 14, 17];
pub static DOMINANT13: &[i64] = &[4, 7, 10, 14, 17, 21];
pub static MAJOR13: &[i64] = &[4, 7, 11, 14, 17, 21];
pub static MINOR13: &[i64] = &[3, 7, 10, 14, 17, 21];
