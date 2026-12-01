// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Musician";
pub const MSG_KIND_WORD: &str = generator_names::PLAYER;
pub const MSG_CAPTION_WORD: &str = generator_names::MUSICIAN;
pub const MSG_CHANGED_WORD: &str = "Musician";
pub const MSG_PLAYER_HEADING: &str = "Player";
pub const MSG_TOUCH_HEADING: &str = "Touch";
pub const MSG_SECTIONS_CAPTION: &str = "Sections";
pub const HELP_PAGE: &str = "\nPlays a clip as a player of the band would. Every note is one the clip wrote: moved, left out, held or made softer.\nChords from: the track whose chords the notes follow. Tune from: the track with the tune, which the musician plays round.\nActivity: fewer of the notes, or long notes struck again. Loudness and Looseness: how loud, and how evenly.\nGives way: softer under the tune, or silent until the tune rests. Accents: the notes of the bar leaned on.\nNotes: as written, each held until the next, or short. Range: an octave lower or higher, inside the instrument.\nSections: a row for each kind of section the song's scenes have: whether the musician plays there, and how.\n";
