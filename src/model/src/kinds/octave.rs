// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting that is an octave, which every object with an octave declares its own with.

use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use crate::values::note::{MAX_OCTAVE, MIN_OCTAVE};

/// A setting of an octave, shown as the set numbers octaves, the octave given where it is left out.
pub(crate) const fn octave(
    name: &'static str,
    label: &'static str,
    left_out: i64,
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(MIN_OCTAVE, MAX_OCTAVE))
        .defaulting_to(left_out)
        .formatted_as(Format::octave())
}
