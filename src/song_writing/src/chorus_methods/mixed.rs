// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A writer whose hook comes from the stock figures and whose other lines come from expectation: the hook a riff the
//! ear half knows, the answers and new notes drawn as a listener expects, so that the chorus is held together by
//! steps around the hook (the research's recommended combination, joined at whole lines).

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::note_by_note::NoteByNoteWriter;
use crate::chorus_methods::phrase_based::PhraseBasedWriter;
use crate::chorus_methods::writer::{NewLineInputs, Writer};

/// The hook phrase-based, the rest note by note.
pub(crate) struct MixedWriter {
    phrase_based: PhraseBasedWriter,
    expected: NoteByNoteWriter,
}

impl MixedWriter {
    pub(crate) fn drawn(scale: KeyScale, generator: &mut MersenneTwister) -> MixedWriter {
        MixedWriter {
            phrase_based: PhraseBasedWriter::on(scale),
            expected: NoteByNoteWriter::drawn(scale, generator),
        }
    }
}

impl Writer for MixedWriter {
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        self.phrase_based.hook(chords, generator)
    }

    fn answer(
        &self,
        hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        self.expected.answer(hook, chords, generator)
    }

    fn notes_on(&self, line: &NewLineInputs<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        self.expected.notes_on(line, generator)
    }
}
