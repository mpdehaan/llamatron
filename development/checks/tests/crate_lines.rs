// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the crates' lines passes the program as it stands, and of its sample reports a crate that uses one its
//! line does not name, and a crate its table lets a crate use that the crate's line does not name.

use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::crate_lines::run;
use llamatron_checks::REPORTED;

use crate::read_with;

/// The program's workspace and rules file, and the sample's, from the checks' folder.
const WORKSPACE: &str = "../../src";
const RULES: &str = "../../.claude/core/CODE.md";
const SAMPLE_WORKSPACE: &str = "tests/data/crate_lines/src";
const SAMPLE_RULES: &str = "tests/data/crate_lines/RULES.md";
/// What the sample's report must hold: the crate its sample uses unnamed, and the crate the table names beyond the
/// sample's line.
const UNNAMED_USE: &str = "session/Cargo.toml: uses a crate its line in .claude/core/CODE.md (\"Crates\") does not name: drawing";
const TABLE_BEYOND_LINE: &str =
    "RULES.md: session: the table of crates names crates its line does not: math";

/// The report of the check run on a workspace and a rules file, from the checks' folder.
fn checked(workspace: &str, rules: &str) -> crate::ReaderOutput {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    read_with(run, &[folder.join(workspace), folder.join(rules)])
}

/// Every crate of the program uses only the crates its line names, and the table agrees with every line.
#[test]
fn every_crate_uses_only_the_crates_its_line_names() {
    let output = checked(WORKSPACE, RULES);
    assert_eq!(output.printed, String::new());
    assert_eq!(output.code, ExitCode::SUCCESS);
}

/// A crate using one its line does not name, in a target's dependencies too, is reported, as is a crate the table
/// allows beyond the line; a crate used only in tests and a line saying nothing is used pass, and the check fails.
#[test]
fn a_crate_its_line_does_not_name_is_reported() {
    let output = checked(SAMPLE_WORKSPACE, SAMPLE_RULES);
    let lines: Vec<&str> = output.printed.lines().collect();
    assert!(lines.iter().any(|line| line.ends_with(UNNAMED_USE)));
    assert!(lines.iter().any(|line| line.ends_with(TABLE_BEYOND_LINE)));
    let planted_crate = "session";
    let planted = 2;
    let planted_lines = lines
        .iter()
        .filter(|line| line.contains(planted_crate))
        .count();
    assert_eq!(planted_lines, planted);
    let clean_manifest = "math/Cargo.toml";
    assert!(!lines.iter().any(|line| line.contains(clean_manifest)));
    assert_eq!(output.code, ExitCode::from(REPORTED));
}
