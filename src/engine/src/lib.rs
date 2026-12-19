// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's engine: realizes a song into timed notes, and answers what follows from a realized song (its timing,
//! lengths, a scene's notes).

pub(crate) mod chord_source;
pub mod clip;
pub(crate) mod clip_player;
pub(crate) mod constants;
pub(crate) mod drift;
pub mod error;
pub mod fades;
pub mod generators;
pub(crate) mod grab_source;
pub mod groove;
pub(crate) mod keyswitch;
pub(crate) mod morph;
pub mod order;
pub(crate) mod pattern_player;
pub mod pattern_plays;
pub mod positions;
pub mod realizer;
pub mod registers;
pub(crate) mod render_cache;
pub mod row_clock;
pub mod said_lines;
pub mod shapes;
pub mod song_events;
pub mod sound;
pub(crate) mod statements;
pub mod timing;
pub(crate) mod tune_source;
pub mod units;
