// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The licenses that libraries built into llamatron are under: how each is recognized in a library's license file, which
//! one llamatron uses a library under where it offers a choice, and a license file split into its copyright lines and
//! the license's own text.

use std::ops::Range;

use crate::constants::notices::{COPYRIGHT_SIGNS, HTTP, HTTPS, TITLE_WORD};

/// The words of a license expression: a choice, a demand for both, and brackets around a part.
const EITHER: &str = "OR";
const BOTH: &str = "AND";
const OPEN: &str = "(";
const CLOSE: &str = ")";
/// How an older expression writes a choice.
const CHOICE_SLASH: char = '/';
/// The most words a license's own title has, such as "The MIT License (MIT)".
const TITLE_WORDS: usize = 6;

/// One license: its name in an expression, the words its text opens with, and the words it closes with where a template
/// for using it follows them.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct License {
    pub(super) id: &'static str,
    opening: &'static str,
    closing: Option<&'static str>,
}

const fn license(id: &'static str, opening: &'static str) -> License {
    License {
        id,
        opening,
        closing: None,
    }
}

/// Every license recognized, the one llamatron rather uses a library under first. All are compatible with its own.
const LICENSES: [License; 14] = [
    license("MIT", "permission is hereby granted free of charge to any person obtaining a copy of this software and associated documentation files"),
    license("ISC", "permission to use copy modify and or distribute this software for any purpose with or without fee is hereby granted provided that"),
    license("Zlib", "this software is provided as is without any express or implied warranty in no event will"),
    license("BSD-2-Clause", "redistribution and use in source and binary forms with or without modification are permitted"),
    License {
        id: "Apache-2.0",
        opening: "apache license version 2 0 january 2004",
        closing: Some("end of terms and conditions"),
    },
    license("MPL-2.0", "mozilla public license version 2 0"),
    license("Unicode-3.0", "unicode license v3"),
    license("OFL-1.1", "sil open font license version 1 1 26 february 2007"),
    license("CC-BY-4.0", "creative commons attribution 4 0 international"),
    license("0BSD", "permission to use copy modify and or distribute this software for any purpose with or without fee is hereby granted the software"),
    license("BSL-1.0", "boost software license version 1 0"),
    license("Unlicense", "this is free and unencumbered software released into the public domain"),
    license("CC0-1.0", "cc0 1 0 universal"),
    license("GPL-3.0-or-later", "gnu general public license version 3"),
];

/// How much llamatron would rather not use a library under a license: its place in the list.
fn rank(license: &License) -> usize {
    LICENSES
        .iter()
        .position(|listed| listed == license)
        .unwrap_or(LICENSES.len())
}

/// The licenses llamatron uses a library under, by the library's license expression: every one of a demand for both, and
/// of a choice the one whose worst license is listed first; None where no choice of it is a license in the list.
pub(super) fn chosen_licenses(expression: &str) -> Option<Vec<&'static License>> {
    let spaced = expression
        .replace(CHOICE_SLASH, &format!(" {EITHER} "))
        .replace(OPEN, &format!(" {OPEN} "))
        .replace(CLOSE, &format!(" {CLOSE} "));
    let words: Vec<&str> = spaced.split_whitespace().collect();
    choice(&words)
}

/// The licenses chosen by an expression's words, its choices tried before its demands, which bind closer.
fn choice(words: &[&str]) -> Option<Vec<&'static License>> {
    let offered = split_outside_brackets(words, EITHER);
    if offered.len() > 1 {
        let known = offered.into_iter().filter_map(choice);
        return known.min_by_key(|licenses| licenses.iter().map(|each| rank(each)).max());
    }
    let demanded = split_outside_brackets(words, BOTH);
    if demanded.len() > 1 {
        let every: Option<Vec<_>> = demanded.into_iter().map(choice).collect();
        return every.map(|licenses| licenses.concat());
    }
    match words {
        [OPEN, inside @ .., CLOSE] => choice(inside),
        [id] => LICENSES
            .iter()
            .find(|license| license.id == *id)
            .map(|license| vec![license]),
        _ => None,
    }
}

/// An expression's parts between a word outside its brackets.
fn split_outside_brackets<'a>(words: &'a [&'a str], between: &str) -> Vec<&'a [&'a str]> {
    let mut depth = 0_usize;
    words
        .split(|word| {
            match *word {
                OPEN => depth += 1,
                CLOSE => depth = depth.saturating_sub(1),
                _ => {}
            }
            depth == 0 && *word == between
        })
        .collect()
}

/// A text's words, in small letters and without punctuation, each with where it is in the text, so that two copies of a
/// license that differ only in their lines and signs are the same.
fn words_of(text: &str) -> Vec<(String, Range<usize>)> {
    let mut words = Vec::new();
    let mut start = None;
    let ends = text.char_indices().chain([(text.len(), ' ')]);
    for (place, character) in ends {
        match (start, character.is_alphanumeric()) {
            (None, true) => start = Some(place),
            (Some(from), false) => {
                let word = text[from..place].to_lowercase();
                let plain = if word == HTTPS {
                    HTTP.to_string()
                } else {
                    word
                };
                words.push((plain, from..place));
                start = None;
            }
            _ => {}
        }
    }
    words
}

/// A text's plain words with one space between them, by which two copies of one license are the same.
pub(super) fn plain_words(text: &str) -> String {
    let words: Vec<String> = words_of(text).into_iter().map(|(word, _)| word).collect();
    words.join(" ")
}

/// Where a phrase, given as plain words, is in a text.
fn place_of(text: &str, phrase: &str) -> Option<Range<usize>> {
    let sought: Vec<&str> = phrase.split(' ').collect();
    let words = words_of(text);
    let found = words.windows(sought.len()).find(|window| {
        window
            .iter()
            .map(|(word, _)| word.as_str())
            .eq(sought.iter().copied())
    })?;
    let ((_, first), (_, last)) = (found.first()?, found.last()?);
    Some(first.start..last.end)
}

/// Every license whose text a file has.
pub(super) fn licenses_in(text: &str) -> Vec<&'static License> {
    LICENSES
        .iter()
        .filter(|license| place_of(text, license.opening).is_some())
        .collect()
}

/// A license file split: the lines that name whose work it is, and the license's own text.
pub(super) struct SplitLicenseFile {
    pub(super) notice: Vec<String>,
    pub(super) terms: String,
}

impl License {
    /// A file of this license split at the words its text opens with; a file without them is all notice.
    pub(super) fn split_file(&self, text: &str) -> SplitLicenseFile {
        let start = place_of(text, self.opening).map_or(text.len(), |place| place.start);
        let (before, rest) = text.split_at(start);
        let end = self.closing.and_then(|closing| place_of(rest, closing));
        let (terms, after) = rest.split_at(end.map_or(rest.len(), |place| place.end));
        let mut notice: Vec<String> = lines_with_words(before)
            .filter(|line| !is_title(line))
            .collect();
        notice.extend(lines_with_words(after).filter(|line| is_copyright(line)));
        SplitLicenseFile {
            notice,
            terms: terms.trim_end().to_string(),
        }
    }
}

/// A text's lines that have a word, without the space around them.
fn lines_with_words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines()
        .map(|line| line.trim().to_string())
        .filter(|line| line.chars().any(char::is_alphanumeric))
}

/// Whether a line is only a license's title.
fn is_title(line: &str) -> bool {
    let words = words_of(line);
    !is_copyright(line)
        && words.len() <= TITLE_WORDS
        && words.iter().any(|(word, _)| word == TITLE_WORD)
}

/// Whether a line says whose work something is: one of the signs of a copyright, and a year.
fn is_copyright(line: &str) -> bool {
    let small = line.to_lowercase();
    COPYRIGHT_SIGNS.iter().any(|sign| small.contains(sign))
        && small.contains(|c: char| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen_ids(expression: &str) -> Vec<&'static str> {
        let chosen = chosen_licenses(expression).expect("a license of the list");
        chosen.iter().map(|license| license.id).collect()
    }

    #[test]
    fn a_choice_takes_the_license_listed_first_and_a_demand_every_one() {
        for (expression, expected) in [
            ("Apache-2.0 OR MIT", vec!["MIT"]),
            ("Unlicense/MIT", vec!["MIT"]),
            ("CC0-1.0 OR MIT-0 OR Apache-2.0", vec!["Apache-2.0"]),
            ("Apache-2.0 AND MIT", vec!["Apache-2.0", "MIT"]),
            (
                "(MIT OR Apache-2.0) AND Unicode-3.0",
                vec!["MIT", "Unicode-3.0"],
            ),
        ] {
            assert_eq!(chosen_ids(expression), expected, "{expression}");
        }
    }

    #[test]
    fn an_expression_of_no_known_license_chooses_none() {
        for expression in ["", "Proprietary", "MIT AND Proprietary"] {
            assert_eq!(chosen_licenses(expression), None, "{expression}");
        }
    }

    #[test]
    fn a_file_is_split_into_whose_work_it_is_and_its_terms() {
        let terms = "Permission is hereby granted, free of charge, to any person obtaining a copy\n\
                     of this software and associated documentation files (the \"Software\"), to deal in it";
        let file = format!(
            "The MIT License (MIT)\n\nCopyright (c) 2014 A Person\nand others\n\n{terms}\n\n"
        );
        let [license] = licenses_in(&file)[..] else {
            unreachable!("one license is in the file")
        };
        assert_eq!(license.id, "MIT");
        let split = license.split_file(&file);
        assert_eq!(split.notice, ["Copyright (c) 2014 A Person", "and others"]);
        assert_eq!(split.terms, terms);
    }

    #[test]
    fn a_template_after_the_terms_is_left_out_and_a_copyright_line_filled_into_it_is_not() {
        let terms = "Apache License\nVersion 2.0, January 2004\n1. Definitions.\nEND OF TERMS AND CONDITIONS";
        let file = format!("{terms}\n\nAPPENDIX: How to apply it.\n\nCopyright [yyyy] [name]\nCopyright 2020 A Person\n");
        let [license] = licenses_in(&file)[..] else {
            unreachable!("one license is in the file")
        };
        let split = license.split_file(&file);
        assert_eq!(split.notice, ["Copyright 2020 A Person"]);
        assert_eq!(split.terms, terms);
    }

    #[test]
    fn copies_that_differ_in_lines_and_signs_are_the_same_words() {
        assert_eq!(
            plain_words("A \"copy\",\n of https://a.org"),
            plain_words("a copy of http://a.org.")
        );
    }
}
