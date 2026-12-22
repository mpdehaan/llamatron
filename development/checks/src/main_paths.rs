// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that the window's main paths are walked on every commit to the window: each walk's test stands in the
//! tour's file, a test, never ignored; the walks read no filter (the tour's `TOUR_PAGES`, or any variable of the
//! environment); the walks keep every one of their steps; and the commit check runs each test by its name and fails
//! where one did not pass. Each step's paths come from what the window offers, walked by the tests themselves.
//!
//! It takes no arguments. It prints each thing missing, and fails where it prints any.

use std::fs;
use std::process::ExitCode;

use syn::{Item, ItemFn};

use crate::rust_names::{IGNORE, MAIN_PATHS_STEPS, MAIN_PATHS_TESTS, MAIN_PATHS_WALKS, TEST};
use crate::{FAILED, REPORTED, UNPARSED, UNREADABLE};

/// The tour's file holding the tests, the walks' file, the commit check's script, the development targets' file, and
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
const NOT_WALKED: &str = "no test walks";
const NO_WALK: &str = "no walk";
const NOT_RUN: &str = "the commit check does not run";
const NOT_NAMED: &str = "the target does not name";
const STEP_GONE: &str = "the step is gone:";
const WAY_GONE: &str = "the way in is gone:";
const FILTERED: &str = "a walk reads";
/// The walks' own ways in, by the place they are listed, each of which they must try.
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
    let walk = texts.walk.as_str();
    let calls = |name: &str| walk.matches(&format!("{name}{CALL_MARK}")).count();
    let has_target = texts.targets.contains(&format!("{TARGET}{TARGET_MARK}"));
    let is_run = texts.script.contains(TARGET);
    let mut wrong = vec![(!is_run, CHECK_SCRIPT, NOT_RUN, TARGET)];
    for name in MAIN_PATHS_TESTS {
        let test = function(&tree, name);
        let is_ignored = test.is_some_and(|test| has_mark(test, IGNORE) || !has_mark(test, TEST));
        let is_target_named = has_target && texts.targets.contains(name);
        wrong.push((test.is_none(), TOUR, NO_TEST, name));
        wrong.push((is_ignored, TOUR, IGNORED, name));
        wrong.push((!is_target_named, TARGETS, NOT_NAMED, name));
    }
    for name in MAIN_PATHS_WALKS {
        let is_walked = texts.tour.contains(&format!("{name}{CALL_MARK}"));
        wrong.push((!is_walked, TOUR, NOT_WALKED, name));
        wrong.push((function(&walk_tree, name).is_none(), WALK, NO_WALK, name));
    }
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
        let tests = MAIN_PATHS_TESTS.iter().zip(MAIN_PATHS_WALKS);
        let tour = tests.map(|(test, walk)| format!("#[test]\nfn {test}() {{ {walk}(); }}\n"));
        let walks = MAIN_PATHS_WALKS.map(|walk| format!("fn {walk}() {{ {} }}\n", WAYS.join("; ")));
        Texts {
            tour: tour.collect(),
            walk: walks.concat() + &steps,
            script: format!("make -f {TARGETS} {TARGET}"),
            targets: format!(
                "{TARGET}: x\n\tcargo test -- {}",
                MAIN_PATHS_TESTS.join(" ")
            ),
        }
    }

    #[test]
    fn the_main_paths_whole_pass() {
        assert_eq!(problems(&whole()), Ok(Vec::new()));
    }

    #[test]
    fn a_test_ignored_walking_nothing_or_not_run_a_step_or_way_gone_or_a_filter_read_fail() {
        let filtered = format!(
            "{} fn y() {{ std::env::var(\"TOUR_PAGES\"); }}",
            whole().walk
        );
        let changed = [
            Texts {
                tour: whole().tour.replacen("#[test]", "#[test]\n#[ignore]", 1),
                ..whole()
            },
            Texts {
                tour: whole()
                    .tour
                    .replace(&format!("{}();", MAIN_PATHS_WALKS[0]), ""),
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
                targets: whole().targets.replace(MAIN_PATHS_TESTS[0], ""),
                ..whole()
            },
        ];
        for texts in changed {
            assert!(
                !problems(&texts).unwrap_or_default().is_empty(),
                "{}\n{}\n{}",
                texts.tour,
                texts.walk,
                texts.targets
            );
        }
    }
}
