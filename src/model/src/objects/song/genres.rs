// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The genres a song may name and the subgenres of each, kept by hand in the layout a generator first wrote them in.


use crate::objects::song::constants::genres;

pub(crate) const MASHUP: &str = "Mashup";
pub(crate) const MASHUP_SUFFIX: &str = " Mashup";
pub(crate) static GENRES: &[&str] = &[genres::BLUES, "Children's", "Classical", "Country", "Electronic", "Exercise", "Experimental", "Folk", genres::FUNK_GENRE, "Gospel", "Mashup", "Metal", genres::POP, "Ragtime", genres::ROCK, "Soundtrack", "TV Theme", "Video Game", "World"];
pub(crate) static SUBGENRES: &[(&str, &[&str])] = &[(genres::BLUES, &[genres::DRIVING_SHUFFLE, genres::JUMP_BLUES, genres::MINOR_BLUES, genres::SHUFFLE, genres::SLOW_BLUES, genres::TEXAS_SHUFFLE]), ("Electronic", &[genres::AMBIENT, "big beat", genres::CHIPTUNE, genres::DOWNTEMPO, "drum and bass", genres::DUBSTEP, genres::ELECTRO, "hi-nrg", genres::HOUSE, genres::ITALO, "minimal techno", "synth-pop", genres::TECHNO, genres::TRANCE]), ("Experimental", &["serial chords", "serial synths", "serial trio", "serial winds"]), (genres::FUNK_GENRE, &[genres::DISCO, genres::FUNK, genres::NEW_ORLEANS, genres::SIXTIES_SOUL, genres::SOUL_BALLAD, genres::SOUTHERN_SOUL]), ("Mashup", &["Blues", "Electronic", "Funk", "Jazz", "Metal", "Rock", "World"]), (genres::POP, &[genres::BAROQUE, genres::BUBBLEGUM, genres::FOLK_POP, genres::ORCHESTRAL_POP, genres::SIXTIES_POP, genres::SOUL_POP, "waltz ballad"]), (genres::ROCK, &[genres::ARENA_ROCK, genres::BRITISH_INVASION, genres::FOLK_ROCK, genres::HARD_ROCK, genres::NEW_WAVE, genres::PUNK, genres::ROCK_AND_ROLL, genres::ROCK_BALLAD, "six-eight ballad"])];
