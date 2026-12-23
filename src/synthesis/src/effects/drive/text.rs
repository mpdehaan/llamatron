// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the drive shows: its labels, the short labels its tab shows beside them, and the names of its
//! choices.

use crate::constants::file_format;

pub(crate) const MSG_EFFECT_CURVE_LABEL: &str = "FX {number} curve";
pub(crate) const MSG_EFFECT_AMOUNT_LABEL: &str = "FX {number} amount";
/// The short labels the tab shows beside each setting.
pub(crate) const MSG_EFFECT_CURVE_SHOWN: &str = "Curve";
pub(crate) const MSG_EFFECT_AMOUNT_SHOWN: &str = "Amount";
pub(crate) static MSG_CURVE_NAMES: &[(&str, &str)] = &[
    (file_format::DriveCurveWords::SOFT, "Soft"),
    (file_format::DriveCurveWords::WARM, "Warm"),
    (file_format::DriveCurveWords::HARD, "Hard"),
    (file_format::DriveCurveWords::FOLD, "Fold"),
    (file_format::DriveCurveWords::WRAP, "Wrap"),
];
/// The effect's name as the effect picker shows it.
pub(crate) const MSG_NAME_SHOWN: &str = "Drive";
/// Its picture.
pub(crate) const MSG_CURVE_PICTURE: &str = "Level in, level out";
