// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The environment variables llamatron reads: the system's own, and the ones its development tools are told by.

/// The person's home folder, and the folders the system looks for programs in.
pub const HOME: &str = "HOME";
pub const PATH: &str = "PATH";
/// The seed the WAV export example plays with, and the key tour's stop to end at.
pub const LLAMATRON_SEED: &str = "LLAMATRON_SEED";
pub const TOUR_STOP: &str = "TOUR_STOP";
