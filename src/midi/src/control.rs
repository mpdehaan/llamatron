// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The controller numbers llamatron sends on its own channel to mark a scene's start, a tempo's two parts, play
//! starting and stopping, a fade's gain in two parts, and the stop of the notes that ring past their ends, which the
//! sender reads back and the MIDI export writes, the fade's and the ringing notes' never.

pub const SCENE_STARTED: u8 = 102;
pub const TEMPO_COARSE: u8 = 103;
pub const TEMPO_FINE: u8 = 104;
pub const PLAY_STARTED: u8 = 105;
pub const PLAY_STOPPED: u8 = 106;
pub const FADE_COARSE: u8 = 107;
pub const FADE_FINE: u8 = 108;
pub const RINGING_STOPPED: u8 = 109;
