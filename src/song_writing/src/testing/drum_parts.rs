// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a subgenre's drummer: the way of giving way to the tune, the feel, the fills, and each state's rhythms
//! and entry; and what is true of a state of any player.

use llamatron_core::editing::word::ClosedSet;

use super::constants::{
    CYMBALS, DRUMS, ENTRY, FEEL, FILLS, GIVES_WAY, KICK, PERCUSSION, SNARE, STATE,
};
use super::part_list::{change, inside, path, PartList};
use crate::band::STATE_COUNT;
use crate::drums::DrumStyle;
use crate::energy::{LEAST_ENERGY, MOST_ENERGY};
use crate::traits::kick;
use crate::traits::lists::RHYTHMS;
use crate::traits::rhythm::{ByLevel, Rhythm, RhythmContent};
use crate::writing::drummer::tracks_needed;

/// The level above the highest, at which a state is entered by no section.
const NEVER: i64 = MOST_ENERGY + 1;

/// The parts of the kit, each with the rhythm a drummer plays of it in each state.
type Part = fn(&mut DrumStyle) -> &mut ByLevel<&'static Rhythm>;
const PARTS: [(&str, Part); 4] = [
    (KICK, |drums| &mut drums.kick),
    (SNARE, |drums| &mut drums.snare),
    (CYMBALS, |drums| &mut drums.cymbals),
    (PERCUSSION, |drums| &mut drums.percussion),
];

/// A bar of a drum at rest, or of a player who is out, which no style marks for a kick or a snare.
pub(super) static REST: Rhythm =
    Rhythm { key: "at rest", of: &kick::PUSHED, name: None, played: RhythmContent::Silent };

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

/// Every rhythm of the row a rhythm's trait stands in.
pub(super) fn rhythms_beside(rhythm: &Rhythm) -> Vec<&'static Rhythm> {
    let in_row = |other: &&&'static Rhythm| other.of.shape == rhythm.of.shape;
    RHYTHMS.iter().filter(in_row).copied().collect()
}

pub(super) fn add_drums(parts: &mut PartList) {
    let drums = &parts.style.drums;
    parts.add_choice(path(&[DRUMS, GIVES_WAY]), ClosedSet::ALL, |style| &mut style.drums.gives_way);
    let feels = rhythms_beside(drums.feel);
    parts.add_choice(path(&[DRUMS, FEEL]), &feels, |style| &mut style.drums.feel);
    let fills = rhythms_beside(drums.fills);
    parts.add_choice(path(&[DRUMS, FILLS]), &fills, |style| &mut style.drums.fills);
    for state in declared_states(&drums.enters) {
        add_drum_state(parts, &path(&[DRUMS, &state_name(state)]), state);
    }
}

/// The whole kit at rest in a state.
fn rested_kit(drums: &mut DrumStyle, state: usize) {
    for (_, of) in PARTS {
        of(drums)[state] = &REST;
    }
}

/// The rhythms a part of the kit could play in a state: at rest, and each other of its row that strikes what the
/// drummer strikes anyway, so that a song with it has the same tracks.
fn other_rhythms(drums: &DrumStyle, state: usize, of: Part) -> Vec<&'static Rhythm> {
    let tracks = tracks_needed(drums);
    let has_the_same_tracks = |rhythm: &&'static Rhythm| {
        let mut other = drums.clone();
        of(&mut other)[state] = rhythm;
        tracks_needed(&other) == tracks
    };
    let beside = rhythms_beside(of(&mut drums.clone())[state]);
    let rest = beside.iter().copied().find(|rhythm| rhythm.is_rest()).unwrap_or(&REST);
    beside.into_iter().filter(has_the_same_tracks).chain([rest]).collect()
}

/// One state of the drummer: the whole kit's, each part's of it, and the state's entry.
fn add_drum_state(parts: &mut PartList, part: &[String], state: usize) {
    parts.add(part.to_vec(), vec![change(move |style| rested_kit(&mut style.drums, state))]);
    for (name, of) in PARTS {
        let every = other_rhythms(&parts.style.drums, state, of);
        parts.add_choice(inside(part, name), &every, move |style| &mut of(&mut style.drums)[state]);
    }
    let levels = entry_levels(&parts.style.drums.enters, state);
    parts.add_choice(inside(part, ENTRY), &levels, move |style| &mut style.drums.enters[state]);
}
