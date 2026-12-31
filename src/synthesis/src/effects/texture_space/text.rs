// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Texture Space shows.

pub(crate) const MSG_NAME_SHOWN: &str = "Texture Space";
pub(crate) const MSG_SHIMMER_HEADING: &str = "SHIMMER";
pub(crate) const MSG_DECAY_LABEL: &str = "FX {number} decay";
pub(crate) const MSG_SYNC_LABEL: &str = "FX {number} sync";
pub(crate) const MSG_SIZE_LABEL: &str = "FX {number} size";
pub(crate) const MSG_DAMPING_LABEL: &str = "FX {number} damping";
pub(crate) const MSG_LOW_LABEL: &str = "FX {number} low";
pub(crate) const MSG_HIGH_LABEL: &str = "FX {number} high";
pub(crate) const MSG_MOTION_LABEL: &str = "FX {number} motion";
pub(crate) const MSG_PACE_LABEL: &str = "FX {number} pace";
pub(crate) const MSG_SHIMMER_LABEL: &str = "FX {number} shimmer";
pub(crate) const MSG_INTERVAL_LABEL: &str = "FX {number} interval";
pub(crate) const MSG_HOLD_LABEL: &str = "FX {number} hold";
pub(crate) const MSG_KILL_LABEL: &str = "FX {number} kill";
pub(crate) const MSG_DECAY_SHOWN: &str = "Decay";
pub(crate) const MSG_SYNC_SHOWN: &str = "Sync";
pub(crate) const MSG_SIZE_SHOWN: &str = "Size";
pub(crate) const MSG_DAMPING_SHOWN: &str = "Damping";
pub(crate) const MSG_LOW_SHOWN: &str = "Low";
pub(crate) const MSG_HIGH_SHOWN: &str = "High";
pub(crate) const MSG_MOTION_SHOWN: &str = "Motion";
pub(crate) const MSG_PACE_SHOWN: &str = "Pace";
pub(crate) const MSG_SHIMMER_SHOWN: &str = "Shimmer";
pub(crate) const MSG_INTERVAL_SHOWN: &str = "Interval";
pub(crate) const MSG_HOLD_SHOWN: &str = "Hold";
pub(crate) const MSG_KILL_SHOWN: &str = "Kill";
/// A Decay as its picker shows it: a decay's seconds, a swell's seconds or division of the beat, and the middle.
pub(crate) const MSG_SWELL_SECONDS_SHOWN: &str = "swell {number} s";
pub(crate) const MSG_SWELL_DIVISION_SHOWN: &str = "swell {name}";
pub(crate) const MSG_DECAY_MIDDLE_SHOWN: &str = "middle";
/// A Pace as its picker shows it, in hertz.
pub(crate) const MSG_PACE_HERTZ_SHOWN: &str = "{number} Hz";
/// The divisions of the beat a synced swell takes, by the sixteenths each lasts, longest first.
pub(crate) static MSG_SWELL_DIVISION_NAMES: &[(i64, &str)] = &[
    (16, "1/1"),
    (12, "1/2d"),
    (8, "1/2"),
    (6, "1/4d"),
    (4, "1/4"),
    (3, "1/8d"),
    (2, "1/8"),
    (1, "1/16"),
];
/// The interval a fifth up is shown by, among the shimmer's shifts by octaves.
pub(crate) const MSG_FIFTH_UP_SHOWN: &str = "+5th";
