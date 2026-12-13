// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's Chords row on the song wizard's Form tab (232 A, 234 A): a cell a bar, each the bar's chord as a
//! numeral. ENTER opens a picker of the chords the wizard plays, each with its chord in the song's key, and `[` and `]`
//! step through them; a chord chosen plays at that bar in every section of the kind, and Bksp gives the bar back to
//! the subgenre, whose chords a cell says it shows.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_music_theory::numeral::Numeral;
use llamatron_session::music::chord_text::{ChordInWords, ChordScale};
use llamatron_session::music::numerals::wizard_numeral;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::own_chords::{BarChord, CHORDS};
use llamatron_strings::legends;

use super::SharedState;
use crate::fields::field::{ChoiceField, Clearing, Edit, Field};
use crate::prelude::*;

/// One bar of a kind of section's chords, and the page's state its cell changes.
#[derive(Clone)]
struct ChordBar {
    state: SharedState,
    part: SectionKind,
    bar: usize,
}

impl ChordBar {
    fn choose(&self, app: &mut App, edit: &Edit, texts: &[String]) {
        let Edit::Choice(chosen) = edit else { return };
        let picked = texts.iter().position(|text| text == chosen);
        let chord = picked.and_then(|place| BarChord::ALL.get(place)).copied();
        if chord.is_some() {
            self.set(app, chord);
        }
    }

    fn give_back(&self, app: &mut App) {
        self.set(app, None);
    }

    /// The bar's chord for every section of its kind, or None to give the bar back to the subgenre; a refusal is said
    /// on the status line.
    fn set(&self, app: &mut App, chord: Option<BarChord>) {
        let changed =
            self.state.borrow_mut().change(|choices| choices.set_chord(self.part, self.bar, chord));
        app.taken(changed);
    }
}

/// The chords a bar may take as a song's key shows them: each numeral, and each numeral with its chord.
struct ChordTexts {
    numerals: Vec<String>,
    names: Vec<String>,
}

impl ChordTexts {
    fn of(chart: &Chart) -> ChordTexts {
        let frame = chart.frame;
        let shape = frame.shape();
        let scale = ChordScale::new(frame.key, &frame.scale_kind());
        let numerals: Vec<String> =
            BarChord::ALL.iter().map(|choice| wizard_numeral(choice.numeral(), shape)).collect();
        let names = BarChord::ALL
            .iter()
            .zip(&numerals)
            .map(|(choice, numeral)| chord_name(choice.numeral(), numeral, scale.as_ref()))
            .collect();
        ChordTexts { numerals, names }
    }

    fn numeral_of(&self, chord: Numeral) -> &str {
        let place = BarChord::of(chord).map(BarChord::index);
        place.and_then(|place| self.numerals.get(place)).map_or("", String::as_str)
    }
}

/// A chord as its picker lists it: its numeral, and its chord spelled in the song's key.
fn chord_name(chord: Numeral, numeral: &str, scale: Option<&ChordScale>) -> String {
    let kind = chord.chord_scale().map(|_| ScaleTypeWords::MINOR);
    let spelled = ChordInWords::of_degree(scale.cloned(), chord.degree(), kind).name();
    named(
        labels::MSG_WIZARD_CHORD_CHOICE,
        &[(fill::DEGREE, numeral.into()), (fill::CHORD, spelled.as_str().into())],
    )
}

/// A section's Chords row: a cell a bar, each its chord, marked as the subgenre's until a person chooses it.
pub(super) fn chords_field(state: &SharedState, chart: &Chart, place: usize) -> Option<Field> {
    let section = chart.sections.get(place)?;
    let texts = ChordTexts::of(chart);
    let own = state.borrow().choices().chords().of(section.part).get(&CHORDS);
    let cells = section
        .chords
        .iter()
        .enumerate()
        .map(|(bar, chord)| {
            let chord_bar = ChordBar { state: state.clone(), part: section.part, bar };
            let is_own = own.get(bar).copied().flatten().is_some();
            chord_cell(&chord_bar, &texts, *chord, is_own)
        })
        .collect();
    Some(Field::with_cells(labels::MSG_WIZARD_CHORDS_LABEL, cells))
}

/// One bar's cell: its chord's numeral, its picker the chords with their names, Bksp giving a chosen bar back.
fn chord_cell(bar: &ChordBar, texts: &ChordTexts, chord: Numeral, is_own: bool) -> Field {
    let label =
        named(labels::MSG_WIZARD_CHORD_BAR_LABEL, &[(fill::BAR, (bar.bar as i64 + 1).into())]);
    let chosen = bar.clone();
    let numerals = texts.numerals.clone();
    let cleared = bar.clone();
    let field = Field::choice(ChoiceField {
        label: &label,
        title: None,
        choices: texts.numerals.clone(),
        names: Some(texts.names.clone()),
        current: texts.numeral_of(chord),
        ..ChoiceField::default()
    })
    .on_change(move |app, edit| chosen.choose(app, edit, &numerals))
    .on_clear(move |app| cleared.give_back(app));
    if is_own {
        field.with_clear(Clearing::Reset)
    } else {
        field.with_remark(legends::MSG_FROM_SUBGENRE_WHAT)
    }
}
