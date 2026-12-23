// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a subgenre's harmony: its scales, and in each its loops of chords by section and its approach chord.

use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::numeral::ScaleOrigin;

use super::constants::{APPROACH_CHORD, BETWEEN_WORDS, FLAT, HARMONY};
use super::part_list::{change, for_good, inside, path, without_place, ListPart, PartList};
use crate::chart::SectionKind;
use crate::genres::SUBGENRES;
use crate::shares::WeightedChoices;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre};

/// The loops of a scale's chords for one kind of section.
type Loops = fn(&mut ScaleHarmony) -> &mut WeightedChoices<ChordLoop>;
const LOOPS: [(SectionKind, Loops); 4] = [
    (SectionKind::Verse, |harmony| &mut harmony.verse),
    (SectionKind::PreChorus, |harmony| &mut harmony.pre_chorus),
    (SectionKind::Chorus, |harmony| &mut harmony.chorus),
    (SectionKind::Bridge, |harmony| &mut harmony.bridge),
];

/// Changes the chords of the scale at a place among a subgenre's.
fn change_scale(style: &mut Subgenre, place: usize, change: impl Fn(&mut ScaleHarmony)) {
    let mut harmony = style.harmony.entries().to_vec();
    if let Some(entry) = harmony.get_mut(place) {
        change(&mut entry.value);
    }
    style.harmony = WeightedChoices::new(for_good(harmony));
}

pub(super) fn add_harmony(parts: &mut PartList) {
    let scales = parts.style.harmony.entries();
    for (place, entry) in scales.iter().enumerate() {
        let scale = path(&[HARMONY, entry.value.scale.kind()]);
        if scales.len() > 1 {
            let rest = without_place(scales, place);
            let without = change(move |style| style.harmony = WeightedChoices::new(rest));
            parts.add(scale.clone(), vec![without]);
        }
        for (section, loops) in LOOPS {
            add_loops(parts, &inside(&scale, section.word()), (place, loops));
        }
        add_approach(parts, inside(&scale, APPROACH_CHORD), place);
    }
}

/// The loops of a scale, by its place, for one kind of section: beside them, those other subgenres have in the scale.
fn add_loops(parts: &mut PartList, path: &[String], (place, loops): (usize, Loops)) {
    let Some(harmony) = parts.style.harmony.entries().get(place).map(|entry| &entry.value) else {
        return;
    };
    let entries_of = |harmony: &ScaleHarmony| loops(&mut harmony.clone()).entries();
    let elsewhere = SUBGENRES.iter().filter_map(|style| style.harmony_in(harmony.scale));
    let list = ListPart {
        entries: entries_of(harmony),
        elsewhere: elsewhere.map(entries_of).collect(),
        name: loop_name,
    };
    parts.add_list(path, &list, move |style, entries| {
        change_scale(style, place, |harmony| *loops(harmony) = WeightedChoices::new(entries));
    });
}

/// A loop of chords by its degrees, a flat before one borrowed from minor.
fn loop_name(chords: &ChordLoop) -> String {
    let names = chords.iter().map(|chord| match chord.side() {
        ScaleOrigin::Diatonic => chord.degree().to_string(),
        ScaleOrigin::BorrowedFromMinor => format!("{FLAT}{}", chord.degree()),
    });
    names.collect::<Vec<String>>().join(BETWEEN_WORDS)
}

/// The chord a section of a scale ends on to lead into a chorus: beside it, every other chord of the scale's own loops.
fn add_approach(parts: &mut PartList, path: Vec<String>, place: usize) {
    let Some(harmony) = parts.style.harmony.entries().get(place).map(|entry| &entry.value) else {
        return;
    };
    let chords = harmony.verse.entries().iter().flat_map(|entry| entry.value);
    let others = chords.filter(|chord| **chord != harmony.approach);
    let changes = others.map(|&chord| {
        change(move |style| change_scale(style, place, |harmony| harmony.approach = chord))
    });
    parts.add(path, changes.collect());
}
