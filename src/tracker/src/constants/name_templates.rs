// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the program makes from other names and numbers: export files, the settings a ramp or a shape keeps by its
//! part, the keys of a sound's numbered parts, and the seeds a random choice draws from. Each is a template, filled by
//! name where it is used.

pub(crate) const WAV_FILE: &str = "{name}.wav";
/// A key pressed with Ctrl, by the letter.
pub(crate) const CONTROL_KEY: &str = "ctrl+{key}";
/// A settings page's kind of place, as a walk of the program tells places apart: what the page edits and the field,
/// and the tab a field in a tab box stands on.
pub(crate) const PLACE_KIND: &str = "{kind} {name}";
pub(crate) const PLACE_IN_TAB: &str = "{kind} {tab}: {name}";
pub(crate) const WAV_SCRATCH_FOLDER: &str = "llamatron-wav-{process}-{stamp}";
