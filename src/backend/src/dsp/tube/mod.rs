// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tube and the stage around it (.claude/notes/synthesis/EFFECTS_RESEARCH.md, section 17): the tube's current, that
//! current solved against its load, and the stage whose bias moves with the sound.

pub mod current;
pub mod curve;
pub mod stage;
