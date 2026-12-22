// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the Chord dialog's chord stands, a pattern's step or a progression's chord: the dialog opened on it, a choice
//! of it in words, and a choice written to it.

use llamatron_document::history::GestureStart;
use llamatron_document::Document;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::fundamentals::chord_text::ChordInWords;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_model::pages::own_editors::EditedSetting;

use crate::chord_dialog::progression::{progression_chord_dialog, progression_chord_words};
use crate::chord_dialog::step::{step_chord_dialog, step_chord_words};
use crate::chord_dialog::{ChordChoice, ChordPicker};
use crate::set_session::SetSession;

/// The chord the Chord dialog picks: a step of a pattern, by the pattern's name, or a chord of an edited progression,
/// by its place from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChordHome {
    Step { pattern: String, step: usize },
    Progression { edited: EditedSetting, chord: usize },
}

impl ChordHome {
    /// The dialog on the chord, its cursor on a list; none where the set holds no such chord.
    pub fn picker(&self, document: &Document, opens_on: ChordList) -> Option<ChordPicker> {
        match self {
            ChordHome::Step { pattern, step } => {
                step_chord_dialog(document, pattern, *step, opens_on)
            }
            ChordHome::Progression { edited, chord } => {
                progression_chord_dialog(document, edited, *chord, opens_on)
            }
        }
    }

    /// A choice of the chord in words; none where the set holds no such chord.
    pub fn words(&self, document: &Document, choice: &ChordChoice) -> Option<ChordInWords> {
        match self {
            ChordHome::Step { pattern, step } => {
                Some(step_chord_words(document, pattern, *step, choice))
            }
            ChordHome::Progression { edited, chord } => {
                progression_chord_words(document, edited, *chord, choice)
            }
        }
    }

    /// The pattern whose step the chord is; none for a progression's chord.
    pub fn pattern(&self) -> Option<&str> {
        match self {
            ChordHome::Step { pattern, .. } => Some(pattern),
            ChordHome::Progression { .. } => None,
        }
    }

    /// A choice written to the chord, joining the one undo step of the changes made since a gesture began. A choice the
    /// lists offer is one the chord takes, so nothing is refused.
    pub fn write(&self, session: &mut SetSession, choice: &ChordChoice, start: GestureStart) {
        session.document.continue_gesture(start);
        match self {
            ChordHome::Step { pattern, step } => {
                let write =
                    StepWrite { name: pattern.clone(), step: *step, rows: choice.step_rows() };
                session.run(&WRITE_STEP, Request::new(Target::Step(write)));
            }
            ChordHome::Progression { edited, chord } => {
                let _ = session.write_progression_chord(edited, *chord, choice);
            }
        }
    }
}
