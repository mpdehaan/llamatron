// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the wow and flutter shows.

use super::constants;

pub const MSG_NAME_SHOWN: &str = "Wow & Flutter";
pub const MSG_MACHINE_LABEL: &str = "FX {number} machine";
pub const MSG_WOW_LABEL: &str = "FX {number} wow";
pub const MSG_FLUTTER_LABEL: &str = "FX {number} flutter";
pub const MSG_UNEVEN_LABEL: &str = "FX {number} uneven";
pub const MSG_DRIFT_LABEL: &str = "FX {number} drift";
pub const MSG_SCRAPE_LABEL: &str = "FX {number} scrape";
pub const MSG_CATCHES_LABEL: &str = "FX {number} catches";
pub const MSG_SCRAPE_SHOWN: &str = "Scrape";
pub const MSG_CATCHES_SHOWN: &str = "Catches";
pub const MSG_STEREO_LABEL: &str = "FX {number} stereo";
pub const MSG_MACHINE_SHOWN: &str = "Machine";
pub const MSG_WOW_SHOWN: &str = "Wow";
pub const MSG_FLUTTER_SHOWN: &str = "Flutter";
pub const MSG_UNEVEN_SHOWN: &str = "Uneven";
pub const MSG_DRIFT_SHOWN: &str = "Drift";
pub const MSG_STEREO_SHOWN: &str = "Stereo";
pub static MSG_MACHINE_NAMES: &[(&str, &str)] = &[
    (constants::STUDIO_REEL, "Studio reel"),
    (constants::HOME_REEL, "Home reel"),
    (constants::CASSETTE, "Cassette"),
    (constants::PORTABLE, "Portable"),
];
