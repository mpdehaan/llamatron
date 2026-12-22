// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The same code found in several places, gathered and reported the same way for every check for repeated code.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::accepted_findings::AcceptedFindings;
use crate::code_text::CodePlace;
use crate::program_walk::is_asked_about;

/// The words of a report's last line, after how many different pieces of code repeat and in how many places.
const REPEATED: &str = "repeated, in places:";

/// What makes a piece of code a finding: the fewest places it stands in, and what the report says of each.
pub(crate) struct RepeatRule {
    pub(crate) fewest_places: usize,
    pub(crate) said: &'static str,
}

/// The places of each piece of code read, by what makes two pieces the same.
#[derive(Default)]
pub(crate) struct RepeatedCode {
    places: BTreeMap<String, Vec<CodePlace>>,
}

impl RepeatedCode {
    /// Add a place of the code that a key identifies.
    pub(crate) fn add(&mut self, key: String, place: CodePlace) {
        self.places.entry(key).or_default().push(place);
    }

    /// The code that has a place in one of the files a report is asked about, every place of it included; all of it
    /// where no file is named.
    pub(crate) fn in_files(mut self, arguments: &[String]) -> RepeatedCode {
        let is_asked = |place: &CodePlace| is_asked_about(arguments, &place.path);
        self.places.retain(|_, places| places.iter().any(is_asked));
        self
    }

    /// Report each place of the code that stands in as many places as a rule says, those accepted and those of a part
    /// of longer code reported left out, the most repeated first; and then how much repeats.
    pub(crate) fn report(
        self,
        rule: &RepeatRule,
        accepted: &mut AcceptedFindings,
        report: &mut Vec<String>,
    ) {
        let fewest = rule.fewest_places;
        let mut repeats: Vec<Vec<CodePlace>> = self.places.into_values().collect();
        repeats.retain(|places| places.len() >= fewest);
        let mut repeats = without_parts(repeats);
        for places in &mut repeats {
            places.retain(|place| !accepted.accept(place));
        }
        repeats.retain(|places| places.len() >= fewest);
        repeats.sort_by_key(|places| Reverse(places.len()));
        let count: usize = repeats.iter().map(|places| places.len()).sum();
        for places in &repeats {
            report.extend(place_lines(places, rule.said));
        }
        report.push(format!(
            "{}: {} {REPEATED} {count}",
            rule.said,
            repeats.len()
        ));
    }
}

/// A line of the report for each place of one piece of code, numbered among them.
fn place_lines<'p>(places: &'p [CodePlace], said: &'p str) -> impl Iterator<Item = String> + 'p {
    let count = places.len();
    places.iter().enumerate().map(move |(index, place)| {
        let CodePlace { path, name, .. } = place;
        let line = place.line();
        format!("{path}:{line}: {said} ({}/{count}): {name}", index + 1)
    })
}

/// The repeated code without each piece that stands only inside a longer one that repeats as often.
fn without_parts(repeats: Vec<Vec<CodePlace>>) -> Vec<Vec<CodePlace>> {
    let is_part = |places: &[CodePlace]| repeats.iter().any(|other| is_inside(places, other));
    let parts: Vec<bool> = repeats.iter().map(|places| is_part(places)).collect();
    let pairs = repeats.into_iter().zip(parts);
    pairs
        .filter(|(_, is_part)| !is_part)
        .map(|(places, _)| places)
        .collect()
}

/// Whether each place of one piece of code is part of the same place of another.
fn is_inside(places: &[CodePlace], other: &[CodePlace]) -> bool {
    let mut pairs = places.iter().zip(other);
    places.len() == other.len() && pairs.all(|(part, whole)| part.is_part_of(whole))
}

#[cfg(test)]
mod tests {
    use proc_macro2::Span;

    use super::*;

    const NEW_FILE: &str = "src/session/src/new.rs";
    const OLD_FILE: &str = "src/ux/src/old.rs";
    const THIRD_FILE: &str = "src/ux/src/third.rs";
    /// The code both files hold.
    const BODY: &str = "fn played() -> i64";
    const TWO_PLACES: RepeatRule = RepeatRule {
        fewest_places: 2,
        said: "is written twice",
    };

    /// How many lines, the one of the counts apart, a report asked about a file has of one function in two files.
    fn places_said_of(file: &str) -> usize {
        let mut found = RepeatedCode::default();
        for path in [NEW_FILE, OLD_FILE] {
            let span = (Span::call_site(), Span::call_site());
            found.add(BODY.to_string(), CodePlace::new(path, span, BODY));
        }
        let mut report = Vec::new();
        let mut accepted = AcceptedFindings::new("duplicate-functions");
        let found = found.in_files(&[file.to_string()]);
        found.report(&TWO_PLACES, &mut accepted, &mut report);
        report.len() - 1
    }

    #[test]
    fn a_report_asked_about_one_file_says_where_else_its_code_stands() {
        let both_files = 2;
        assert_eq!(places_said_of(NEW_FILE), both_files);
        assert_eq!(places_said_of(THIRD_FILE), 0);
    }
}
