// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Vactrol.

use crate::constants::spec;

pub(crate) static MSG_VACTROL_TRIGGER_NAMES: &[(&str, &str)] =
    &[(spec::TRIGGER, "Trigger"), (spec::GATE, "Gate")];
pub(crate) const MSG_VACTROL_NAME: &str = "Vactrol";
