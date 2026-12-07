// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chain builder's own names: the keys of the JSON it writes, its families' words, and its flag.

pub(crate) const WORKS: &str = "works";
pub(crate) const WORK: &str = "work";
pub(crate) const KEYS: &str = "keys";
pub(crate) const FROM: &str = "from";
pub(crate) const TO: &str = "to";
pub(crate) const KEY: &str = "key";
pub(crate) const COUNT: &str = "count";
pub(crate) const FAMILIES: &str = "families";
pub(crate) const FAMILY: &str = "family";
pub(crate) const WIDTHS: &str = "widths";
pub(crate) const WIDTH: &str = "width";
pub(crate) const WINDOWS: &str = "windows";
pub(crate) const CHOICES: &str = "choices";
pub(crate) const CHAINS: &str = "chains";
pub(crate) const WINDOW: &str = "window";
pub(crate) const NEXT: &str = "next";
pub(crate) const RHYTHM: &str = "rhythm";
pub(crate) const CHORD: &str = "chord";
pub(crate) const NOTE: &str = "note";
pub(crate) const CHORD_RHYTHM: &str = "chord_rhythm";
pub(crate) const NOTE_RHYTHM: &str = "note_rhythm";
pub(crate) const CHORD_NOTE: &str = "chord_note";
pub(crate) const CHORD_NOTE_RHYTHM: &str = "chord_note_rhythm";
/// The flag that prints a score's figures, a bar a line, in place of its chains.
pub(crate) const FIGURES_FLAG: &str = "--figures";
/// The flag that prints the melodic motion of the corpus under a folder, in place of chains.
pub(crate) const MOTION_FLAG: &str = "--motion";
/// The ending of a **kern score's file name.
pub(crate) const KERN_ENDING: &str = "krn";
/// The corpus's collection folders that the melodic motion is measured on.
pub(crate) const VIVALDI_FOLDER: &str = "vivaldi-op6";
pub(crate) const HAYDN_FOLDER: &str = "haydn-piano-sonatas";
pub(crate) const MOZART_FOLDER: &str = "mozart-piano-sonatas";
pub(crate) const BEETHOVEN_SONATAS_FOLDER: &str = "beethoven-piano-sonatas";
pub(crate) const BEETHOVEN_QUARTETS_FOLDER: &str = "beethoven-string-quartets";
pub(crate) const CHOPIN_FOLDER: &str = "chopin-mazurkas";
pub(crate) const JOPLIN_FOLDER: &str = "joplin";
/// The space between a table's columns, and between a figure's notes within a cell.
pub(crate) const COLUMN_GAP: &str = "  ";
pub(crate) const NOTE_GAP: &str = " ";
/// The endings of a MIDI file's name.
pub(crate) const MIDI_ENDINGS: [&str; 2] = ["mid", "midi"];
/// The fills of a printed bar of figures.
pub(crate) const BAR_FILL: &str = "bar";
pub(crate) const FIGURES_FILL: &str = "figures";
/// What follows a tonic's name to make a minor key's name for the importer.
pub(crate) const MINOR_MARK: &str = "m";
