// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What About says, for every front end: the program's version and when it was built, where to read more of it, and its
//! license and copyright.

use llamatron_strings::named;
use llamatron_strings::text::{about, fill};

use crate::file::version::{BUILD_DATE, BUILD_TIME, PROGRAM_VERSION};

/// The dash between a date's year, month and day.
const DATE_SEPARATOR: char = '-';

/// About's lines, from the version to the copyright, a blank line before the license.
pub fn about_lines() -> Vec<String> {
    let version = named(
        about::MSG_ABOUT_VERSION,
        &[
            (fill::VERSION, PROGRAM_VERSION.into()),
            (fill::DATE, BUILD_DATE.into()),
            (fill::TIME, BUILD_TIME.into()),
        ],
    );
    let year = BUILD_DATE.split(DATE_SEPARATOR).next().unwrap_or_default();
    vec![
        version,
        about::MSG_ABOUT_WEB.to_string(),
        about::MSG_ABOUT_BLOG.to_string(),
        named(about::MSG_ABOUT_MORE, &[(fill::SITE, about::MSG_SITE.into())]),
        String::new(),
        about::MSG_ABOUT_LICENSE.to_string(),
        named(about::MSG_ABOUT_COPYRIGHT, &[(fill::YEAR, year.into())]),
    ]
}
