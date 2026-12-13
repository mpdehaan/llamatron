// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The label of a part's setting.

use llamatron_session::document::settings::named_in;
use llamatron_strings::synths;
use llamatron_synthesis::synth::text::MSG_PART_NAMES;

use crate::prelude::*;

pub(super) fn part_label(part: &str, setting: &str) -> String {
    named(
        synths::MSG_PART_SETTING_LABEL,
        &[
            (fill::PART, named_in(MSG_PART_NAMES, part).as_str().into()),
            (fill::SETTING, setting.into()),
        ],
    )
}
