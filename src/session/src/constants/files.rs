// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the session gives the files and folders it makes, each a template filled by name where it is used, and the
//! name of a set never saved.

pub const WAV_FILE: &str = "{name}.wav";
pub const WAV_SCRATCH_FOLDER: &str = "llamatron-wav-{process}-{stamp}";
pub const UNTITLED: &str = "untitled";
