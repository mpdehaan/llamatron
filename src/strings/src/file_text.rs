// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The facts of a file as the program shows them: its size, the date and time it was changed, and how many files of
//! other kinds a folder contains.

use std::time::SystemTime;

use chrono::{DateTime, Local};

use crate::shown::listed;
use crate::template::named;
use crate::text::{files, fill};

/// How many of one unit of size make one of the next: bytes a kilobyte, and so on.
const UNITS_IN_THE_NEXT: u64 = 1024;

/// A file's size in the largest unit it has one of, rounded up: "212 K", "41 M".
pub fn size(bytes: u64) -> String {
    let mut number = bytes.div_ceil(UNITS_IN_THE_NEXT);
    let [mut shown, larger @ ..] = files::MSG_FILE_SIZES;
    for unit in larger {
        if number < UNITS_IN_THE_NEXT {
            break;
        }
        number = number.div_ceil(UNITS_IN_THE_NEXT);
        shown = unit;
    }
    named(shown, &[(fill::NUMBER, number.to_string().into())])
}

/// The date and time a file was changed, by the computer's own clock: "2026-12-28 14:02".
pub fn changed_at(time: SystemTime) -> String {
    DateTime::<Local>::from(time).format(files::MSG_FILE_TIME).to_string()
}

/// The endings of a kind of file's names: ".mid, .midi".
fn endings(extensions: &[&str]) -> String {
    let ending = |name: &&str| named(files::MSG_FILE_ENDING, &[(fill::NAME, (*name).into())]);
    listed(&extensions.iter().map(ending).collect::<Vec<_>>())
}

/// How many files a folder contains that are not of a kind, by the kind's name and the endings of its files' names;
/// empty for none.
pub fn files_not_shown(count: usize, kind: &str, extensions: &[&str]) -> String {
    let words = match count {
        0 => return String::new(),
        1 => files::MSG_FILES_NOT_SHOWN[0],
        _ => files::MSG_FILES_NOT_SHOWN[1],
    };
    let fields = [
        (fill::COUNT, count.into()),
        (fill::KIND, kind.into()),
        (fill::ENDINGS, endings(extensions).into()),
    ];
    named(words, &fields)
}
