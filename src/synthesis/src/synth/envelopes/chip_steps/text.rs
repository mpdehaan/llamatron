// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Chip steps.

use crate::constants::file_format::ChipDirection;

pub(crate) const MSG_LENGTH: &str = "Length";
pub(crate) const MSG_HELD: &str = "Held";
pub(crate) const MSG_LEVEL_DIRECTION: &str = "Level goes";
pub(crate) static MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES: &[(&str, &str)] =
    &[(ChipDirection::DOWN, "Down"), (ChipDirection::UP, "Up")];
pub(crate) const MSG_LOOP: &str = "Loop";
pub(crate) const MSG_CHIP_STEPS_NAME: &str = "Chip steps";
