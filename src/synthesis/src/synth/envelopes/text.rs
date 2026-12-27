// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts several envelopes share, and those the envelopes' own code shows; each type's own are in its folder.

/// The envelopes' picture: its heading, the names of its notes where an accent moves the envelope, and why an envelope
/// that is off has none.
pub(crate) const MSG_LEVEL_PICTURE: &str = "Level";
pub(crate) const MSG_PLAIN_NOTE: &str = "Plain";
pub(crate) const MSG_ACCENTED_NOTE: &str = "Accented";
pub(crate) const MSG_OFF_NOT_DRAWN: &str = "An envelope that is off moves nothing.";
pub(crate) const MSG_ATTACK_CURVE: &str = "Curve";
pub(crate) const MSG_SUSTAIN: &str = "Sustain";
pub const MSG_RELEASE: &str = "Release";
