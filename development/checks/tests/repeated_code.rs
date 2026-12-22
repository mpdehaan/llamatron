// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each check that reports the program's repeated code and its bool parameters reports exactly the marked lines of its
//! sample, which holds one of each thing it must report and one of each it must never report, and fails nothing.

use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::{
    bool_parameters, duplicate_functions, repeated_chains, repeated_closures, repeated_matches,
};

use crate::{marked_and_reported, read_with, Reader, ReaderOutput};

/// The samples, beside the tests, from the checks' folder.
const FUNCTIONS_SAMPLE: &str = "tests/data/duplicate_functions_sample.rs";
const MATCHES_SAMPLE: &str = "tests/data/repeated_matches_sample.rs";
const CHAINS_SAMPLE: &str = "tests/data/repeated_chains_sample.rs";
const CLOSURES_SAMPLE: &str = "tests/data/repeated_closures_sample.rs";
const PARAMETERS_SAMPLE: &str = "tests/data/bool_parameters_sample.rs";
/// The file that defines the enums the matches' sample matches.
const ENUMS_HOME: &str = "tests/data/repeated_matches_home.rs";
/// A file that declares modules only for the tests, and their files.
const DECLARING_SAMPLE: &str = "tests/data/test_modules/mod.rs";
const TEST_MODULES: [&str; 2] = [
    "tests/data/test_modules/described.rs",
    "tests/data/test_modules/clock.rs",
];
/// The sample that names what the checks' own source defines.
const NAMED_ALONE: &str = "tests/data/named_alone_sample.rs";
/// The samples that hold a finding of each check, and the checks.
const SAMPLES: [&str; 6] = [
    FUNCTIONS_SAMPLE,
    MATCHES_SAMPLE,
    ENUMS_HOME,
    CHAINS_SAMPLE,
    CLOSURES_SAMPLE,
    PARAMETERS_SAMPLE,
];
const CHECKS: &[Reader] = &[
    duplicate_functions::run,
    repeated_matches::run,
    repeated_chains::run,
    repeated_closures::run,
    bool_parameters::run,
];
/// What ends a file's name in the line of a place.
const PLACE_MARK: &str = ".rs:";

/// Whether a report's text holds a place, and not only its counts.
fn finds_a_place(output: &ReaderOutput) -> bool {
    output.printed.contains(PLACE_MARK)
}

/// A path of the checks' folder, whole.
fn whole_path(path: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    folder.join(path).display().to_string()
}

/// Two functions the same but for names and literals are reported, one laid out over more lines than the other too, and
/// two implementations of a trait; one that reads one name twice where the others read two, two that differ in `Ok` and
/// `Err`, a table, a short function and a test's function pass.
#[test]
fn a_function_written_twice_is_reported() {
    let (marked, reported) = marked_and_reported(duplicate_functions::run, FUNCTIONS_SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// A grouping of cases in three places is reported, whatever the order of its cases, whether the cases left over are
/// named or `_`, inside a `Some` or an `Ok` and in an `if let` too, and one that tells two cases from the rest; a match
/// with an arm for each case, one that a guard or what stands inside a case decides, a single case, a grouping in two
/// places, another library's enum and the enum's own file and impl blocks pass.
#[test]
fn an_enums_cases_grouped_alike_in_three_places_are_reported() {
    let home = whole_path(ENUMS_HOME);
    let (marked, reported) = marked_and_reported(repeated_matches::run, MATCHES_SAMPLE, &[&home]);
    assert_eq!(reported, marked);
}

/// A run of the program's own calls in three places is reported, a longer one once, one in the closures of a static's
/// table too, and any calls written the same in five; other arguments, four places, a walk, a call given a closure and
/// a declaration's calls pass.
#[test]
fn a_run_of_calls_written_in_several_places_is_reported() {
    let (marked, reported) = marked_and_reported(repeated_chains::run, CHAINS_SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// A closure in three places is reported, however it is laid out and in a macro too; one in two places and in
/// code built for the tests, one under other names and one that only names a field or calls one method pass.
#[test]
fn a_closure_written_in_three_places_is_reported() {
    let (marked, reported) = marked_and_reported(repeated_closures::run, CLOSURES_SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// A bool parameter of a function, a trait's method and its implementation is reported; a method that stores the value,
/// a closure and another library's trait pass.
#[test]
fn a_bool_parameter_is_reported() {
    let (marked, reported) = marked_and_reported(bool_parameters::run, PARAMETERS_SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// Code in a file that another declares only for the tests, or only for the `testing` feature, is not the program's.
#[test]
fn a_file_built_only_for_the_tests_is_not_read_as_the_programs() {
    let modules = TEST_MODULES.map(whole_path);
    let modules: Vec<&str> = modules.iter().map(String::as_str).collect();
    let (marked, reported) =
        marked_and_reported(repeated_closures::run, DECLARING_SAMPLE, &modules);
    assert_eq!(reported, marked);
}

/// A file named alone is told the program's enums, methods and traits, though other files define them.
#[test]
fn a_file_named_alone_is_read_with_the_whole_programs_names() {
    let checks: &[Reader] = &[
        repeated_matches::run,
        repeated_chains::run,
        bool_parameters::run,
    ];
    for check in checks {
        let output = read_with(*check, &[whole_path(NAMED_ALONE)]);
        assert!(finds_a_place(&output), "{}", output.printed);
    }
}

/// Each of them prints the same text whatever order its files are read in.
#[test]
fn the_places_are_printed_in_one_order_whatever_order_the_files_are_read_in() {
    let samples = SAMPLES.map(whole_path);
    let mut reversed = samples.clone();
    reversed.reverse();
    for check in CHECKS {
        let in_order = read_with(*check, &samples).printed;
        assert_eq!(read_with(*check, &reversed).printed, in_order);
    }
}

/// Each of them, reading every sample, finds something and ends as a check that passes, while it only reports.
#[test]
fn a_finding_fails_nothing() {
    for check in CHECKS {
        let output = read_with(*check, &SAMPLES.map(whole_path));
        assert!(finds_a_place(&output), "{}", output.printed);
        assert_eq!(output.code, ExitCode::SUCCESS, "{}", output.printed);
    }
}
