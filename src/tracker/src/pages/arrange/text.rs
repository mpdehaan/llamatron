// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the arrange pages show that are keyed by the set file's words: the tempo and velocity ramps' labels.

use llamatron_model::file::constants::file_format;

pub(crate) static MSG_TEMPO_RAMP_LABELS: &[(&[&str], &str)] = &[
    (&[file_format::RampWay::IN, file_format::RampPart::START], "Tempo in start"),
    (&[file_format::RampWay::IN, file_format::RampPart::END], "Tempo in end"),
    (&[file_format::RampWay::IN, file_format::RampPart::OVER], "Tempo in over"),
    (&[file_format::RampWay::OUT, file_format::RampPart::START], "Tempo out start"),
    (&[file_format::RampWay::OUT, file_format::RampPart::END], "Tempo out end"),
    (&[file_format::RampWay::OUT, file_format::RampPart::OVER], "Tempo out over"),
];
pub(crate) static MSG_VELOCITY_RAMP_LABELS: &[(&[&str], &str)] = &[
    (&[file_format::RampWay::IN, file_format::RampPart::START], "Velocity in start"),
    (&[file_format::RampWay::IN, file_format::RampPart::END], "Velocity in end"),
    (&[file_format::RampWay::IN, file_format::RampPart::OVER], "Velocity in over"),
    (&[file_format::RampWay::OUT, file_format::RampPart::START], "Velocity out start"),
    (&[file_format::RampWay::OUT, file_format::RampPart::END], "Velocity out end"),
    (&[file_format::RampWay::OUT, file_format::RampPart::OVER], "Velocity out over"),
];
