// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the song wizard's tests read of a structure's lines: the lines a structure states the hook in.

use llamatron_song_writing::chorus_methods::operations::LineOperation;
use llamatron_song_writing::chorus_methods::phrase_structures::{LineRole, PhraseStructure};

/// The lines a structure states the hook in unchanged, its ending aside.
pub(crate) fn hook_lines(structure: PhraseStructure) -> Vec<usize> {
    let exact = LineRole::BasedOnHook(&[LineOperation::Repeated]);
    structure
        .lines()
        .iter()
        .enumerate()
        .filter(|(_, asked)| asked.role == LineRole::Hook || asked.role == exact)
        .map(|(place, _)| place)
        .collect()
}
