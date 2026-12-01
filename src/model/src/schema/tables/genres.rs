// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::{file_format, genre_names};

pub const MASHUP: &str = "Mashup";
pub const MASHUP_NAMED: &str = "{subgenre} Mashup";
pub const MASHUP_SUFFIX: &str = " Mashup";
pub static GENRES: &[&str] = &["Blues", "Children's", "Classical", "Country", "Electronic", "Exercise", "Experimental", "Folk", "Funk", "Gospel", "Mashup", "Metal", "Pop", "Ragtime", "Rock", "Soundtrack", "TV Theme", "Video Game", "World"];
pub static SUBGENRES: &[(&str, &[&str])] = &[("Blues", &["driving shuffle", "jump blues", "minor blues", file_format::ReadyBar::SHUFFLE, "slow blues", "texas shuffle"]), ("Electronic", &[genre_names::AMBIENT, "big beat", genre_names::CHIPTUNE, genre_names::DOWNTEMPO, "drum and bass", genre_names::DUBSTEP, genre_names::ELECTRO, "hi-nrg", genre_names::HOUSE, genre_names::ITALO, "minimal techno", "synth-pop", genre_names::TECHNO, genre_names::TRANCE]), ("Experimental", &["serial chords", "serial synths", "serial trio", "serial winds"]), ("Funk", &[file_format::ReadyBar::DISCO, genre_names::FUNK, "new orleans", "sixties soul", "soul ballad", "southern soul"]), ("Mashup", &["Blues", "Electronic", "Funk", "Jazz", "Metal", "Rock", "World"]), ("Pop", &[genre_names::BAROQUE, "big studio", genre_names::BUBBLEGUM, "folk pop", "soul pop", genre_names::SUNSHINE, "waltz ballad"]), ("Rock", &["arena rock", "british invasion", "folk rock", "hard rock", "new wave", file_format::NamedProgression::PUNK, "rock and roll", "rock ballad", "six-eight ballad"])];
/// A subgenre with the names of its variants.
pub type SubgenreVariants = (&'static str, &'static [&'static str]);
/// Each genre with its subgenres that have variants.
pub static VARIANTS: &[(&str, &[SubgenreVariants])] = &[("Rock", &[("hard rock", &["blues-based", genre_names::HEAVY, file_format::ReadyBar::BOOGIE, genre_names::STOMP])])];
