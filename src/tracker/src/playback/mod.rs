// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing and exporting sound: real-time playback, the WAV export, the export dialog's work, the data the backend reads, and the built-in sounds.

pub(crate) mod constants;
pub mod effect_blocks;
pub mod exporting;
pub mod instrument_sound;
pub mod msgpack;
pub mod realtime;
pub mod silent_instruments;
pub mod sound_spec;
pub mod wav;
