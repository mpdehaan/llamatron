// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arena rock: a sung chorus built to be sung back, in major keys a guitar plays in, at 110 to 145 beats a minute.
//! Every list here is a recipe from the subgenre research note (genres/ROCK.md, "Arena Rock"), its shares judgment
//! until the chord dataset is measured for the tag.

use llamatron_model::values::tables::note::NoteName;
use llamatron_music_theory::numeral::{FLAT_VII, I, IV, V, VI};
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};

use crate::shares::{Share, Shares};
use crate::subgenre::{Band, ChordLoop, KickBar, Subgenre, TempoBand};

static KEYS: [Share<&str>; 5] = [
    Share {
        value: NoteName::E,
        weight: 30.0,
    },
    Share {
        value: NoteName::A,
        weight: 25.0,
    },
    Share {
        value: NoteName::D,
        weight: 20.0,
    },
    Share {
        value: NoteName::G,
        weight: 15.0,
    },
    Share {
        value: NoteName::C,
        weight: 10.0,
    },
];

static VERSE_LOOPS: [Share<ChordLoop>; 4] = [
    Share {
        value: [I, V, VI, IV],
        weight: 30.0,
    },
    Share {
        value: [VI, IV, I, V],
        weight: 25.0,
    },
    Share {
        value: [I, FLAT_VII, IV, I],
        weight: 25.0,
    },
    Share {
        value: [I, IV, VI, V],
        weight: 20.0,
    },
];

static CHORUS_LOOPS: [Share<ChordLoop>; 4] = [
    Share {
        value: [I, V, VI, IV],
        weight: 35.0,
    },
    Share {
        value: [I, IV, VI, V],
        weight: 25.0,
    },
    Share {
        value: [IV, I, V, VI],
        weight: 20.0,
    },
    Share {
        value: [I, FLAT_VII, IV, I],
        weight: 20.0,
    },
];

static KICK_BARS: [Share<KickBar>; 3] = [
    Share {
        value: KickBar {
            verse: [true, false, false, false, true, false, false, false],
            chorus: [true, false, false, true, true, false, false, false],
        },
        weight: 40.0,
    },
    Share {
        value: KickBar {
            verse: [true, false, false, true, true, false, false, false],
            chorus: [true, false, false, true, true, false, true, false],
        },
        weight: 35.0,
    },
    Share {
        value: KickBar {
            verse: [true, false, false, false, true, false, false, true],
            chorus: [true, false, true, false, true, false, true, false],
        },
        weight: 25.0,
    },
];

pub static ARENA_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ARENA_ROCK,
    tempo: TempoBand {
        slowest: 110,
        fastest: 145,
    },
    keys: Shares::new(&KEYS),
    verse_loops: Shares::new(&VERSE_LOOPS),
    chorus_loops: Shares::new(&CHORUS_LOOPS),
    approach_into_chorus: V,
    kick_bars: Shares::new(&KICK_BARS),
    band: Band {
        tune: 55,
        chord_player: 31,
        keys: 90,
        bass: 34,
    },
};
