// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_PAGE_NUMBER: &str = "page {number}/{total}";
pub const MSG_PAGE_OF: &str = "{page} ({index} of {total})";
pub const MSG_OCTAVE_C: &str = "C{octave}";
pub const MSG_CHORD_CHART: &str = "Chord Chart";
pub const MSG_NOTES_JOIN: &str = " ";
pub const MSG_NUMERALS_JOIN: &str = ", ";
pub const MSG_CARD_NOTES: &str = "{notes}, {inversion}    {lasting}";
pub static MSG_INVERSIONS: &[&str] = &["root position", "1st inversion", "2nd inversion", "3rd inversion"];
pub const MSG_ONE_BAR: &str = "1 bar";
pub const MSG_BARS: &str = "{bars} bars";
pub const MSG_NO_THIRD: &str = "no third";
pub const MSG_CHORD_CHANGES: &str = "Chord Changes";
pub const MSG_CHORD_CHANGES_INTRODUCTION: &str = "Each move between chords, in the order the song first makes it. Blue keys stay under your fingers; red keys move to the next chord.";
pub const MSG_CHANGE: &str = "{before}  →  {after}";
pub const MSG_CHANGE_NUMERALS: &str = "{before} → {after}   ·   {times}× in the song";
pub const MSG_ARROW: &str = "→";
pub const MSG_STAY: &str = "stay: {notes}";
pub const MSG_MOVE: &str = "move: {notes}";
pub const MSG_MOVE_TO: &str = "{before}→{after}";
pub const MSG_NAMES_JOIN: &str = ", ";
pub const MSG_NOTHING_STAYS: &str = "none";
pub const MSG_NOTHING_MOVES: &str = "nothing";
pub const MSG_ADD_NOTE: &str = "add {note}";
pub const MSG_LIFT_NOTE: &str = "lift {note}";
pub const MSG_PIANO_ROLL: &str = "Piano Roll";
pub const MSG_SECTION_TIMES: &str = "{section} ×{times}";
pub const MSG_AND: &str = "&";
pub const MSG_STRIP_HEADING: &str = "Chord changes";
pub const MSG_STRIP_KEY: &str = "blue stays, red moves";
pub const MSG_CHORD_SEQUENCE: &str = "Chord Sequence";
pub const MSG_KEY: &str = "Key: {key}";
pub const MSG_KEY_IN: &str = "{key} ({numeral} of {main})";
pub const MSG_KEY_NAME: &str = "{root} {kind}";
pub const MSG_HOLDS: &str = "·";
pub const MSG_NO_KEY_CHANGE: &str = "";
pub const MSG_NO_SECTION_NAME: &str = "";
pub const MSG_PACKET_TITLE: &str = "{song} - learning packet";
pub const MSG_SCRIPT_DESCRIPTION: &str = "Make a song of a set into its learning packet, a PDF beside the set.";
pub const MSG_SCRIPT_HELP_SET: &str = "the set file";
pub const MSG_SCRIPT_HELP_SONG: &str = "the song's name; the set's first song if not given";
pub const MSG_SCRIPT_HELP_OUTPUT: &str = "the folder the PDF goes in; the set's folder if not given";
pub const MSG_SCRIPT_HELP_PAGES: &str = "the packet's pages, comma-separated, from: {pages}; all of them if not given";
pub const MSG_SCRIPT_HELP_TRACKS: &str = "the tracks merged and read as a lead sheet, comma-separated; every track playing pitched notes if not given";
pub const MSG_SCRIPT_HELP_LEVEL: &str = "how simply the chords are printed";
pub const MSG_SCRIPT_BAD_PAGE: &str = "no packet page called ({page}), expected one of: {pages}";
pub const MSG_SCRIPT_NO_SONG: &str = "no song called ({song})";
pub const MSG_SCRIPT_WROTE: &str = "wrote {path}";
