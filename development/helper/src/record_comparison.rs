// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Two records of the window compared: which tests' descriptions and engine requests differ and at which values, and
//! which pictures of the tours' stops differ and where on them.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_ux::window::constants::{MOVING_PICTURE_END, PART_PICTURE_ENTRY};
use resvg::tiny_skia::Pixmap;
use serde_json::Value;

use crate::constants::records::{
    DESCRIPTION_END, NOTHING, ROUNDED_BY, SHOWN_LENGTH, UNNAMED, WORKTREE, WORKTREES,
};
use crate::records::{file_names, pictures};
use crate::text::{
    MSG_PICTURE_OF_ANOTHER_SIZE, MSG_PICTURE_ONLY_AFTER, MSG_PICTURE_ONLY_BEFORE,
    MSG_PICTURE_PIXELS, MSG_RECORD_DESCRIPTIONS_DIFFER, MSG_RECORD_EMPTY,
    MSG_RECORD_MOMENTS_DIFFER, MSG_RECORD_ONLY_AFTER, MSG_RECORD_ONLY_BEFORE,
    MSG_RECORD_PICTURES_COMPARED, MSG_RECORD_PICTURE_DIFFERS, MSG_RECORD_PLACE, MSG_RECORD_PLACES,
};

/// The bytes of a picture's pixel.
const PIXEL_BYTES: usize = 4;

/// A value before and after, as text.
#[derive(Clone, Debug, PartialEq)]
struct ChangedValue {
    before: String,
    after: String,
}

/// The values that differ, by the path of each in its entry, the numbers of a list's items left out: the first pair at
/// each path.
type ChangedValues = BTreeMap<String, ChangedValue>;

/// What two records of one test differ in: one of them is missing; something that only one of them shows or asks for, at
/// which values; or only when and how often the same was shown, as where something played.
#[derive(Debug, PartialEq)]
enum TestDifference {
    OnlyBefore,
    OnlyAfter,
    Values(ChangedValues),
    Moments,
}

/// Compares what the tests described and asked for in two folders, and prints what differs: whether every test shows
/// and asks for the same, which a folder with no test's descriptions never does.
pub(crate) fn compare_descriptions(before: &Path, after: &Path) -> bool {
    let [older, newer] = [before, after].map(file_names);
    if older.is_empty() || newer.is_empty() {
        println!("{MSG_RECORD_EMPTY}");
        return false;
    }
    let mut tests = older;
    tests.extend(newer);
    tests.remove(UNNAMED);
    let tests: Vec<String> = tests.into_iter().collect();
    let differences = map_on_threads(&tests, |test| {
        let read = |record: &Path| fs::read_to_string(record.join(test)).ok();
        test_difference(read(before).as_deref(), read(after).as_deref())
    });
    print_test_differences(&tests, &differences)
}

/// Prints each test that differs, those that show the same at other moments on one line, and each path that differs with
/// how many tests differ there and the first of them; whether every test shows and asks for the same.
fn print_test_differences(tests: &[String], differences: &[Option<TestDifference>]) -> bool {
    let mut places: BTreeMap<&str, Vec<(&str, &ChangedValue)>> = BTreeMap::new();
    let (mut is_same, mut at_other_moments) = (true, Vec::new());
    for (test, difference) in tests.iter().zip(differences) {
        let message = match difference {
            None => continue,
            Some(TestDifference::Moments) => {
                at_other_moments.push(test.trim_end_matches(DESCRIPTION_END));
                continue;
            }
            Some(TestDifference::OnlyBefore) => MSG_RECORD_ONLY_BEFORE,
            Some(TestDifference::OnlyAfter) => MSG_RECORD_ONLY_AFTER,
            Some(TestDifference::Values(values)) => {
                for (path, value) in values {
                    places.entry(path).or_default().push((test, value));
                }
                MSG_RECORD_DESCRIPTIONS_DIFFER
            }
        };
        is_same = false;
        println!("{}", named(message, &[(fill::NAME, test.as_str().into())]));
    }
    if !at_other_moments.is_empty() {
        let words = [
            (fill::COUNT, at_other_moments.len().into()),
            (fill::NAME, at_other_moments.join(", ").into()),
        ];
        println!("{}", named(MSG_RECORD_MOMENTS_DIFFER, &words));
    }
    print_places(places);
    is_same
}

/// Prints each path that differs, the one that the most tests differ at first.
fn print_places(places: BTreeMap<&str, Vec<(&str, &ChangedValue)>>) {
    if places.is_empty() {
        return;
    }
    println!("{MSG_RECORD_PLACES}");
    let mut places: Vec<_> = places.into_iter().collect();
    places.sort_by_key(|(_, tests)| std::cmp::Reverse(tests.len()));
    for (path, tests) in places {
        let (first, value) = tests[0];
        let words = [
            (fill::COUNT, tests.len().into()),
            (fill::PATH, path.into()),
            (fill::NAME, first.into()),
            (fill::BEFORE, value.before.as_str().into()),
            (fill::AFTER, value.after.as_str().into()),
        ];
        println!("{}", named(MSG_RECORD_PLACE, &words));
    }
}

/// What the two records of a test differ in; none where they are the same.
fn test_difference(before: Option<&str>, after: Option<&str>) -> Option<TestDifference> {
    let (mut before, mut after) = match (before, after) {
        (Some(before), Some(after)) if before == after => return None,
        (Some(before), Some(after)) => (TestEntries::read(before), TestEntries::read(after)),
        (Some(_), None) => return Some(TestDifference::OnlyBefore),
        (None, _) => return Some(TestDifference::OnlyAfter),
    };
    let names = first_names(&before, &after);
    for (_, text) in before.shown.iter_mut().chain(&mut after.shown) {
        if let Some(first) = names.get(text) {
            text.clone_from(first);
        }
    }
    let mut values = ChangedValues::new();
    compare_shown(&before.shown, &after.shown, &mut values);
    for (name, picture) in &before.part_pictures {
        let other = after.part_pictures.get(name);
        if let Some(other) = other.filter(|other| *other != picture) {
            compare_texts(
                &format!("{PART_PICTURE_ENTRY}.{}", part_of(name)),
                (picture, other),
                &mut values,
            );
        }
    }
    if !values.is_empty() {
        return Some(TestDifference::Values(values));
    }
    (before.shown != after.shown).then_some(TestDifference::Moments)
}

/// One thing that a test showed or asked for: a region of a description or another part of an entry, by its path from
/// the word that the entry starts with, and its text.
type Shown = (String, String);

/// The entries of one test's record: what the window showed and asked for, in order, with each worktree's name read as
/// one word; and the pictures of the sounds' parts, by the names of what they are made from.
#[derive(Default)]
struct TestEntries<'a> {
    shown: Vec<Shown>,
    part_pictures: BTreeMap<&'a str, &'a str>,
}

impl TestEntries<'_> {
    fn read(record: &str) -> TestEntries<'_> {
        let mut entries = TestEntries::default();
        for line in record.lines() {
            match line.split_once(' ') {
                Some((PART_PICTURE_ENTRY, picture)) => {
                    entries.part_pictures.extend(picture.split_once(' '));
                }
                Some((word, text)) => entries
                    .shown
                    .extend(parts_of(word, &without_worktree(text))),
                None => entries.shown.push((line.to_string(), String::new())),
            }
        }
        entries
    }
}

/// The parts of an entry: each value of a JSON object that is there, each item of a JSON list, or the entry whole where
/// it is anything else.
fn parts_of(word: &str, text: &str) -> Vec<Shown> {
    match serde_json::from_str(text) {
        Ok(Value::Object(parts)) => {
            let parts = parts.into_iter().filter(|(_, part)| !part.is_null());
            let shown = parts.map(|(key, part)| (format!("{word}.{key}"), part.to_string()));
            shown.collect()
        }
        Ok(Value::Array(items)) => {
            let shown = items
                .iter()
                .map(|item| (word.to_string(), item.to_string()));
            shown.collect()
        }
        _ => vec![(word.to_string(), text.to_string())],
    }
}

/// The part that a picture is of, by the picture's name.
fn part_of(name: &str) -> &str {
    name.split('.').next().unwrap_or_default()
}

/// The names of the pictures of two records, as an entry lists them, each with the first name that the same picture of
/// the same part goes by: a name is made from all of the part's data, what no picture shows included.
fn first_names(before: &TestEntries<'_>, after: &TestEntries<'_>) -> BTreeMap<String, String> {
    let mut firsts: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut names = BTreeMap::new();
    for (name, picture) in before.part_pictures.iter().chain(&after.part_pictures) {
        let first = firsts.entry((part_of(name), picture)).or_insert(name);
        let listed = |name: &str| Value::from(name).to_string();
        names.entry(listed(name)).or_insert_with(|| listed(first));
    }
    names
}

/// The values at which two tests differ by what only one of them shows: at each path, the first thing that only the one
/// shows beside the first that only the other does, and so on. A thing that both show at some moment is no difference.
fn compare_shown(before: &[Shown], after: &[Shown], found: &mut ChangedValues) {
    let only = [only_in(before, after), only_in(after, before)];
    let paths: BTreeSet<&str> = only.iter().flat_map(BTreeMap::keys).copied().collect();
    for path in paths {
        let [before, after] =
            [0, 1].map(|record| only[record].get(path).map_or(&[NOTHING][..], Vec::as_slice));
        for (before, after) in before.iter().zip(after) {
            compare_texts(path, (before, after), found);
        }
    }
}

/// The texts that are in one test and not in the other, each once and in order, by their paths.
fn only_in<'a>(one: &'a [Shown], other: &[Shown]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut passed_over: HashSet<&Shown> = other.iter().collect();
    let mut only: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for shown in one.iter().filter(|shown| passed_over.insert(shown)) {
        only.entry(&shown.0).or_default().push(&shown.1);
    }
    only
}

/// The values at which two texts differ that are JSON, or the texts themselves where they are not or read as the same.
fn compare_texts(path: &str, (before, after): (&str, &str), found: &mut ChangedValues) {
    let read = [before, after].map(serde_json::from_str::<Value>);
    match read {
        [Ok(one), Ok(other)] if one != other => compare_values(path, (&one, &other), found),
        _ => insert_values(path, (before, after), found),
    }
}

/// Each value inside two JSON values that differs, by its path; a value that one alone has differs from null.
fn compare_values(path: &str, (before, after): (&Value, &Value), found: &mut ChangedValues) {
    match (before, after) {
        _ if before == after => {}
        (Value::Object(before), Value::Object(after)) => {
            let only_after = after.keys().filter(|key| !before.contains_key(*key));
            for key in before.keys().chain(only_after) {
                let values = [before, after].map(|object| object.get(key).unwrap_or(&Value::Null));
                compare_values(&format!("{path}.{key}"), (values[0], values[1]), found);
            }
        }
        (Value::Array(before), Value::Array(after)) if before.len() == after.len() => {
            for pair in before.iter().zip(after) {
                compare_values(&format!("{path}[]"), pair, found);
            }
        }
        _ => insert_values(path, (&before.to_string(), &after.to_string()), found),
    }
}

/// Two values at a path, where none is there yet, each cut to what a line has room for.
fn insert_values(path: &str, (before, after): (&str, &str), found: &mut ChangedValues) {
    let [before, after] = [before, after].map(|text| text.chars().take(SHOWN_LENGTH).collect());
    found
        .entry(path.to_string())
        .or_insert(ChangedValue { before, after });
}

/// A line with the name of each worktree it names read as one word.
fn without_worktree(line: &str) -> String {
    let mut parts = line.split(WORKTREES);
    let mut read = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let name_end = part.find('/').unwrap_or(part.len());
        read.push_str(WORKTREE);
        read.push_str(&part[name_end..]);
    }
    read
}

/// Prints each picture of the tours' stops that differs between main's folder and another, with where it does, and how
/// many differ, those of something that moved in either only by their number.
pub(crate) fn compare_pictures((before, commit): (&Path, &str), after: &Path) {
    let (old, new) = (pictures(before), pictures(after));
    let every: Vec<_> = old.union(&new).collect();
    let differences = map_on_threads(&every, |picture| {
        let read = |record: &Path| fs::read(record.join(picture)).ok();
        picture_difference(read(before), read(after))
    });
    let looks: BTreeSet<_> = every.iter().map(|picture| look_of(picture)).collect();
    let moving = every.iter().filter(|picture| is_moving(picture));
    let moving: BTreeSet<_> = moving.map(|picture| look_of(picture)).collect();
    let (mut still_differing, mut moving_differing) = (BTreeSet::new(), BTreeSet::new());
    for (picture, difference) in every.iter().zip(&differences) {
        let Some(difference) = difference else {
            continue;
        };
        let look = look_of(picture);
        if moving.contains(&look) {
            moving_differing.insert(look);
            continue;
        }
        still_differing.insert(look);
        let words = [
            (fill::NAME, picture.display().to_string().into()),
            (fill::TEXT, difference.as_str().into()),
        ];
        println!("{}", named(MSG_RECORD_PICTURE_DIFFERS, &words));
    }
    let words = [
        (fill::COUNT, still_differing.len().into()),
        (fill::TOTAL, looks.len().into()),
        (fill::NAME, commit.into()),
        (fill::MORE, moving_differing.len().into()),
    ];
    println!("{}", named(MSG_RECORD_PICTURES_COMPARED, &words));
}

/// What a picture shows, by its path without the endings that say whether it moves.
fn look_of(picture: &Path) -> PathBuf {
    picture.with_extension("").with_extension("")
}

/// Whether what a picture shows moved when it was taken.
fn is_moving(picture: &Path) -> bool {
    picture.to_string_lossy().ends_with(MOVING_PICTURE_END)
}

/// How a picture differs between two records; none where it shows the same in both: as large, no pixel's red, green,
/// blue or opacity further apart than the web engine's own rounding of a color.
fn picture_difference(before: Option<Vec<u8>>, after: Option<Vec<u8>>) -> Option<String> {
    let (before, after) = match (before, after) {
        (Some(before), Some(after)) if before == after => return None,
        (Some(before), Some(after)) => (before, after),
        (_, None) => return Some(MSG_PICTURE_ONLY_BEFORE.to_string()),
        (None, _) => return Some(MSG_PICTURE_ONLY_AFTER.to_string()),
    };
    let (Ok(before), Ok(after)) = (Pixmap::decode_png(&before), Pixmap::decode_png(&after)) else {
        return Some(MSG_PICTURE_OF_ANOTHER_SIZE.to_string());
    };
    if (before.width(), before.height()) != (after.width(), after.height()) {
        return Some(MSG_PICTURE_OF_ANOTHER_SIZE.to_string());
    }
    let pixels = [&before, &after].map(|picture| picture.data().as_chunks::<PIXEL_BYTES>().0);
    let [before_pixels, after_pixels] = pixels;
    let width = before.width() as usize;
    let mut differing = DifferingPixels::default();
    for (place, (one, other)) in before_pixels.iter().zip(after_pixels).enumerate() {
        let shades = one.iter().zip(other);
        let most = shades.map(|(one, other)| one.abs_diff(*other)).max();
        if let Some(most) = most.filter(|most| *most > ROUNDED_BY) {
            differing.add((place % width, place / width), most);
        }
    }
    differing.to_text()
}

/// The pixels at which two pictures differ: how many, the most that a color does, and the box that they are in.
#[derive(Default)]
struct DifferingPixels {
    count: usize,
    most: u8,
    first: Option<(usize, usize)>,
    last: (usize, usize),
}

impl DifferingPixels {
    fn add(&mut self, (across, down): (usize, usize), most: u8) {
        self.count += 1;
        self.most = self.most.max(most);
        let (left, top) = self.first.unwrap_or((across, down));
        self.first = Some((left.min(across), top.min(down)));
        self.last = (self.last.0.max(across), self.last.1.max(down));
    }

    fn to_text(&self) -> Option<String> {
        let (left, top) = self.first?;
        let words = [
            (fill::COUNT, self.count.into()),
            (fill::LEFT, left.into()),
            (fill::LAST, self.last.0.into()),
            (fill::START, top.into()),
            (fill::END, self.last.1.into()),
            (fill::MOST, usize::from(self.most).into()),
        ];
        Some(named(MSG_PICTURE_PIXELS, &words))
    }
}

#[cfg(test)]
mod tests {
    use resvg::tiny_skia::Color;

    use super::*;

    /// A glass's tint.
    const TINT: [u8; 3] = [162, 213, 200];
    const SIDE: u32 = 4;

    /// A picture of one color, as a record contains it.
    fn picture(side: u32, color: [u8; TINT.len()]) -> Option<Vec<u8>> {
        let [red, green, blue] = color;
        let mut pixels = Pixmap::new(side, side)?;
        pixels.fill(Color::from_rgba8(red, green, blue, u8::MAX));
        pixels.encode_png().ok()
    }

    /// The difference of two tests' records.
    fn difference(before: &str, after: &str) -> Option<TestDifference> {
        test_difference(Some(before), Some(after))
    }

    /// What two values that differ at one path come to.
    fn values_at(path: &str, before: &str, after: &str) -> Option<TestDifference> {
        let mut values = ChangedValues::new();
        insert_values(path, (before, after), &mut values);
        Some(TestDifference::Values(values))
    }

    #[test]
    fn two_folders_with_no_record_do_not_compare_as_the_same() {
        let missing = Path::new("scratch/tests/no record of the window");
        assert!(!compare_descriptions(missing, missing));
    }

    #[test]
    fn a_picture_that_arrives_at_another_moment_is_the_same_and_one_that_shows_another_curve_differs(
    ) {
        let (described, asked) = ("described {\"page\":1}", "asked []");
        let picture = "part_picture filter.1a [{\"is_curved\":true}]";
        let early = [described, picture, asked].join("\n");
        let late = [described, asked, picture].join("\n");
        let never = [described, asked].join("\n");
        assert_eq!(difference(&early, &late), None);
        assert_eq!(difference(&early, &never), None);
        let (curved, flat) = ("true", "false");
        let found = difference(&early, &late.replace(curved, flat));
        let shown = values_at("part_picture.filter[].is_curved", curved, flat);
        assert_eq!(found, shown);
    }

    #[test]
    fn a_value_that_differs_is_named_by_its_path_in_the_description() {
        let before = "described {\"page\":{\"tabs\":[{\"label\":\"Amp\"},{\"label\":\"FX\"}]}}";
        let after = before.replace("FX", "Effects");
        let found = difference(before, &after);
        assert_eq!(
            found,
            values_at("described.page.tabs[].label", "\"FX\"", "\"Effects\"")
        );
    }

    #[test]
    fn a_picture_whose_colors_the_web_engine_rounds_otherwise_shows_the_same_and_any_other_says_where_it_differs(
    ) {
        let [red, green, blue] = TINT;
        let rounded = [red, green - ROUNDED_BY, blue - ROUNDED_BY];
        let darker = [red, green - ROUNDED_BY - 1, blue];
        let same = picture_difference(picture(SIDE, TINT), picture(SIDE, rounded));
        assert_eq!(same, None);
        for (other, said) in [
            (
                picture(SIDE, darker),
                "16 pixels, from 0 to 3 across and 0 to 3 down, by 3 at most",
            ),
            (picture(SIDE + 1, TINT), MSG_PICTURE_OF_ANOTHER_SIZE),
            (None, MSG_PICTURE_ONLY_BEFORE),
        ] {
            let found = picture_difference(picture(SIDE, TINT), other);
            assert_eq!(found.as_deref(), Some(said));
        }
    }
}
