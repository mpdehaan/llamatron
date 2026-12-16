// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the song wizard's tests read of a plan's lines: the lines a plan states the hook in.

use llamatron_song_writing::chorus_methods::operations::LineOperation;
use llamatron_song_writing::chorus_methods::plans::{LinePlan, LineRole};

/// The lines a plan states the hook in unchanged, its ending aside.
pub(crate) fn hook_lines(plan: LinePlan) -> Vec<usize> {
    let exact = LineRole::FromHook(&[LineOperation::Exact]);
    plan.lines()
        .iter()
        .enumerate()
        .filter(|(_, planned)| planned.role == LineRole::Hook || planned.role == exact)
        .map(|(place, _)| place)
        .collect()
}
