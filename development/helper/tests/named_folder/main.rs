// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's -C, by which a subcommand that records, compares or reads the code of a folder works in the folder
//! named as if started there, from any folder the shell is in, and in the shell's folder where none is named.

mod constants;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use self::constants::{
    AFTER, BEFORE, COMPARED, COMPARED_ELSEWHERE, COMPARE_WINDOW_RECORDS, DESCRIBED, DESCRIPTIONS,
    FAILED, FOLDER_OPTION, HELPER, MISSING, MISUSED, PICTURED, PICTURES, RECORDED,
    RECORDED_ELSEWHERE, RECORD_WINDOW, REFUSED, SHOW_SONG_CHANGES, SONGS_ELSEWHERE, STYLE,
    STYLE_RECORD, TESTS_FOLDER, TESTS_LOG, TEST_FILE, TOP, TOUR_PICTURE,
};

/// A folder of the scratch folder made anew for one test.
#[cfg(test)]
fn test_folder(name: &str) -> PathBuf {
    let folder = Path::new(TESTS_FOLDER).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the last run's folder is removed");
    }
    fs::create_dir_all(&folder).expect("the test's folder is made");
    folder.canonicalize().expect("the test's folder is there")
}

/// The helper run from a folder with its arguments.
#[cfg(test)]
fn run_helper(from: &Path, arguments: &[&str]) -> Output {
    Command::new(HELPER)
        .current_dir(from)
        .args(arguments)
        .output()
        .expect("the helper runs")
}

/// A record of the window written into a folder, as record-window leaves one.
#[cfg(test)]
fn write_record(record: &Path) {
    let descriptions = record.join(DESCRIPTIONS);
    let picture = record.join(PICTURES).join(TOUR_PICTURE);
    fs::create_dir_all(&descriptions).expect("the descriptions' folder is made");
    fs::create_dir_all(picture.parent().expect("a tour's folder"))
        .expect("the tour's folder is made");
    fs::write(descriptions.join(TEST_FILE), DESCRIBED).expect("the descriptions are written");
    fs::write(picture, PICTURED).expect("the picture is written");
}

#[test]
fn compare_window_records_reads_records_named_from_the_folder_c_names_or_from_the_shells_folder() {
    let records = test_folder(COMPARED);
    let elsewhere = test_folder(COMPARED_ELSEWHERE);
    for record in [BEFORE, AFTER] {
        write_record(&records.join(record));
    }
    let named = records.display().to_string();
    let compared = run_helper(
        &elsewhere,
        &[FOLDER_OPTION, &named, COMPARE_WINDOW_RECORDS, BEFORE, AFTER],
    );
    assert!(compared.status.success(), "{compared:?}");
    let in_the_shells_folder = run_helper(&records, &[COMPARE_WINDOW_RECORDS, BEFORE, AFTER]);
    assert!(
        in_the_shells_folder.status.success(),
        "{in_the_shells_folder:?}"
    );
    let not_named = run_helper(&elsewhere, &[COMPARE_WINDOW_RECORDS, BEFORE, AFTER]);
    assert_eq!(not_named.status.code(), Some(FAILED), "{not_named:?}");
}

#[test]
fn record_window_runs_the_tests_of_the_folder_c_names_and_writes_a_record_named_from_it() {
    let code = test_folder(RECORDED);
    let elsewhere = test_folder(RECORDED_ELSEWHERE);
    let named = code.display().to_string();
    let recorded = run_helper(&elsewhere, &[FOLDER_OPTION, &named, RECORD_WINDOW, AFTER]);
    // The folder named contains no workspace, so its tests fail to build and the log of their run says why.
    assert_eq!(recorded.status.code(), Some(FAILED), "{recorded:?}");
    let log = fs::read_to_string(code.join(AFTER).join(TESTS_LOG))
        .expect("the record's log is in the folder named");
    assert!(!log.is_empty());
    assert!(!elsewhere.join(AFTER).exists());
}

#[test]
fn show_song_changes_reads_the_records_of_the_repository_c_names() {
    let elsewhere = test_folder(SONGS_ELSEWHERE);
    let top = Path::new(TOP)
        .canonicalize()
        .expect("the top folder is there");
    let named = top.display().to_string();
    let shown = run_helper(
        &elsewhere,
        &[FOLDER_OPTION, &named, SHOW_SONG_CHANGES, STYLE],
    );
    assert!(shown.status.success(), "{shown:?}");
    assert!(String::from_utf8_lossy(&shown.stdout).contains(STYLE));
    let not_named = run_helper(&elsewhere, &[SHOW_SONG_CHANGES, STYLE]);
    assert_eq!(not_named.status.code(), Some(FAILED));
    assert!(String::from_utf8_lossy(&not_named.stderr).contains(STYLE_RECORD));
}

#[test]
fn a_folder_c_cannot_enter_and_a_c_with_no_folder_are_refused_naming_what_is_wrong() {
    let elsewhere = test_folder(REFUSED);
    let missing = elsewhere.join(MISSING).display().to_string();
    let refused = run_helper(
        &elsewhere,
        &[
            FOLDER_OPTION,
            &missing,
            COMPARE_WINDOW_RECORDS,
            BEFORE,
            AFTER,
        ],
    );
    assert_eq!(refused.status.code(), Some(MISUSED));
    assert!(String::from_utf8_lossy(&refused.stderr).contains(&missing));
    let no_folder = run_helper(&elsewhere, &[FOLDER_OPTION]);
    assert_eq!(no_folder.status.code(), Some(MISUSED));
    assert!(String::from_utf8_lossy(&no_folder.stderr).contains(FOLDER_OPTION));
}
