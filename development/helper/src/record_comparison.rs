// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Two records of the window compared: which tests' descriptions and engine requests differ and at which values, and
//! which pictures of the tours' stops differ and where on them.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::command_line::MISUSED;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_ux::window::constants::{LIGHTS_ENTRY, PART_PICTURE_ENTRY};
use resvg::tiny_skia::Pixmap;
use serde_json::Value;

use crate::constants::records::{
    DESCRIPTIONS, ENTRIES, PICTURES, ROUNDED_BY, SHOWN_LENGTH, UNNAMED, WORKTREE, WORKTREES,
};
use crate::record_folders::RecordFolders;
use crate::records::{file_names, pictures, sizes};
use crate::test_times::exit_code;
use crate::text::{
    ERR_NO_RECORD_OF_BRANCH, ERR_NO_RECORD_OF_MAIN, MSG_PICTURE_OF_ANOTHER_SIZE,
    MSG_PICTURE_ONLY_AFTER, MSG_PICTURE_ONLY_BEFORE, MSG_PICTURE_PIXELS, MSG_RECORDS_COMPARED,
    MSG_RECORD_DESCRIPTIONS_DIFFER, MSG_RECORD_DESCRIPTIONS_SAME, MSG_RECORD_EMPTY,
    MSG_RECORD_LIGHTS_DIFFER, MSG_RECORD_ONLY_AFTER, MSG_RECORD_ONLY_BEFORE,
    MSG_RECORD_PICTURE_DIFFERS, MSG_RECORD_PICTURE_TIMES, MSG_RECORD_PLACE, MSG_RECORD_PLACES,
    MSG_RECORD_SIZES,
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

/// What two records of one test differ in: what is shown or asked for, at which values; the lights alone, which follow
/// playback in real time; or only when the pictures of a sound's parts arrived, which a thread draws.
#[derive(Debug, PartialEq)]
enum TestDifference {
    OnlyBefore,
    OnlyAfter,
    Values(ChangedValues),
    Lights,
    PictureTimes,
}

/// Compares the record of main with that of the branch.
pub(crate) fn compare_window_records(arguments: &[String]) -> ExitCode {
    if !arguments.is_empty() {
        return ExitCode::from(MISUSED);
    }
    let folders = RecordFolders::of_this_build();
    let main = folders.of_main().ok_or(ERR_NO_RECORD_OF_MAIN);
    let branch = folders.of_branch().ok_or(ERR_NO_RECORD_OF_BRANCH);
    let compared = main.and_then(|main| Ok(compare_records(&main, &branch?)));
    exit_code(compared.map_err(str::to_string))
}

/// Compares two records and prints what differs. It fails only where descriptions or requests differ.
fn compare_records(before: &Path, after: &Path) -> ExitCode {
    let [older, newer] = [before, after].map(|record| record.display().to_string());
    let folders = [(fill::BEFORE, older.into()), (fill::AFTER, newer.into())];
    println!("{}", named(MSG_RECORDS_COMPARED, &folders));
    if let Some(empty) = [before, after]
        .into_iter()
        .find(|record| is_empty_record(record))
    {
        let folder = [(fill::FILE, empty.display().to_string().into())];
        eprintln!("{}", named(MSG_RECORD_EMPTY, &folder));
        return ExitCode::FAILURE;
    }
    let mut tests = file_names(&before.join(DESCRIPTIONS));
    let count = tests.len();
    tests.extend(file_names(&after.join(DESCRIPTIONS)));
    tests.remove(UNNAMED);
    let tests: Vec<String> = tests.into_iter().collect();
    let differences = map_on_threads(&tests, |test| {
        let read = |record: &Path| fs::read_to_string(record.join(DESCRIPTIONS).join(test)).ok();
        test_difference(read(before).as_deref(), read(after).as_deref())
    });
    let is_same = print_test_differences(&tests, &differences);
    let picture_count = print_picture_differences(before, after);
    println!("{}", sizes(MSG_RECORD_SIZES, count, picture_count));
    if !is_same {
        return ExitCode::FAILURE;
    }
    println!("{MSG_RECORD_DESCRIPTIONS_SAME}");
    ExitCode::SUCCESS
}

/// Whether a folder lacks what a record contains: a test's descriptions, or a picture.
fn is_empty_record(record: &Path) -> bool {
    file_names(&record.join(DESCRIPTIONS)).is_empty() || pictures(&record.join(PICTURES)).is_empty()
}

/// Prints each test that differs, how many differ only in when a picture arrived, and each path that differs with how
/// many tests differ there and the first of them; whether every test shows and asks for the same.
fn print_test_differences(tests: &[String], differences: &[Option<TestDifference>]) -> bool {
    let mut places: BTreeMap<&str, Vec<(&str, &ChangedValue)>> = BTreeMap::new();
    let (mut is_same, mut picture_times) = (true, 0);
    for (test, difference) in tests.iter().zip(differences) {
        let message = match difference {
            None => continue,
            Some(TestDifference::PictureTimes) => {
                picture_times += 1;
                continue;
            }
            Some(TestDifference::Lights) => MSG_RECORD_LIGHTS_DIFFER,
            Some(TestDifference::OnlyBefore) => MSG_RECORD_ONLY_BEFORE,
            Some(TestDifference::OnlyAfter) => MSG_RECORD_ONLY_AFTER,
            Some(TestDifference::Values(values)) => {
                for (path, value) in values {
                    places.entry(path).or_default().push((test, value));
                }
                MSG_RECORD_DESCRIPTIONS_DIFFER
            }
        };
        is_same &= message == MSG_RECORD_LIGHTS_DIFFER;
        println!("{}", named(message, &[(fill::NAME, test.as_str().into())]));
    }
    let left_out = [(fill::COUNT, picture_times.into())];
    println!("{}", named(MSG_RECORD_PICTURE_TIMES, &left_out));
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
    let (before, after) = match (before, after) {
        (Some(before), Some(after)) if before == after => return None,
        (Some(before), Some(after)) => (TestEntries::read(before), TestEntries::read(after)),
        (Some(_), None) => return Some(TestDifference::OnlyBefore),
        (None, _) => return Some(TestDifference::OnlyAfter),
    };
    let mut values = ChangedValues::new();
    compare_entries(&before.shown, &after.shown, &mut values);
    for (name, picture) in &before.part_pictures {
        let other = after.part_pictures.get(name);
        if let Some(other) = other.filter(|other| *other != picture) {
            let part = name.split('.').next().unwrap_or_default();
            compare_texts(
                &format!("{PART_PICTURE_ENTRY}.{part}"),
                (picture, other),
                &mut values,
            );
        }
    }
    Some(if !values.is_empty() {
        TestDifference::Values(values)
    } else if before.lights != after.lights {
        TestDifference::Lights
    } else {
        TestDifference::PictureTimes
    })
}

/// The entries of one test's record: what the window showed and asked for, in order, with each worktree's name read as
/// one word; its lights; and the pictures of the sounds' parts, by the names of what they are made from.
#[derive(Default)]
struct TestEntries<'a> {
    shown: Vec<String>,
    lights: Vec<&'a str>,
    part_pictures: BTreeMap<&'a str, &'a str>,
}

impl TestEntries<'_> {
    fn read(record: &str) -> TestEntries<'_> {
        let mut entries = TestEntries::default();
        for line in record.lines() {
            match line.split_once(' ') {
                Some((LIGHTS_ENTRY, lights)) => entries.lights.push(lights),
                Some((PART_PICTURE_ENTRY, picture)) => {
                    entries.part_pictures.extend(picture.split_once(' '));
                }
                _ => entries.shown.push(without_worktree(line)),
            }
        }
        entries
    }
}

/// The values at which two tests' entries differ. Where one test has more entries than the other, only the first pair
/// that differs is read, since those after it are not of the same moment.
fn compare_entries(before: &[String], after: &[String], found: &mut ChangedValues) {
    let pairs = before.iter().zip(after);
    let mut differing = pairs.filter(|(before, after)| before != after);
    if before.len() != after.len() {
        let [before, after] = [before, after].map(|entries| entries.len().to_string());
        found.insert(ENTRIES.to_string(), ChangedValue { before, after });
        if let Some(pair) = differing.next() {
            compare_entry(pair, found);
        }
        return;
    }
    differing.for_each(|pair| compare_entry(pair, found));
}

/// The values at which one entry differs from another, under the word that the entry starts with.
fn compare_entry((before, after): (&String, &String), found: &mut ChangedValues) {
    match (before.split_once(' '), after.split_once(' ')) {
        (Some((word, before)), Some((other, after))) if word == other => {
            compare_texts(word, (before, after), found);
        }
        _ => insert_values(ENTRIES, (before, after), found),
    }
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

/// Prints each picture of the tours' stops that differs, with where it does; how many the first record contains. Two
/// records of one commit differ in the few pictures of something playing.
fn print_picture_differences(before: &Path, after: &Path) -> usize {
    let (old, new) = (
        pictures(&before.join(PICTURES)),
        pictures(&after.join(PICTURES)),
    );
    let every: Vec<_> = old.union(&new).collect();
    let differences = map_on_threads(&every, |picture| {
        let read = |record: &Path| fs::read(record.join(PICTURES).join(picture)).ok();
        picture_difference(read(before), read(after))
    });
    for (picture, difference) in every.iter().zip(differences) {
        if let Some(difference) = difference {
            let words = [
                (fill::NAME, picture.display().to_string().into()),
                (fill::TEXT, difference.into()),
            ];
            println!("{}", named(MSG_RECORD_PICTURE_DIFFERS, &words));
        }
    }
    old.len()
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
        let missing = Path::new("scratch/no record of the window");
        let code = compare_records(missing, missing);
        assert_eq!(format!("{code:?}"), format!("{:?}", ExitCode::FAILURE));
    }

    #[test]
    fn a_picture_that_arrives_at_another_moment_differs_only_in_when_and_one_that_shows_another_curve_in_what(
    ) {
        let (described, asked) = ("described {\"page\":1}", "asked []");
        let picture = "part_picture filter.1a [{\"is_curved\":true}]";
        let early = [described, picture, asked].join("\n");
        let late = [described, asked, picture].join("\n");
        let never = [described, asked].join("\n");
        assert_eq!(
            difference(&early, &late),
            Some(TestDifference::PictureTimes)
        );
        assert_eq!(
            difference(&early, &never),
            Some(TestDifference::PictureTimes)
        );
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
                "16 pixels, from 0 to 3 across and 0 to 3 down, by 2 at most",
            ),
            (picture(SIDE + 1, TINT), MSG_PICTURE_OF_ANOTHER_SIZE),
            (None, MSG_PICTURE_ONLY_BEFORE),
        ] {
            let found = picture_difference(picture(SIDE, TINT), other);
            assert_eq!(found.as_deref(), Some(said));
        }
    }
}
