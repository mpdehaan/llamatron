// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window, by which a change is shown to change nothing a person sees: one made of the code in the
//! folder the helper runs in (every window test's descriptions and engine requests, and the tours' picture of every
//! stop), and two such records compared.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_ux::window::constants::{LIGHTS_ENTRY, PICTURES_VARIABLE, RECORD_VARIABLE};
use resvg::tiny_skia::Pixmap;

use crate::constants::records::{
    CARGO, DESCRIPTIONS, PICTURES, ROUNDED_BY, TESTS_LOG, TOURS, TOURS_LOG, UNNAMED, WINDOW_TESTS,
    WORKTREE, WORKTREES,
};
use crate::text::{
    MSG_RECORDED, MSG_RECORD_DESCRIPTIONS_DIFFER, MSG_RECORD_DESCRIPTIONS_SAME, MSG_RECORD_EMPTY,
    MSG_RECORD_FAILED, MSG_RECORD_LIGHTS_DIFFER, MSG_RECORD_ONLY_AFTER, MSG_RECORD_ONLY_BEFORE,
    MSG_RECORD_PICTURE_DIFFERS, MSG_RECORD_SIZES,
};
use crate::MISUSED;

/// A record of the code in the folder the helper runs in, into the folder named, which is made anew.
pub(crate) fn record_window(arguments: &[String]) -> ExitCode {
    let [folder] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let folder = Path::new(folder);
    match record(folder) {
        Ok(None) => {
            let tests = file_names(&folder.join(DESCRIPTIONS)).len();
            let pictures = pictures(&folder.join(PICTURES)).len();
            println!("{}", sizes(MSG_RECORDED, tests, pictures));
            ExitCode::SUCCESS
        }
        Ok(Some(log)) => {
            let file = [(fill::FILE, log.display().to_string().into())];
            eprintln!("{}", named(MSG_RECORD_FAILED, &file));
            ExitCode::FAILURE
        }
        Err(problem) => {
            eprintln!("{}: {problem}", folder.display());
            ExitCode::FAILURE
        }
    }
}

/// A record made into a folder, made anew so that no file of an older record stays in it: the log of the run of tests
/// that failed, none where both passed.
fn record(folder: &Path) -> std::io::Result<Option<PathBuf>> {
    let folder = std::path::absolute(folder)?;
    let _ = fs::remove_dir_all(&folder);
    for part in [DESCRIPTIONS, PICTURES] {
        fs::create_dir_all(folder.join(part))?;
    }
    let helper = std::env::current_exe()?;
    let runs = [
        (
            Path::new(CARGO),
            &WINDOW_TESTS[..],
            RECORD_VARIABLE,
            DESCRIPTIONS,
            TESTS_LOG,
        ),
        (&helper, &TOURS[..], PICTURES_VARIABLE, PICTURES, TOURS_LOG),
    ];
    for (program, arguments, variable, part, log) in runs {
        let log = folder.join(log);
        let mut command = Command::new(program);
        command.args(arguments).env(variable, folder.join(part));
        if !is_recorded(&mut command, &log)? {
            return Ok(Some(log));
        }
    }
    Ok(None)
}

/// Whether a run of the tests passed, everything it printed written to its log.
fn is_recorded(command: &mut Command, log: &Path) -> std::io::Result<bool> {
    let file = fs::File::create(log)?;
    let errors = file.try_clone()?;
    let status = command
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(errors))
        .status()?;
    Ok(status.success())
}

/// Two records held to each other: each test's descriptions and engine requests byte for byte, the lights apart,
/// since they follow playback in real time; each look's picture by its colors, two records of one commit differing in
/// the few pictures of something playing, which are looked at where they differ. It fails only where descriptions differ.
pub(crate) fn compare_records(arguments: &[String]) -> ExitCode {
    let [before, after] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let (before, after) = (Path::new(before), Path::new(after));
    if let Some(empty) = [before, after]
        .into_iter()
        .find(|record| is_empty_record(record))
    {
        let folder = [(fill::FILE, empty.display().to_string().into())];
        eprintln!("{}", named(MSG_RECORD_EMPTY, &folder));
        return ExitCode::FAILURE;
    }
    let mut is_same = true;
    let tests = file_names(&before.join(DESCRIPTIONS));
    let after_tests = file_names(&after.join(DESCRIPTIONS));
    for test in tests
        .union(&after_tests)
        .filter(|test| test.as_str() != UNNAMED)
    {
        let read = |record: &Path| fs::read_to_string(record.join(DESCRIPTIONS).join(test)).ok();
        let shown = match (read(before), read(after)) {
            (Some(old), Some(new)) if without_lights(&old) != without_lights(&new) => {
                MSG_RECORD_DESCRIPTIONS_DIFFER
            }
            (Some(old), Some(new)) if old != new => {
                println!(
                    "{}",
                    named(
                        MSG_RECORD_LIGHTS_DIFFER,
                        &[(fill::NAME, test.as_str().into())]
                    )
                );
                continue;
            }
            (Some(_), Some(_)) => continue,
            (Some(_), None) => MSG_RECORD_ONLY_BEFORE,
            (None, _) => MSG_RECORD_ONLY_AFTER,
        };
        println!("{}", named(shown, &[(fill::NAME, test.as_str().into())]));
        is_same = false;
    }
    let (old, new) = (
        pictures(&before.join(PICTURES)),
        pictures(&after.join(PICTURES)),
    );
    for picture in old.union(&new) {
        let read = |record: &Path| fs::read(record.join(PICTURES).join(picture)).ok();
        if !is_same_picture(read(before), read(after)) {
            let shown = picture.display().to_string();
            println!(
                "{}",
                named(MSG_RECORD_PICTURE_DIFFERS, &[(fill::NAME, shown.into())])
            );
        }
    }
    println!("{}", sizes(MSG_RECORD_SIZES, tests.len(), old.len()));
    if !is_same {
        return ExitCode::FAILURE;
    }
    println!("{MSG_RECORD_DESCRIPTIONS_SAME}");
    ExitCode::SUCCESS
}

/// Whether a folder lacks what a record holds: a test's descriptions, or a picture.
fn is_empty_record(record: &Path) -> bool {
    file_names(&record.join(DESCRIPTIONS)).is_empty() || pictures(&record.join(PICTURES)).is_empty()
}

/// Whether both records hold a picture and it shows the same in both: as large, no pixel's red, green, blue or opacity
/// further apart than the web engine's own rounding of a color.
fn is_same_picture(before: Option<Vec<u8>>, after: Option<Vec<u8>>) -> bool {
    let (Some(before), Some(after)) = (before, after) else {
        return false;
    };
    if before == after {
        return true;
    }
    let (Ok(before), Ok(after)) = (Pixmap::decode_png(&before), Pixmap::decode_png(&after)) else {
        return false;
    };
    let is_same_size = before.width() == after.width() && before.height() == after.height();
    let mut shades = before.data().iter().zip(after.data());
    is_same_size && shades.all(|(before, after)| before.abs_diff(*after) <= ROUNDED_BY)
}

/// A message filled with a record's counts of tests and of pictures.
fn sizes(template: &str, tests: usize, pictures: usize) -> String {
    named(
        template,
        &[(fill::COUNT, tests.into()), (fill::TOTAL, pictures.into())],
    )
}

/// A test's record without its lines of the lights, each worktree's name read as one word.
fn without_lights(record: &str) -> Vec<String> {
    record
        .lines()
        .filter(|line| !line.starts_with(LIGHTS_ENTRY))
        .map(without_worktree)
        .collect()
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

/// The names of the files in a folder; none where it cannot be read.
pub(crate) fn file_names(folder: &Path) -> BTreeSet<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return BTreeSet::new();
    };
    entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Every picture of a record, by its path inside the folder: one folder a tour, a picture a stop.
fn pictures(folder: &Path) -> BTreeSet<PathBuf> {
    file_names(folder)
        .into_iter()
        .flat_map(|tour| {
            file_names(&folder.join(&tour))
                .into_iter()
                .map(move |stop| Path::new(&tour).join(stop))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use resvg::tiny_skia::Color;

    use super::*;

    /// A glass's tint.
    const TINT: [u8; 3] = [162, 213, 200];
    const SIDE: u32 = 4;

    /// A picture of one color, as a record holds it.
    fn picture(side: u32, color: [u8; TINT.len()]) -> Option<Vec<u8>> {
        let [red, green, blue] = color;
        let mut pixels = Pixmap::new(side, side)?;
        pixels.fill(Color::from_rgba8(red, green, blue, u8::MAX));
        pixels.encode_png().ok()
    }

    #[test]
    fn two_folders_that_hold_no_record_do_not_compare_as_the_same() {
        let missing = "scratch/no record of the window".to_string();
        let code = compare_records(&[missing.clone(), missing]);
        assert_eq!(format!("{code:?}"), format!("{:?}", ExitCode::FAILURE));
    }

    #[test]
    fn a_picture_whose_colors_the_web_engine_rounds_otherwise_shows_the_same_and_any_other_differs()
    {
        let [red, green, blue] = TINT;
        let rounded = [red, green - ROUNDED_BY, blue - ROUNDED_BY];
        let darker = [red, green - ROUNDED_BY - 1, blue];
        assert!(is_same_picture(picture(SIDE, TINT), picture(SIDE, rounded)));
        for other in [picture(SIDE, darker), picture(SIDE + 1, TINT), None] {
            assert!(!is_same_picture(picture(SIDE, TINT), other));
        }
    }
}
