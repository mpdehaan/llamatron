// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A progression's chord in the Chord dialog: the dialog opened on it, a choice of it in words, and a choice written
//! to the chord's quality, tensions, scale and inversion.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::fundamentals::chord_text::ChordInWords;
use llamatron_model::objects::choices::written_chord::chord_said;
use llamatron_model::objects::generators::chords::{self, MAX_PROGRESSION_INVERSION};
use llamatron_model::objects::generators::progression::{qualities, HeldProgression};
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_model::pages::own_editors::{EditedSetting, HeldSteps};
use llamatron_model::pages::page_object::PageObject;
use llamatron_strings::{fill, marks, messages, named};

use crate::chord_dialog::{ChordChoice, ChordOffer, ChordPicker};
use crate::set_session::SetSession;

/// The chords of an edited progression with the song's scale; none where the set holds no such progression.
fn held_progression(document: &Document, edited: &EditedSetting) -> Option<HeldProgression> {
    let held = edited.editor()?.held(&edited.rows, document.scope())?;
    let HeldSteps::Progression(held) = held else { return None };
    Some(held)
}

/// What the dialog offers for a chord of a progression, the progression shown by a name: every quality after the
/// scale's own, and every inversion after none.
fn progression_offer(name: &str, chord: usize) -> ChordOffer {
    let mut offered = vec![None];
    offered.extend(qualities().into_iter().map(|symbol| Some(symbol.to_string())));
    let mut quality_names = vec![messages::MSG_QUALITY_FROM_SCALE.to_string()];
    quality_names.extend(qualities().into_iter().map(|symbol| {
        named(
            marks::MSG_CHORD_SYMBOL_NAMED,
            &[(fill::SYMBOL, symbol.into()), (fill::NAME, chord_said(symbol).into())],
        )
    }));
    let mut inversions = vec![None];
    inversions.extend((1..=MAX_PROGRESSION_INVERSION).map(Some));
    let where_ = named(
        messages::MSG_CHORD_OF_PROGRESSION,
        &[(fill::CHORD, (chord + 1).into()), (fill::PROGRESSION, name.into())],
    );
    ChordOffer {
        title: named(messages::MSG_CHORD_DIALOG_TITLE, &[(fill::WHERE, where_.as_str().into())]),
        qualities: offered,
        quality_names,
        inversions,
        doublings: None,
    }
}

/// The name a progression is shown by in the dialog's title: what its page shows, else its kind's.
fn progression_name(document: &Document, edited: &EditedSetting) -> String {
    let object = PageObject::showing(document.scope(), &edited.rows.address());
    let shown = object.and_then(|object| object.shown_name(document.scope()));
    shown.unwrap_or_else(|| chords::MSG_LABEL.to_string())
}

/// The Chord dialog on a chord of a progression, its cursor on a list; none where the set holds no such chord.
pub fn progression_chord_dialog(
    document: &Document,
    edited: &EditedSetting,
    chord: usize,
    opens_on: ChordList,
) -> Option<ChordPicker> {
    let held = held_progression(document, edited)?;
    let current = held.chords.get(chord)?;
    let choice = ChordChoice {
        quality: current.quality.clone(),
        inversion: current.inversion,
        tensions: (!current.tensions.is_empty()).then(|| current.tensions.clone()),
        kind: current.scale.clone(),
        doubling: None,
    };
    let offer = progression_offer(&progression_name(document, edited), chord);
    Some(ChordPicker::new(offer, choice, opens_on))
}

/// The chords of a progression with a choice made of one; none where the set holds no such chord.
fn with_choice(
    document: &Document,
    edited: &EditedSetting,
    chord: usize,
    choice: &ChordChoice,
) -> Option<HeldProgression> {
    let mut held = held_progression(document, edited)?;
    let chosen = held.chords.get_mut(chord)?;
    chosen.quality = choice.quality.clone();
    chosen.tensions = choice.tensions.clone().unwrap_or_default();
    chosen.scale = choice.kind.clone();
    chosen.inversion = choice.inversion;
    Some(held)
}

/// A choice of a progression's chord in words; none where the set holds no such chord.
pub fn progression_chord_words(
    document: &Document,
    edited: &EditedSetting,
    chord: usize,
    choice: &ChordChoice,
) -> Option<ChordInWords> {
    with_choice(document, edited, chord, choice)?.in_words(chord)
}

impl SetSession {
    /// A choice of a progression's chord written to its quality, tensions, scale and inversion as one step of the
    /// set's history; nothing where the set holds no such chord.
    pub fn write_progression_chord(
        &mut self,
        edited: &EditedSetting,
        chord: usize,
        choice: &ChordChoice,
    ) -> Result<(), Refused> {
        let (Some(editor), Some(held)) =
            (edited.editor(), with_choice(&self.document, edited, chord, choice))
        else {
            return Ok(());
        };
        self.edit(|scope, _| editor.write(&edited.rows, scope, HeldSteps::Progression(held)))
    }
}
