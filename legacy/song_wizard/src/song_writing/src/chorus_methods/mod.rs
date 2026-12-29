// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The writers of a chorus's tune, each a whole writer from a different school, offered by the ones that sound best
//! (`.claude/notes/music_theory/HOOK_AND_CHORUS.md`, "Competing Methods, Each a Whole Writer"). Each writes four
//! two-bar lines over the chorus's chords, a bar each, the first line its hook, and none scores and throws away what
//! it writes.

pub mod chord_lock;
pub mod lines;
pub(crate) mod mixed;
pub mod note_by_note;
pub mod operations;
pub mod phrase_based;
pub mod phrase_structures;
pub mod twelve_bar;
pub mod writer;

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::KeyScale;
use llamatron_strings::labels;

use crate::chorus_methods::mixed::MixedWriter;
use crate::chorus_methods::note_by_note::NoteByNoteWriter;
use crate::chorus_methods::phrase_based::PhraseBasedWriter;
use crate::chorus_methods::writer::Writer;

/// The method a subgenre's choruses are written by: which writer writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MelodyMethod {
    PhraseBased,
    NoteByNote,
    /// The hook phrase-based, the other lines note by note.
    Mixed,
}

/// The methods, in the order a person is offered them, each by the name a person sees.
impl ClosedSet for MelodyMethod {
    const ALL: &'static [MelodyMethod] =
        &[MelodyMethod::PhraseBased, MelodyMethod::NoteByNote, MelodyMethod::Mixed];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_MELODY_METHOD_PHRASE_BASED,
        labels::MSG_WIZARD_MELODY_METHOD_NOTE_BY_NOTE,
        labels::MSG_WIZARD_MELODY_METHOD_MIXED,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl MelodyMethod {
    /// The writer for one chorus on a scale, with whatever it draws for itself drawn.
    pub(crate) fn writer(
        self,
        scale: KeyScale,
        generator: &mut MersenneTwister,
    ) -> Box<dyn Writer> {
        match self {
            MelodyMethod::PhraseBased => Box::new(PhraseBasedWriter::on(scale)),
            MelodyMethod::NoteByNote => Box::new(NoteByNoteWriter::drawn(scale, generator)),
            MelodyMethod::Mixed => Box::new(MixedWriter::drawn(scale, generator)),
        }
    }
}
