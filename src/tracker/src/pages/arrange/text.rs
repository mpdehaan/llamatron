// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the arrange pages show that are keyed by the set file's words: the velocity ramps' labels, which a clip's
//! velocity tab finds by way and part until the clip's settings have keys of their own.

use llamatron_model::file::constants::file_format;

use crate::prelude::*;

pub(crate) static MSG_VELOCITY_RAMP_LABELS: &[(&[&str], &str)] = &[
    (
        &[file_format::RampWayWords::IN, file_format::RampPartWords::START],
        labels::MSG_VELOCITY_IN_START_LABEL,
    ),
    (
        &[file_format::RampWayWords::IN, file_format::RampPartWords::END],
        labels::MSG_VELOCITY_IN_END_LABEL,
    ),
    (
        &[file_format::RampWayWords::IN, file_format::RampPartWords::OVER],
        labels::MSG_VELOCITY_IN_OVER_LABEL,
    ),
    (
        &[file_format::RampWayWords::OUT, file_format::RampPartWords::START],
        labels::MSG_VELOCITY_OUT_START_LABEL,
    ),
    (
        &[file_format::RampWayWords::OUT, file_format::RampPartWords::END],
        labels::MSG_VELOCITY_OUT_END_LABEL,
    ),
    (
        &[file_format::RampWayWords::OUT, file_format::RampPartWords::OVER],
        labels::MSG_VELOCITY_OUT_OVER_LABEL,
    ),
];
