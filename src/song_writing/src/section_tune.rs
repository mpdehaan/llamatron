// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tune of a kind of section, written once for the song and laid over each section of the kind.

use llamatron_music_theory::tune::TuneNote;

/// What a tune is written to, which says how it is laid over a section of another length.
pub trait TunePlan {
    /// The tune's notes laid over a section of some bars; None where the length is not one it is laid over.
    fn over_bars(&self, notes: &[TuneNote], bars: usize) -> Option<Vec<TuneNote>>;
}

/// A kind of section's tune: its plan, and its notes as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionTune<Plan> {
    pub plan: Plan,
    pub notes: Vec<TuneNote>,
}

impl<Plan: TunePlan> SectionTune<Plan> {
    /// The tune with the notes a person wrote by hand in place of the wizard's, where there are any.
    pub(crate) fn with_notes_by_hand(self, by_hand: Option<&[TuneNote]>) -> SectionTune<Plan> {
        match by_hand {
            Some(notes) => SectionTune { notes: notes.to_vec(), ..self },
            None => self,
        }
    }

    /// The tune laid over a section of some bars; None where the length is not one it is laid over.
    pub(crate) fn over_bars(&self, bars: usize) -> Option<Vec<TuneNote>> {
        self.plan.over_bars(&self.notes, bars)
    }
}
