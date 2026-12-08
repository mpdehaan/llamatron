// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use crate::schema::tables::names::genre_names;

pub const MASHUP: &str = "Mashup";
pub const MASHUP_SUFFIX: &str = " Mashup";
pub static GENRES: &[&str] = &[genre_names::BLUES, "Children's", "Classical", "Country", "Electronic", "Exercise", "Experimental", "Folk", genre_names::FUNK_GENRE, "Gospel", "Mashup", "Metal", genre_names::POP, "Ragtime", genre_names::ROCK, "Soundtrack", "TV Theme", "Video Game", "World"];
pub static SUBGENRES: &[(&str, &[&str])] = &[(genre_names::BLUES, &[genre_names::DRIVING_SHUFFLE, genre_names::JUMP_BLUES, genre_names::MINOR_BLUES, genre_names::SHUFFLE, genre_names::SLOW_BLUES, genre_names::TEXAS_SHUFFLE]), ("Electronic", &[genre_names::AMBIENT, "big beat", genre_names::CHIPTUNE, genre_names::DOWNTEMPO, "drum and bass", genre_names::DUBSTEP, genre_names::ELECTRO, "hi-nrg", genre_names::HOUSE, genre_names::ITALO, "minimal techno", "synth-pop", genre_names::TECHNO, genre_names::TRANCE]), ("Experimental", &["serial chords", "serial synths", "serial trio", "serial winds"]), (genre_names::FUNK_GENRE, &[genre_names::DISCO, genre_names::FUNK, genre_names::NEW_ORLEANS, genre_names::SIXTIES_SOUL, genre_names::SOUL_BALLAD, genre_names::SOUTHERN_SOUL]), ("Mashup", &["Blues", "Electronic", "Funk", "Jazz", "Metal", "Rock", "World"]), (genre_names::POP, &[genre_names::BAROQUE, genre_names::BIG_STUDIO, genre_names::BUBBLEGUM, genre_names::FOLK_POP, genre_names::SOUL_POP, genre_names::SUNSHINE, "waltz ballad"]), (genre_names::ROCK, &[genre_names::ARENA_ROCK, genre_names::BRITISH_INVASION, genre_names::FOLK_ROCK, genre_names::HARD_ROCK, genre_names::NEW_WAVE, genre_names::PUNK, genre_names::ROCK_AND_ROLL, genre_names::ROCK_BALLAD, "six-eight ballad"])];
