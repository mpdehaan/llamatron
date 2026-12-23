// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a subgenre's drummer: the way of giving way to the tune, the feel, the fills, the pieces of every second
//! bar, and each state's bar and entry; and what is true of a state of any player.

use llamatron_core::editing::word::ClosedSet;

use super::constants::{
    BACKBEAT, BACKBEAT_PIECE, CYMBAL, CYMBAL_PIECE, DRUMS, ENTRY, FEEL, FILLS, GIVES_WAY, KICK,
    SECOND_BAR, STATE,
};
use super::part_list::{change, for_good, inside, path, without_place, PartList};
use crate::band::STATE_COUNT;
use crate::drums::{DrumBar, KitPieceKind};
use crate::energy::{LEAST_ENERGY, MOST_ENERGY};
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::{TouchBar, N, P};

/// The level above the highest, at which a state is entered by no section.
const NEVER: i64 = MOST_ENERGY + 1;

const SILENT: TouchBar = &[N; EIGHTHS_IN_A_BAR];
/// A piece of the kit on each drum track.
const KIT_PIECES: [KitPieceKind; 9] = [
    KitPieceKind::Kick,
    KitPieceKind::Snare,
    KitPieceKind::Clap,
    KitPieceKind::ClosedHat,
    KitPieceKind::Ride,
    KitPieceKind::Crash,
    KitPieceKind::HighTom,
    KitPieceKind::Tambourine,
    KitPieceKind::Cowbell,
];
type Strokes = fn(&mut DrumBar) -> &mut TouchBar;
const STROKES: [(&str, Strokes); 3] = [
    (KICK, |bar| &mut bar.kick),
    (BACKBEAT, |bar| &mut bar.backbeat_beats),
    (CYMBAL, |bar| &mut bar.cymbal_beats),
];
type Piece = fn(&mut DrumBar) -> &mut KitPieceKind;
const PIECES: [(&str, Piece); 2] =
    [(BACKBEAT_PIECE, |bar| &mut bar.backbeat), (CYMBAL_PIECE, |bar| &mut bar.cymbal)];

/// A state's name: the first is the quietest.
pub(super) fn state_name(state: usize) -> String {
    format!("{STATE} {}", state + 1)
}

/// The states some level is in: each entered under the level the next one is.
pub(super) fn declared_states(enters: &[i64; STATE_COUNT]) -> Vec<usize> {
    let has_a_level =
        |state: &usize| enters.get(state + 1).is_none_or(|next| enters[*state] < *next);
    (0..STATE_COUNT).filter(has_a_level).collect()
}

/// The levels a state could be entered at: from the level the state under it is entered at to the level the state over
/// it is.
pub(super) fn entry_levels(enters: &[i64; STATE_COUNT], state: usize) -> Vec<i64> {
    let lowest = state.checked_sub(1).and_then(|under| enters.get(under)).copied();
    let highest = enters.get(state + 1).copied();
    (lowest.unwrap_or(LEAST_ENERGY)..=highest.unwrap_or(NEVER)).collect()
}

/// A drum's bar with every stroke left out and every rest struck.
fn turned_over(bar: TouchBar) -> TouchBar {
    let strokes = bar.iter().map(|stroke| if stroke.is_some() { N } else { P });
    for_good(strokes.collect())
}

pub(super) fn add_drums(parts: &mut PartList) {
    let drums = &parts.style.drums;
    parts.add_choice(path(&[DRUMS, GIVES_WAY]), ClosedSet::ALL, |style| &mut style.drums.gives_way);
    parts.add_choice(path(&[DRUMS, FEEL]), ClosedSet::ALL, |style| &mut style.drums.feel);
    parts.add_choice(path(&[DRUMS, FILLS]), ClosedSet::ALL, |style| &mut style.drums.fills);
    for (place, (piece, _)) in drums.second_bar.iter().enumerate() {
        let without =
            change(move |style| style.drums.second_bar = without_place(drums.second_bar, place));
        parts.add(path(&[DRUMS, SECOND_BAR, &format!("{piece:?}")]), vec![without]);
    }
    for state in declared_states(&drums.enters) {
        add_drum_state(parts, &path(&[DRUMS, &state_name(state)]), state);
    }
}

/// One state of the drummer: silent instead, and each piece of its bar and its entry.
fn add_drum_state(parts: &mut PartList, part: &[String], state: usize) {
    let bar = &parts.style.drums.bars[state];
    let silent = change(move |style| {
        let bar = &mut style.drums.bars[state];
        for (_, strokes) in STROKES {
            *strokes(bar) = SILENT;
        }
        bar.others = &[];
    });
    parts.add(part.to_vec(), vec![silent]);
    for (name, strokes) in STROKES {
        let turned = turned_over(strokes(&mut bar.clone()));
        let part = inside(part, name);
        parts.add_choice(part, &[turned], move |style| strokes(&mut style.drums.bars[state]));
    }
    for (name, piece) in PIECES {
        let part = inside(part, name);
        parts.add_choice(part, &KIT_PIECES, move |style| piece(&mut style.drums.bars[state]));
    }
    for (place, (piece, _)) in bar.others.iter().enumerate() {
        let rest = without_place(bar.others, place);
        let without = change(move |style| style.drums.bars[state].others = rest);
        parts.add(inside(part, format!("{piece:?}")), vec![without]);
    }
    let levels = entry_levels(&parts.style.drums.enters, state);
    parts.add_choice(inside(part, ENTRY), &levels, move |style| &mut style.drums.enters[state]);
}
