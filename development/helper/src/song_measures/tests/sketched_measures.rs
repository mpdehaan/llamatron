// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every measure reads two sketches of songs whose numbers are known: one that has what it counts and one that lacks
//! it.

use std::collections::BTreeMap;

use llamatron_math::Rational;

use super::sketch::sketched_songs;
use crate::song_measures::heard::StyleSongs;
use crate::song_measures::measure::Measure;
use crate::song_measures::registry::REGISTRY;

/// The sketches, and what starts a line that is a comment and one that is a sketch.
const SKETCHES: &str = include_str!("sketched_songs.txt");
const COMMENT: char = '#';
const INDENT: char = ' ';
/// How near its known number a measure must read.
const NEAR: f64 = 0.001;

/// What a sketch is written to do: to reach its measure's goal, or to miss it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SketchAim {
    Reach,
    Miss,
}

/// Songs, with the number a measure is known to read in them.
struct KnownSongs {
    number: f64,
    songs: StyleSongs,
}

fn known_songs(line: &str) -> KnownSongs {
    let (number, songs) = line.trim().split_once(INDENT).expect("a number and songs");
    let number = Rational::parse(number).expect("a number").to_float();
    KnownSongs {
        number,
        songs: sketched_songs(songs),
    }
}

/// Every measure's sketches, by the measure's name: the first reaches its goal, and the second misses it.
fn sketches() -> BTreeMap<&'static str, Vec<KnownSongs>> {
    let mut sketches: BTreeMap<&str, Vec<KnownSongs>> = BTreeMap::new();
    let mut measure = "";
    for line in SKETCHES
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with(COMMENT))
    {
        if line.starts_with(INDENT) {
            sketches.entry(measure).or_default().push(known_songs(line));
        } else {
            measure = line;
        }
    }
    sketches
}

/// What is wrong with how a measure reads a sketch.
fn faults(measure: &Measure, known: &KnownSongs, aim: SketchAim) -> Vec<String> {
    let mut faults = Vec::new();
    let read = measure.read(&known.songs);
    if !read.is_some_and(|read| (read - known.number).abs() < NEAR) {
        faults.push(format!(
            "{}: read {read:?}, known {}",
            measure.name, known.number
        ));
    }
    if measure
        .goal
        .is_reached_by(known.number)
        .is_some_and(|reached| reached != (aim == SketchAim::Reach))
    {
        faults.push(format!(
            "{}: {} against its goal",
            measure.name, known.number
        ));
    }
    faults
}

/// What is wrong with how a measure reads its two sketches.
fn sketch_faults(measure: &Measure, sketches: &[KnownSongs]) -> Vec<String> {
    let [right, wrong] = sketches else {
        return vec![format!(
            "{}: {} sketches written for it",
            measure.name,
            sketches.len()
        )];
    };
    let mut faults = [
        faults(measure, right, SketchAim::Reach),
        faults(measure, wrong, SketchAim::Miss),
    ]
    .concat();
    if (right.number - wrong.number).abs() < NEAR {
        faults.push(format!("{}: the two sketches read the same", measure.name));
    }
    faults
}

#[test]
fn every_measure_tells_a_song_that_has_what_it_counts_from_one_that_lacks_it() {
    let mut sketches = sketches();
    let measures = REGISTRY.iter().flat_map(|group| group.measures);
    let mut wrong: Vec<String> = measures
        .flat_map(|measure| {
            let own = sketches.remove(measure.name).unwrap_or_default();
            sketch_faults(measure, &own)
        })
        .collect();
    wrong.extend(
        sketches
            .keys()
            .map(|name| format!("{name}: no such measure")),
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_measure_has_a_name_of_its_own_and_says_what_it_counts() {
    let mut names = std::collections::BTreeSet::new();
    for measure in REGISTRY.iter().flat_map(|group| group.measures) {
        assert!(
            names.insert(measure.name),
            "{} names two measures",
            measure.name
        );
        assert!(measure.counts.ends_with('.'), "{}", measure.name);
    }
}
