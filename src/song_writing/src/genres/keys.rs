// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys that several subgenres share, each with its share: a band led by guitars sits in the keys of their open
//! strings, one led by a piano in the keys near C, one led by horns in the keys near F. Every list is judgment until
//! it is measured; the flat keys horns favor are left out, since the wizard names only the natural keys.

use llamatron_model::values::tables::note::NoteName;

use crate::shares::{share, Weighted};

pub(crate) static GUITAR_KEYS: [Weighted<&str>; 5] = [
    share(NoteName::E, 30.0),
    share(NoteName::A, 25.0),
    share(NoteName::D, 20.0),
    share(NoteName::G, 15.0),
    share(NoteName::C, 10.0),
];

pub(crate) static PIANO_KEYS: [Weighted<&str>; 5] = [
    share(NoteName::C, 30.0),
    share(NoteName::G, 25.0),
    share(NoteName::F, 20.0),
    share(NoteName::D, 15.0),
    share(NoteName::A, 10.0),
];

pub(crate) static HORN_KEYS: [Weighted<&str>; 4] = [
    share(NoteName::F, 35.0),
    share(NoteName::C, 30.0),
    share(NoteName::G, 20.0),
    share(NoteName::D, 15.0),
];
