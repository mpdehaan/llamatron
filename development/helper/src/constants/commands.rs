// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the comparison steps, and of the messages playback sends the backend that share them.

/// The line of Words every note the headroom's measure plays says, the only one its sound holds, which only a speech
/// synth reads.
pub(crate) const SAID_LINE: &str = "hello";
pub(crate) const EDITS: &str = "edits";
pub(crate) const IMPORT: &str = "import";
pub(crate) const LAYOUT: &str = "layout";
pub(crate) const LIVE: &str = "live";
pub(crate) const LIVE_EDIT: &str = "live_edit";
pub(crate) const LOAD: &str = "load";
pub(crate) const MIDI: &str = "midi";
pub(crate) const MIGRATE: &str = "migrate";
pub(crate) const PATTERN_EDITS: &str = "pattern_edits";
pub(crate) const RENDER: &str = "render";
pub(crate) const SAVE: &str = "save";
pub(crate) const SCENE_VIEW: &str = "scene_view";
pub(crate) const SYNTH: &str = "synth";
pub(crate) const TIMELINE: &str = "timeline";
pub(crate) const WAV: &str = "wav";
