// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of a sound as the tracker writes it and the backend reads it: its parts, settings and their values.

pub const ENGINE: &str = "engine";
pub const FILTER_SHARING: &str = "filter_sharing";
pub const HIGHEST: &str = "highest";
pub const KIND: &str = "kind";
pub const LOWEST: &str = "lowest";
pub const NAME: &str = "name";
pub const NOTE: &str = "note";
pub const PERCUSSION: &str = "percussion";
pub const PER_NOTE: &str = "per_note";
pub const SONG: &str = "song";
pub const SOURCE_CC: &str = "source_cc";
pub const VALUE: &str = "value";
pub const VIA_CC: &str = "via_cc";

/// Whether a mixer, read as a sound by the mixers page, is silent.
pub const MUTE: &str = "mute";

/// Whether an effect block is bypassed: its sound flows on to the next block untouched.
pub const BYPASS: &str = "bypass";
pub const WHAT: &str = "what";
