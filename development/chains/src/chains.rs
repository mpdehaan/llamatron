// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Markov chains of a run of figures, counted for seven families, each keeping some of a figure's aspects (its
//! rhythm, its chord, its note) and leaving the rest out, so that a block may take each aspect from a different source.
//! For each family and each width, every window of that many figures in a row is counted with how many times each next
//! figure follows it; the next window is the window moved on by one.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use llamatron_math::Rational;

use crate::figures::Figure;
use crate::names;

/// The window widths counted.
pub(crate) const WIDTHS: RangeInclusive<usize> = 3..=10;
/// What a figure's note against its chord is where no chord is heard.
const NO_CHORD: &str = "N";

/// One value of a figure's aspect: a chord's numeral or a degree, or a number of half steps or sixteenths.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Value {
    Text(String),
    Number(Rational),
}

/// What a figure is in one family: the values of the aspects the family keeps, in order.
pub(crate) type Element = Vec<Value>;
/// What follows a window: each next element and how many times it does.
pub(crate) type Followers = BTreeMap<Element, usize>;

/// Which of a figure's aspects a family keeps: its rhythm (length and step), its chord, its note (against the chord where
/// the chord is left out, of the key where it is kept), or a pair of them, or all three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Rhythm,
    Chord,
    Note,
    ChordRhythm,
    NoteRhythm,
    ChordNote,
    ChordNoteRhythm,
}

impl Family {
    pub(crate) const ALL: [Family; 7] = [
        Family::Rhythm,
        Family::Chord,
        Family::Note,
        Family::ChordRhythm,
        Family::NoteRhythm,
        Family::ChordNote,
        Family::ChordNoteRhythm,
    ];

    /// The family's word in the dump.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Family::Rhythm => names::RHYTHM,
            Family::Chord => names::CHORD,
            Family::Note => names::NOTE,
            Family::ChordRhythm => names::CHORD_RHYTHM,
            Family::NoteRhythm => names::NOTE_RHYTHM,
            Family::ChordNote => names::CHORD_NOTE,
            Family::ChordNoteRhythm => names::CHORD_NOTE_RHYTHM,
        }
    }

    /// What a figure is in this family.
    fn element_of(self, figure: &Figure) -> Element {
        let chord = Value::Text(figure.chord.clone());
        let key_degree = Value::Text(figure.key_degree.clone());
        let against_chord = figure
            .chord_steps
            .map_or(Value::Text(NO_CHORD.to_string()), |steps| {
                Value::Number(Rational::whole(i128::from(steps)))
            });
        let (length, step) = (Value::Number(figure.length), Value::Number(figure.step));
        match self {
            Family::Rhythm => vec![length, step],
            Family::Chord => vec![chord],
            Family::Note => vec![against_chord],
            Family::ChordRhythm => vec![chord, length, step],
            Family::NoteRhythm => vec![against_chord, length, step],
            Family::ChordNote => vec![chord, key_degree],
            Family::ChordNoteRhythm => vec![chord, key_degree, length, step],
        }
    }
}

/// The chain of one family and one width: each window of elements in a row and what follows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Chain {
    pub(crate) width: usize,
    pub(crate) windows: BTreeMap<Vec<Element>, Followers>,
}

impl Chain {
    /// How many windows are followed by more than one element, where the chain has a choice to make.
    pub(crate) fn choice_count(&self) -> usize {
        self.windows
            .values()
            .filter(|followers| followers.len() > 1)
            .count()
    }

    /// The windows, the most often followed first, then in order.
    pub(crate) fn windows_by_use(&self) -> Vec<(&Vec<Element>, &Followers)> {
        let mut windows: Vec<(&Vec<Element>, &Followers)> = self.windows.iter().collect();
        windows.sort_by_key(|(_, followers)| std::cmp::Reverse(followers.values().sum::<usize>()));
        windows
    }
}

/// A family's chains, one for each width.
#[derive(Clone, Debug)]
pub(crate) struct FamilyChains {
    pub(crate) family: Family,
    pub(crate) chains: Vec<Chain>,
}

/// Each family's chains over a run of figures.
pub(crate) fn chains_of(figures: &[Figure]) -> Vec<FamilyChains> {
    Family::ALL
        .iter()
        .map(|family| {
            let elements: Vec<Element> = figures
                .iter()
                .map(|figure| family.element_of(figure))
                .collect();
            FamilyChains {
                family: *family,
                chains: WIDTHS.map(|width| chain_of(&elements, width)).collect(),
            }
        })
        .collect()
}

/// Add another score's chains to these, family by family and width by width, each window's counts summed.
pub(crate) fn add_chains(families: &mut [FamilyChains], other: Vec<FamilyChains>) {
    for (family, more) in families.iter_mut().zip(other) {
        for (chain, more_chain) in family.chains.iter_mut().zip(more.chains) {
            chain.add(more_chain);
        }
    }
}

impl Chain {
    /// Add another chain of the same width: each window's followers counted together.
    fn add(&mut self, other: Chain) {
        for (window, followers) in other.windows {
            let held = self.windows.entry(window).or_default();
            for (element, count) in followers {
                *held.entry(element).or_default() += count;
            }
        }
    }
}

fn chain_of(elements: &[Element], width: usize) -> Chain {
    let mut windows: BTreeMap<Vec<Element>, Followers> = BTreeMap::new();
    for run in elements.windows(width + 1) {
        let (window, next) = run.split_at(width);
        let followers = windows.entry(window.to_vec()).or_default();
        *followers.entry(next[0].clone()).or_default() += 1;
    }
    Chain { width, windows }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn figure(degree: &str) -> Figure {
        let (first_bar, quarter) = (1, 4);
        Figure {
            chord: "I".to_string(),
            key_degree: degree.to_string(),
            chord_steps: Some(0),
            length: Rational::whole(quarter),
            step: Rational::ZERO,
            bar: first_bar,
        }
    }

    /// Every window of three is counted with what follows it: where a window is followed by two different figures it
    /// offers a choice, each counted as often as it follows.
    #[test]
    fn a_window_counts_each_figure_that_follows_it() {
        let degrees = ["1", "2", "3", "1", "2", "3", "1", "2", "5"];
        let figures: Vec<Figure> = degrees.iter().map(|degree| figure(degree)).collect();
        let families = chains_of(&figures);
        let chord_note = families
            .iter()
            .find(|chains| chains.family == Family::ChordNote)
            .unwrap();
        let narrowest = &chord_note.chains[0];
        let element = |degree: &str| vec![Value::Text("I".into()), Value::Text(degree.into())];
        let window = vec![element("3"), element("1"), element("2")];
        let followers = &narrowest.windows[&window];
        let (once, both) = (1, 2);
        assert_eq!(narrowest.width, *WIDTHS.start());
        assert_eq!(followers.len(), both);
        assert_eq!(followers[&element("3")], once);
        assert_eq!(followers[&element("5")], once);
        assert_eq!(narrowest.choice_count(), once);
    }
}
