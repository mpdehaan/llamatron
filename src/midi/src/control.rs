// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The controller numbers llamatron sends on its own channel to mark a scene's start, a tempo's two parts, and
//! play starting and stopping, which the sender reads back and the MIDI export writes.

pub const SCENE_STARTED: u8 = 102;
pub const TEMPO_COARSE: u8 = 103;
pub const TEMPO_FINE: u8 = 104;
pub const PLAY_STARTED: u8 = 105;
pub const PLAY_STOPPED: u8 = 106;
