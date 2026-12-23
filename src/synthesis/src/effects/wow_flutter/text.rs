// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the wow and flutter shows.

use super::constants;

pub(crate) const MSG_NAME_SHOWN: &str = "Wow & Flutter";
pub(crate) const MSG_MACHINE_LABEL: &str = "FX {number} machine";
pub(crate) const MSG_UNEVEN_LABEL: &str = "FX {number} uneven";
pub(crate) const MSG_DRIFT_LABEL: &str = "FX {number} drift";
pub(crate) const MSG_SCRAPE_LABEL: &str = "FX {number} scrape";
pub(crate) const MSG_CATCHES_LABEL: &str = "FX {number} catches";
pub(crate) const MSG_SCRAPE_SHOWN: &str = "Scrape";
pub(crate) const MSG_CATCHES_SHOWN: &str = "Catches";
pub(crate) const MSG_MACHINE_SHOWN: &str = "Machine";
pub(crate) const MSG_UNEVEN_SHOWN: &str = "Uneven";
pub(crate) const MSG_DRIFT_SHOWN: &str = "Drift";
pub(crate) static MSG_MACHINE_NAMES: &[(&str, &str)] = &[
    (constants::STUDIO_REEL, "Studio reel"),
    (constants::HOME_REEL, "Home reel"),
    (constants::CASSETTE, "Cassette"),
    (constants::PORTABLE, "Portable"),
];
/// Its picture: its heading and its axis of pitch.
pub(crate) const MSG_PITCH_PICTURE: &str = "Pitch";
pub(crate) const MSG_PITCH_AXIS: &str = "Pitch";
