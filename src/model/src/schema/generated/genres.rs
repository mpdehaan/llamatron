// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::words;
use llamatron_names::file_format;

pub const MASHUP: &str = "Mashup";
pub const MASHUP_NAMED: &str = "{subgenre} Mashup";
pub const MASHUP_SUFFIX: &str = " Mashup";
pub static GENRES: &[&str] = &["Blues", "Children's", "Classical", "Country", "Electronic", "Exercise", "Experimental", "Folk", "Funk", "Gospel", "Mashup", "Metal", "Pop", "Ragtime", "Rock", "Soundtrack", "TV Theme", "Video Game", "World"];
pub static SUBGENRES: &[(&str, &[&str])] = &[("Blues", &["driving shuffle", "jump blues", "minor blues", file_format::ReadyBar::SHUFFLE, "slow blues", "texas shuffle"]), ("Electronic", &[words::AMBIENT, "big beat", words::CHIPTUNE, words::DOWNTEMPO, "drum and bass", words::DUBSTEP, words::ELECTRO, "hi-nrg", words::HOUSE, words::ITALO, "minimal techno", "synth-pop", words::TECHNO, words::TRANCE]), ("Experimental", &["serial chords", "serial synths", "serial trio", "serial winds"]), ("Funk", &[file_format::ReadyBar::DISCO, words::FUNK, "new orleans", "sixties soul", "soul ballad", "southern soul"]), ("Mashup", &["Blues", "Electronic", "Funk", "Jazz", "Metal", "Rock", "World"]), ("Pop", &[words::BAROQUE, "big studio", words::BUBBLEGUM, "folk pop", "soul pop", words::SUNSHINE, "waltz ballad"]), ("Rock", &["arena rock", "british invasion", "folk rock", "hard rock", "new wave", file_format::NamedProgression::PUNK, "rock and roll", "rock ballad", "six-eight ballad"])];
/// A subgenre with the names of its variants.
pub type SubgenreVariants = (&'static str, &'static [&'static str]);
/// Each genre with its subgenres that have variants.
pub static VARIANTS: &[(&str, &[SubgenreVariants])] = &[("Rock", &[("hard rock", &["blues-based", words::HEAVY, file_format::ReadyBar::BOOGIE, words::STOMP])])];
