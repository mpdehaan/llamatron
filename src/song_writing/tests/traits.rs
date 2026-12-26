// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The catalog of traits is whole: every trait and every rhythm stands in it once, every pair of traits fits, every
//! rhythm a subgenre marks is one of its row, and a person can tell every entry of its lists from the others.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::time::Time;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::{BAR, CELL};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::ready_bars::{ReadyBar, READY_BARS};
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::grid::RhythmGrid;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::testing::{given_rhythms, GivenRhythm};
use llamatron_song_writing::traits::lists::{RHYTHMS, TRAITS};
use llamatron_song_writing::traits::rhythm::Rhythm;
use llamatron_song_writing::traits::row_levels::PLAYER_ROWS;
use llamatron_song_writing::traits::Trait;
use llamatron_strings::labels;

use crate::made_song::MadeSong;

/// The folder of the groups' files, and its files that declare no trait.
const GROUPS: &str = "src/traits";
const NO_GROUPS: [&str; 7] = [
    "src/traits/mod.rs",
    "src/traits/lists.rs",
    "src/traits/lines.rs",
    "src/traits/rhythm.rs",
    "src/traits/given.rs",
    "src/traits/row_levels.rs",
    "src/traits/texts.rs",
];

/// The length of an eighth, in which the catalog writes a guitar's bar.
const EIGHTH_CELL: Time = Time::whole_notes(1, 8);
/// The seed of the songs a stroke's length is read from.
const SEED: i64 = 1;
/// The ready-made bars whose names a guitar's rhythms show and that those rhythms play otherwise: two without their
/// accents, and stabs half as long on a style's Grid of sixteenths.
const BARS_PLAYED_OTHERWISE: [&str; 3] =
    [labels::MSG_FOLK_STRUM_BAR, labels::MSG_FOUR_TO_THE_BAR_BAR, labels::MSG_OFFBEAT_STABS_BAR];

/// The group a key names before its point.
fn group_of(key: &str) -> &str {
    key.split('.').next().unwrap_or(key)
}

/// The names of the groups' files.
fn group_files() -> io::Result<BTreeSet<String>> {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let others = NO_GROUPS.map(|file| crate_folder.join(file));
    let folder = crate_folder.join(GROUPS).read_dir()?;
    let groups = folder.flatten().map(|file| file.path()).filter(|file| !others.contains(file));
    Ok(groups.filter_map(|file| Some(file.file_stem()?.to_str()?.to_string())).collect())
}

/// Every rhythm the subgenres mark.
fn marked_rhythms() -> Vec<GivenRhythm> {
    let marked = SUBGENRES.iter().map(|style| given_rhythms(style.players, &style.drums));
    marked.flatten().collect()
}

#[test]
fn every_trait_has_a_number_and_a_key_of_its_own() {
    let numbers: Vec<usize> = TRAITS.iter().map(|each| usize::from(each.number)).collect();
    let counted: Vec<usize> = (1..=TRAITS.len()).collect();
    assert_eq!(numbers, counted, "the traits stand in the order of their numbers, none left out");
    let keys: BTreeSet<&str> = TRAITS.iter().map(|each| each.key).collect();
    assert_eq!(keys.len(), TRAITS.len(), "no two traits have one key");
    let rhythms: BTreeSet<&str> = RHYTHMS.iter().map(|each| each.key).collect();
    assert_eq!(rhythms.len(), RHYTHMS.len(), "no two rhythms have one key");
}

#[test]
fn every_file_of_the_catalog_is_in_its_list() {
    let listed: BTreeSet<String> =
        TRAITS.iter().map(|each| group_of(each.key).to_string()).collect();
    let files = group_files().expect("the groups' folder");
    assert_eq!(listed, files, "each group's file, and the groups the list names");
    for rhythm in RHYTHMS {
        assert!(listed.contains(group_of(rhythm.key)), "{}: its file", rhythm.key);
        assert!(TRAITS.contains(&rhythm.of), "{}: its trait", rhythm.key);
    }
}

/// What is wrong with the traits a trait goes with and those it cannot stand with.
fn pair_faults(each: &'static Trait) -> Vec<String> {
    let mut faults = Vec::new();
    for other in each.goes_with {
        if !TRAITS.contains(other) || *other == each {
            faults.push(format!("{} goes with {}", each.key, other.key));
        }
        if each.clashes.iter().any(|clash| clash.with == *other) {
            faults.push(format!("{} goes with {} and clashes with it", each.key, other.key));
        }
    }
    for clash in each.clashes {
        let is_stated_back = clash.with.clashes.iter().any(|back| back.with == each);
        if !is_stated_back || clash.reason.is_empty() || clash.with == each {
            faults.push(format!("{} clashes with {} from one side", each.key, clash.with.key));
        }
    }
    faults
}

#[test]
fn every_pair_of_traits_fits() {
    let faults: Vec<String> = TRAITS.iter().flat_map(|each| pair_faults(each)).collect();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn every_rhythm_is_marked_by_a_subgenre_or_is_its_trait_s_own() {
    let marked = marked_rhythms();
    let is_marked = |key: &str| marked.iter().any(|given| given.rhythm.key == key);
    let is_own = |key: &str, of: &Trait| {
        let own = of.offered.as_ref().map(|offered| offered.rhythms);
        own.is_some_and(|own| own.iter().any(|rhythm| rhythm.key == key))
    };
    let unused: Vec<&str> = RHYTHMS
        .iter()
        .filter(|rhythm| !is_marked(rhythm.key) && !is_own(rhythm.key, rhythm.of))
        .map(|rhythm| rhythm.key)
        .collect();
    assert!(unused.is_empty(), "rhythms nothing plays: {unused:?}");
}

#[test]
fn a_trait_is_offered_where_a_rhythm_plays_it_and_starts_on_one_of_its_own() {
    for each in TRAITS {
        let has_rhythms = each.rhythms().next().is_some();
        assert_eq!(each.offered.is_some(), has_rhythms, "{}: offered", each.key);
        let own = each.offered.as_ref().map(|offered| offered.rhythms);
        for rhythm in own.iter().flatten() {
            assert!(rhythm.of == *each, "{} starts on {}, of another", each.key, rhythm.key);
        }
    }
}

/// The entries that read alike in the list of a trait's rhythms on a Grid.
fn entries_alike(each: &'static Trait, grid: RhythmGrid) -> Vec<String> {
    let mut read = BTreeSet::new();
    let offered = each.rhythms().filter(|rhythm| rhythm.fits(grid));
    let is_told_twice = |rhythm: &&Rhythm| !read.insert((rhythm.text(), rhythm.loudness()));
    let alike = offered.filter(is_told_twice);
    alike.map(|rhythm| format!("{} on {grid:?}: {}", rhythm.key, rhythm.text())).collect()
}

#[test]
fn no_two_rhythms_of_a_trait_read_alike_on_one_grid() {
    let lists = TRAITS.iter().flat_map(|each| RhythmGrid::ALL.iter().map(move |grid| (each, grid)));
    let alike: Vec<String> = lists.flat_map(|(each, grid)| entries_alike(each, *grid)).collect();
    assert!(alike.is_empty(), "{}", alike.join("\n"));
}

/// Whether a trait stands in a row of a player of the band, whose rhythms are named where a drum's are counted.
fn is_of_a_player(each: &Trait) -> bool {
    each.row().is_some_and(|row| PLAYER_ROWS.iter().any(|level| level.is_of(row)))
}

#[test]
fn every_rhythm_of_a_player_has_a_name_of_its_own_in_its_trait() {
    let several = TRAITS.iter().filter(|each| each.has_several_rhythms());
    for each in several.filter(|each| is_of_a_player(each)) {
        let names: Vec<String> = each.rhythms().map(Rhythm::text).collect();
        let told_apart: BTreeSet<&String> = names.iter().collect();
        assert!(names.iter().all(|name| !name.is_empty()), "{}: {names:?}", each.key);
        assert_eq!(told_apart.len(), names.len(), "{}: {names:?}", each.key);
    }
}

/// A ready-made bar's strokes in their marks, an eighth to a mark.
fn marks_in_eighths(bar: &ReadyBar) -> String {
    let nothing = GuitarStroke::Nothing.mark();
    let strokes = bar.strokes.iter().filter_map(|word| GuitarStroke::from_word(word));
    let marks = strokes.map(GuitarStroke::mark);
    if bar.cell == EIGHTH_CELL {
        return marks.collect();
    }
    marks.flat_map(|mark| [mark, nothing.clone()]).collect()
}

/// Whether some of a ready-made bar's strokes are accented and others are not, which a catalog's bar never is.
fn has_uneven_accents(bar: &ReadyBar) -> bool {
    let nothing = GuitarStroke::Nothing.word();
    let struck = bar.strokes.iter().zip(bar.accents).filter(|(stroke, _)| **stroke != nothing);
    let accents: BTreeSet<&bool> = struck.map(|(_, is_accented)| is_accented).collect();
    accents.len() > 1
}

/// The lengths of a stroke in the guitars' bars of a style's song.
fn stroke_lengths(style: &'static Subgenre) -> Vec<Time> {
    let made = MadeSong::of(style, SEED);
    let (song, scenes) = (made.song(), made.scenes());
    let clips = scenes.iter().flat_map(|scene| {
        song.tracks()
            .iter()
            .filter_map(|track| scene.clip_slot(track.id())?.built_in(ACCOMPANIMENT))
    });
    let with_a_bar = clips.filter(|played| played.own(&BAR).is_some());
    with_a_bar.map(|played| played.get(&CELL)).collect()
}

/// Whether a rhythm's stabs last as long as a ready-made bar's in no style that marks it: a stab lasts one stroke.
fn has_shorter_stabs(rhythm: &Rhythm, bar: &ReadyBar) -> bool {
    let marks = |style: &&&'static Subgenre| {
        let given = given_rhythms(style.players, &style.drums);
        given.iter().any(|given| given.rhythm == rhythm)
    };
    let is_as_long = |style: &&'static Subgenre| stroke_lengths(style).contains(&bar.cell);
    bar.strokes.contains(&GuitarStroke::Stab.word())
        && !SUBGENRES.iter().filter(marks).any(is_as_long)
}

#[test]
fn a_guitars_rhythm_with_a_ready_made_bars_name_has_its_strokes() {
    let mut played_otherwise = BTreeSet::new();
    for rhythm in RHYTHMS.iter().filter(|rhythm| !rhythm.stroke_marks().is_empty()) {
        let Some(bar) = READY_BARS.iter().find(|bar| bar.shown == rhythm.text()) else { continue };
        assert_eq!(rhythm.stroke_marks(), marks_in_eighths(bar), "{}", rhythm.key);
        if has_uneven_accents(bar) || has_shorter_stabs(rhythm, bar) {
            played_otherwise.insert(bar.shown);
        }
    }
    assert_eq!(played_otherwise, BTreeSet::from(BARS_PLAYED_OTHERWISE));
}

#[test]
fn every_rhythm_a_subgenre_marks_is_a_way_of_its_row() {
    for given in marked_rhythms() {
        let rhythm = given.rhythm;
        assert!(RHYTHMS.contains(&rhythm), "{} is in the list", rhythm.key);
        assert_eq!(rhythm.of.row(), Some(given.row), "{}: its row", rhythm.key);
    }
}
