// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the test of an export from a terminal uses: the program's, its files' and the computer's.

/// What the program is told, to export WAV files.
pub(crate) const TO_WAV: [&str; 2] = ["--to", "wav"];
/// The folder the test's set and its exports go to, and the set.
pub(crate) const FOLDER: &str = "terminal_export";
pub(crate) const SET: &str = "two_songs.yml";
/// What a terminal does to a program on Ctrl+C.
pub(crate) const INTERRUPT: [&str; 2] = ["kill", "-INT"];
