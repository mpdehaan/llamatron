// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of findings accepted as right, `accepted_findings.txt`, as one check reads it: which places it leaves out
//! of the check's report, and which of its lines accept nothing.

use crate::code_text::CodePlace;
use crate::listed_items;

/// The table, each line a check, a place, what the check names there and why it is right (3868 A).
const TABLE: &str = include_str!("accepted_findings.txt");
/// What a report says of a line that accepts nothing.
const ACCEPTS_NOTHING: &str = "accepts nothing: take its line out of accepted_findings.txt";

/// A line of the table: the file or folder, what is named there, and whether it accepted a place.
struct AcceptedLine {
    path: String,
    name: String,
    is_used: bool,
}

/// The lines of the table for one check.
pub(crate) struct AcceptedFindings {
    lines: Vec<AcceptedLine>,
}

impl AcceptedFindings {
    /// The table's lines for a check.
    pub(crate) fn new(check: &str) -> AcceptedFindings {
        AcceptedFindings::from_table(TABLE, check)
    }

    fn from_table(table: &str, check: &str) -> AcceptedFindings {
        let of_check: Vec<&str> = table
            .lines()
            .filter_map(|line| line.strip_prefix(check))
            .map(str::trim_start)
            .collect();
        let items = listed_items(&of_check.join("\n"));
        let lines = items.into_iter().map(|(path, name)| AcceptedLine {
            path,
            name,
            is_used: false,
        });
        AcceptedFindings {
            lines: lines.collect(),
        }
    }

    /// Whether the table accepts a place, its line then in use.
    pub(crate) fn accept(&mut self, place: &CodePlace) -> bool {
        let name = place.name.replace(' ', "");
        let is_named =
            |line: &AcceptedLine| place.path.starts_with(&line.path) && line.name == name;
        let mut is_accepted = false;
        for line in self.lines.iter_mut().filter(|line| is_named(line)) {
            line.is_used = true;
            is_accepted = true;
        }
        is_accepted
    }

    /// Report each line that accepted nothing, where the check read the whole program, no file being named.
    pub(crate) fn report_unused(&self, named_files: &[String], report: &mut Vec<String>) {
        if !named_files.is_empty() {
            return;
        }
        for line in self.lines.iter().filter(|line| !line.is_used) {
            report.push(format!("{}: {} {ACCEPTS_NOTHING}", line.path, line.name));
        }
    }
}

#[cfg(test)]
mod tests {
    use proc_macro2::{Span, TokenStream, TokenTree};

    use super::*;
    use crate::repeated_code::{RepeatRule, RepeatedCode};
    use crate::{
        bool_parameters, duplicate_functions, repeated_chains, repeated_closures, repeated_matches,
    };

    const CHECK: &str = "repeated-chains";
    const FOLDER: &str = "src/session/";
    const PATH: &str = "src/session/src/playing.rs";
    const OTHER_PATH: &str = "src/ux/src/lights.rs";
    const CHAIN: &str = ".step_count().max( 1 )";
    const OTHER_CHAIN: &str = ".step_count().max(2)";
    const WRITTEN_CHAIN: &str = ".step_count().max(1)";
    /// A chain of three calls, its two parts of two, and a rule both are findings by.
    const CALLED: &str = ".pages().track_type().page_kind()";
    const FIRST_PART: &str = ".pages().track_type()";
    const LAST_PART: &str = ".track_type().page_kind()";
    const TWO_PLACES: RepeatRule = RepeatRule {
        fewest_places: 2,
        said: "is written twice",
    };

    fn place(path: &str, name: &str) -> CodePlace {
        CodePlace::new(path, (Span::call_site(), Span::call_site()), name)
    }

    /// The checks that read the table.
    const CHECKS: [&str; 5] = [
        bool_parameters::CHECK,
        duplicate_functions::CHECK,
        repeated_chains::CHECK,
        repeated_closures::CHECK,
        repeated_matches::CHECK,
    ];

    /// The lines of a table that start with no check's name, which no check would read.
    fn lines_of_no_check(table: &str) -> Vec<String> {
        let is_of_a_check = |(check, _): &(String, String)| CHECKS.contains(&check.as_str());
        let mut lines = listed_items(table);
        lines.retain(|line| !is_of_a_check(line));
        lines
            .into_iter()
            .map(|(check, place)| format!("{check} {place}"))
            .collect()
    }

    #[test]
    fn every_line_of_the_table_starts_with_the_name_of_a_check() {
        assert_eq!(lines_of_no_check(TABLE), Vec::<String>::new());
        let mistyped = format!("duplicate-function {PATH} played reads as it is\n");
        assert_eq!(lines_of_no_check(&mistyped).len(), 1);
    }

    #[test]
    fn a_line_accepts_what_it_names_under_its_folder_for_its_own_check_alone() {
        let table = format!("# a comment\n{CHECK} {FOLDER} {WRITTEN_CHAIN} reads as it is\n");
        let mut accepted = AcceptedFindings::from_table(&table, CHECK);
        assert!(accepted.accept(&place(PATH, CHAIN)));
        assert!(!accepted.accept(&place(OTHER_PATH, CHAIN)));
        assert!(!accepted.accept(&place(PATH, OTHER_CHAIN)));
        let mut other_check = AcceptedFindings::from_table(&table, FOLDER);
        assert!(!other_check.accept(&place(PATH, CHAIN)));
    }

    /// The place of a chain written alone in a text, as the reports of repeated code find it.
    fn chain_place(path: &str, chain: &str) -> CodePlace {
        let tokens: TokenStream = CALLED.parse().expect("the chain reads");
        let first = CALLED.find(chain).expect("the chain is part of the calls");
        let is_inside = |token: &TokenTree| {
            let span = token.span();
            first <= span.start().column && span.end().column <= first + chain.len()
        };
        let spans: Vec<Span> = tokens
            .into_iter()
            .filter(is_inside)
            .map(|token| token.span())
            .collect();
        let ends = spans.first().zip(spans.last());
        let (start, end) = ends.expect("the chain holds a token");
        CodePlace::new(path, (*start, *end), chain)
    }

    #[test]
    fn a_finding_accepted_leaves_nothing_of_itself_to_report() {
        let mut found = RepeatedCode::default();
        for path in [PATH, OTHER_PATH] {
            for chain in [CALLED, FIRST_PART, LAST_PART] {
                found.add(chain.to_string(), chain_place(path, chain));
            }
        }
        let table = format!("{CHECK} src/ {CALLED} reads as it is\n");
        let mut accepted = AcceptedFindings::from_table(&table, CHECK);
        let mut report = Vec::new();
        found.report(&TWO_PLACES, &mut accepted, &mut report);
        accepted.report_unused(&[], &mut report);
        assert_eq!(
            report,
            [format!("{}: 0 repeated, in places: 0", TWO_PLACES.said)]
        );
    }

    #[test]
    fn every_line_that_names_a_place_is_in_use() {
        let table = format!(
            "{CHECK} {FOLDER} {WRITTEN_CHAIN} reads as it is\n{CHECK} {PATH} {WRITTEN_CHAIN} and here\n"
        );
        let mut accepted = AcceptedFindings::from_table(&table, CHECK);
        let mut report = Vec::new();
        accepted.accept(&place(PATH, CHAIN));
        accepted.report_unused(&[], &mut report);
        assert_eq!(report, Vec::<String>::new());
    }

    #[test]
    fn a_line_that_accepts_nothing_is_reported_and_one_in_use_is_not() {
        let table = format!("{CHECK} {FOLDER} {WRITTEN_CHAIN} reads as it is\n");
        let mut accepted = AcceptedFindings::from_table(&table, CHECK);
        let mut report = Vec::new();
        accepted.report_unused(&[], &mut report);
        assert_eq!(report.len(), 1);
        accepted.accept(&place(PATH, CHAIN));
        report.clear();
        accepted.report_unused(&[], &mut report);
        assert_eq!(report, Vec::<String>::new());
    }
}
