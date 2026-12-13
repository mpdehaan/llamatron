// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that the window's main paths are walked on every commit to the window: the walk's test stands in the
//! tour's file, a test, never ignored; the walk reads no filter (the tour's `TOUR_PAGES`, or any variable of the
//! environment); the walk keeps every one of its steps; and the commit check runs the test by its name and fails where
//! it did not pass. Each step's paths come from what the window offers, walked by the test itself.
//!
//! It takes no arguments. It prints each thing missing, and fails where it prints any.

use std::fs;
use std::process::ExitCode;

use syn::{Item, ItemFn};

use crate::rust_names::{IGNORE, MAIN_PATHS_STEPS, MAIN_PATHS_TEST, MAIN_PATHS_WALK, TEST};
use crate::{FAILED, REPORTED, UNPARSED, UNREADABLE};

/// The tour's file holding the test, the walk's file, the commit check's script, the development targets' file, and
/// the target that walks the main paths alone.
const TOUR: &str = "src/ux/tauri/tests/end_to_end/tour.rs";
const WALK: &str = "src/ux/tauri/tests/end_to_end/main_paths.rs";
const CHECK_SCRIPT: &str = "development/scripts/check_before_commit.sh";
const TARGETS: &str = "Makefile.dev";
const TARGET: &str = "test-main-paths";
/// What a filter reads: the tour's own variable, or any variable of the environment.
const FILTERS: [&str; 2] = ["TOUR_PAGES", "env::var"];
/// How often a step's name stands before its arguments where the walk keeps it: once defined, once called.
const DEFINED_AND_CALLED: usize = 2;
/// What follows a function's name where it is defined or called, and a target's name where the targets define it.
const CALL_MARK: char = '(';
const TARGET_MARK: char = ':';
/// What each problem says, after the file it is in and before the name it is about.
const NO_TEST: &str = "no test";
const IGNORED: &str = "is ignored or no test:";
const NOT_WALKED: &str = "the test does not walk";
const NO_WALK: &str = "no walk";
const NOT_RUN: &str = "the commit check does not run";
const NOT_NAMED: &str = "the target does not name";
const STEP_GONE: &str = "the step is gone:";
const WAY_GONE: &str = "the way in is gone:";
const FILTERED: &str = "the walk reads";
/// The walk's own ways in, by the place they are listed, each of which it must try.
const WAYS: [&str; 3] = ["UiWayIn::DoubleClick", "UiWayIn::Enter", "UiWayIn::Jump"];

/// The function of a file named so.
fn function<'a>(tree: &'a syn::File, name: &str) -> Option<&'a ItemFn> {
    tree.items.iter().find_map(|item| match item {
        Item::Fn(function) if function.sig.ident == name => Some(function),
        _ => None,
    })
}

/// Whether a function carries an attribute named so.
fn has_mark(function: &ItemFn, mark: &str) -> bool {
    function
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident(mark))
}

/// The texts the check reads.
struct Texts {
    tour: String,
    walk: String,
    script: String,
    targets: String,
}

/// What is missing of the main paths, from the files' texts.
fn problems(texts: &Texts) -> Result<Vec<String>, String> {
    let tree = syn::parse_file(&texts.tour).map_err(|_| format!("{TOUR} {UNPARSED}"))?;
    let walk_tree = syn::parse_file(&texts.walk).map_err(|_| format!("{WALK} {UNPARSED}"))?;
    let test = function(&tree, MAIN_PATHS_TEST);
    let walk = texts.walk.as_str();
    let calls = |name: &str| walk.matches(&format!("{name}{CALL_MARK}")).count();
    let is_ignored = test.is_some_and(|test| has_mark(test, IGNORE) || !has_mark(test, TEST));
    let is_target_named = texts.targets.contains(MAIN_PATHS_TEST)
        && texts.targets.contains(&format!("{TARGET}{TARGET_MARK}"));
    let is_walked = texts.tour.contains(MAIN_PATHS_WALK);
    let has_walk = function(&walk_tree, MAIN_PATHS_WALK).is_some();
    let is_run = texts.script.contains(TARGET);
    let mut wrong = vec![
        (test.is_none(), TOUR, NO_TEST, MAIN_PATHS_TEST),
        (is_ignored, TOUR, IGNORED, MAIN_PATHS_TEST),
        (!is_walked, TOUR, NOT_WALKED, MAIN_PATHS_WALK),
        (!has_walk, WALK, NO_WALK, MAIN_PATHS_WALK),
        (!is_run, CHECK_SCRIPT, NOT_RUN, TARGET),
        (!is_target_named, TARGETS, NOT_NAMED, MAIN_PATHS_TEST),
    ];
    for step in MAIN_PATHS_STEPS {
        wrong.push((calls(step) < DEFINED_AND_CALLED, WALK, STEP_GONE, step));
    }
    for way in WAYS {
        wrong.push((!walk.contains(way), WALK, WAY_GONE, way));
    }
    for filter in FILTERS {
        wrong.push((walk.contains(filter), WALK, FILTERED, filter));
    }
    Ok(wrong
        .into_iter()
        .filter(|(is_wrong, ..)| *is_wrong)
        .map(|(_, place, why, name)| format!("{place}: {why} {name}"))
        .collect())
}

/// Report what is missing of the main paths, and fail where anything is or a file cannot be read.
pub fn run(_: &[String], report: &mut Vec<String>) -> ExitCode {
    let read = |path: &str| fs::read_to_string(path).map_err(|_| format!("{path} {UNREADABLE}"));
    let texts = read(TOUR).and_then(|tour| {
        Ok(Texts {
            tour,
            walk: read(WALK)?,
            script: read(CHECK_SCRIPT)?,
            targets: read(TARGETS)?,
        })
    });
    match texts.and_then(|texts| problems(&texts)) {
        Ok(found) if found.is_empty() => ExitCode::SUCCESS,
        Ok(found) => {
            report.extend(found);
            ExitCode::from(REPORTED)
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(FAILED)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts of main paths walked whole.
    fn whole() -> Texts {
        let steps: String = MAIN_PATHS_STEPS
            .iter()
            .map(|step| format!("fn {step}() {{}} fn x() {{ {step}(); }}\n"))
            .collect();
        Texts {
            tour: format!("#[test]\nfn {MAIN_PATHS_TEST}() {{ {MAIN_PATHS_WALK}(); }}"),
            walk: format!("fn {MAIN_PATHS_WALK}() {{ {} }}\n{steps}", WAYS.join("; ")),
            script: format!("make -f {TARGETS} {TARGET}"),
            targets: format!("{TARGET}: x\n\tcargo test -- --exact tour::{MAIN_PATHS_TEST}"),
        }
    }

    #[test]
    fn the_main_paths_whole_pass() {
        assert_eq!(problems(&whole()), Ok(Vec::new()));
    }

    #[test]
    fn an_ignored_test_a_step_or_way_gone_a_filter_read_or_a_check_not_running_it_fail() {
        let filtered = format!(
            "{} fn y() {{ std::env::var(\"TOUR_PAGES\"); }}",
            whole().walk
        );
        let changed = [
            Texts {
                tour: whole().tour.replace("#[test]", "#[test]\n#[ignore]"),
                ..whole()
            },
            Texts {
                walk: whole()
                    .walk
                    .replace(&format!("{}();", MAIN_PATHS_STEPS[0]), ""),
                ..whole()
            },
            Texts {
                walk: whole().walk.replace(WAYS[WAYS.len() - 1], ""),
                ..whole()
            },
            Texts {
                walk: filtered,
                ..whole()
            },
            Texts {
                script: String::new(),
                ..whole()
            },
            Texts {
                targets: String::new(),
                ..whole()
            },
        ];
        for texts in changed {
            assert!(
                !problems(&texts).unwrap_or_default().is_empty(),
                "{}",
                texts.walk
            );
        }
    }
}
