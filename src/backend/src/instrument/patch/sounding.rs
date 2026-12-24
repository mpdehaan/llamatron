// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a patch tells of its newest note, for the pictures of its instrument's parts that move while it sounds: worked
//! out once a chunk, only for the instrument whose output is shown.

use llamatron_synthesis::dsp::smoother::SETTLED;
use llamatron_synthesis::pictures::movement::{NoteOnPictures, SoundingModulator};
use llamatron_synthesis::synth::envelopes::{NoteTime, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE};
use llamatron_synthesis::synth::matrix::SourceValues;

use super::modular::PartsVoice;
use super::note_modulators::NoteModulators;
use super::voice::Voice;
use super::{cutoff_octaves, Env2Sweep};

/// What a note's voice last read as a chunk ended: the note's time, its sources, and whether anything read its Env 2.
pub(super) struct LastRead<'a> {
    pub(super) note: NoteTime,
    pub(super) sources: &'a SourceValues,
    pub(super) wants_env2: bool,
}

/// A note as its voice plays it at the end of a chunk.
pub(super) fn sounding_note(
    modular: &PartsVoice,
    voice: &Voice,
    modulators: &NoteModulators<'_>,
    read: &LastRead<'_>,
) -> NoteOnPictures {
    let LastRead { note, sources, wants_env2 } = *read;
    let moved = modular.matrix.moved(sources);
    let envelopes = sources.envelopes;
    let octaves = if modular.own_filter {
        voice.octaves.last()
    } else {
        let sweep = Env2Sweep { env2: envelopes[ENV2_PLACE], edit_left: SETTLED };
        moved.cutoff + cutoff_octaves(modular, voice, sweep)
    };
    let cycles = modulators.cycles(&voice.lfo_cycles);
    NoteOnPictures {
        age: note.age,
        released: note.released.map(|released| note.age - released).filter(|since| *since >= 0.0),
        envelopes: [
            Some(envelopes[ENV1_PLACE]),
            wants_env2.then_some(envelopes[ENV2_PLACE]),
            modular.reads_env3.then_some(envelopes[ENV3_PLACE]),
        ],
        modulators: std::array::from_fn(|place| {
            Some(SoundingModulator { value: sources.lfos[place], cycles: cycles[place]? })
        }),
        octaves,
        resonance: moved.resonance,
        routes: modulators.slot_shares(modular, sources),
    }
}
