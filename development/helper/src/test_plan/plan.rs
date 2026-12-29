// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The test plan as its file, development/test_plan.yml, says it: its stages, its steps, and the tests it names. A key
//! it does not know, a value of another kind and a name of no stage or step are refused, with their place in the file.

use std::fs;
use std::path::Path;

use llamatron_core::data::Data;
use llamatron_model::file::data::loading::load;

use super::PLAN_FILE;
use crate::constants::test_plan::{self as keys, BY_HAND};
use crate::text::{
    ERR_PLAN_KEY, ERR_PLAN_MISSING, ERR_PLAN_NAME, ERR_PLAN_NOT_LIST, ERR_PLAN_NOT_MAP,
    ERR_PLAN_VALUE,
};

pub(super) struct Plan {
    /// The files the check reads.
    pub(super) checked_files: Vec<String>,
    /// The features every build of the tests has.
    pub(super) features: String,
    pub(super) stages: Vec<Stage>,
    pub(super) steps: Vec<PlanStep>,
    /// The tests that only some stages run: the starts of their names, and those stages.
    pub(super) test_groups: Vec<TestGroup>,
    /// The tests that share their work among threads, each its package and its name, and how many tests' places each
    /// takes.
    pub(super) sharing_threads: Vec<(String, String)>,
    pub(super) places: i64,
    /// The tests that no stage runs, each its package and its name.
    pub(super) run_by_hand: Vec<(String, String)>,
    /// Which tests a change of the code needs, a line a file or folder.
    pub(super) tests_for_code: Vec<CodeTests>,
    /// What the tests read besides the files of their crates.
    pub(super) test_programs_read: Vec<ProgramReads>,
    /// The commands that say the versions of the tools that a step or a test uses.
    pub(super) tool_versions: Vec<String>,
}

/// The paths that the tests of a program read, by its name for cargo-nextest, those of a package's programs, or those
/// of every program.
pub(super) struct ProgramReads {
    pub(super) program: String,
    pub(super) paths: Vec<String>,
}

/// The tests that a change of a file, or of what a folder contains, needs: by its path from the top folder, those whose
/// names contain one of the words.
pub(super) struct CodeTests {
    pub(super) path: String,
    pub(super) words: Vec<String>,
}

pub(super) struct Stage {
    pub(super) name: String,
    pub(super) profile: String,
    pub(super) changed_files: ChangedFiles,
    /// The stage that main runs in its place.
    pub(super) on_main: Option<String>,
    /// Whether its pass lets the files it checked be committed.
    pub(super) lets_commit: bool,
}

/// Which of the checked files a stage takes as changed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ChangedFiles {
    SinceMain,
    Every,
}

pub(super) struct TestGroup {
    pub(super) tests: Vec<String>,
    pub(super) stages: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct PlanStep {
    pub(super) name: String,
    /// The step of the file it is one of, whose name `after` may name.
    pub(super) group: String,
    pub(super) command: String,
    pub(super) stages: Vec<String>,
    pub(super) after: Vec<String>,
    pub(super) in_turn: Option<String>,
    /// The files and folders it reads, and the crates it reads with all that they use.
    pub(super) reads: Vec<String>,
    pub(super) reads_crates: Vec<String>,
    pub(super) clock_seconds_limit: Option<i64>,
    pub(super) tests_that_must_pass: Vec<String>,
    pub(super) compiles_nothing: bool,
    pub(super) shows_lines_with: Vec<String>,
    pub(super) runs_in_main_checkout: bool,
}

impl PlanStep {
    pub(super) fn is_in(&self, stage: &str) -> bool {
        self.stages.iter().any(|name| name == stage)
    }

    /// Whether a word of `after` names it, by its own name or by its group's.
    pub(super) fn is_named(&self, name: &str) -> bool {
        self.name == name || self.group == name
    }
}

impl Plan {
    /// The plan of the copy of the repository whose top folder is given.
    pub(super) fn from_repository(top: &Path) -> Result<Plan, String> {
        let text = fs::read_to_string(top.join(PLAN_FILE));
        Plan::from_text(&text.map_err(|problem| format!("{PLAN_FILE}: {problem}"))?)
    }

    pub(super) fn from_text(text: &str) -> Result<Plan, String> {
        let data = load(text).map_err(|problem| format!("{PLAN_FILE}: {}", problem.0))?;
        let file = PlanEntry::new(PLAN_FILE, &data, &keys::PLAN)?;
        let mut steps = Vec::new();
        for (name, step) in file.entries(keys::STEPS)? {
            steps.extend(read_steps(name, step)?);
        }
        let sharing = file.get(keys::SHARING_THREADS).unwrap_or(&Data::Null);
        let sharing = PlanEntry::new(keys::SHARING_THREADS, sharing, &keys::SHARING)?;
        let plan = Plan {
            checked_files: file.texts(keys::CHECKED_FILES)?,
            features: file.needed_text(keys::FEATURES)?,
            stages: file.read_each(keys::STAGES, read_stage)?,
            steps,
            test_groups: file.read_each(keys::TEST_GROUPS, |name, group| {
                let group = PlanEntry::new(name, group, &[keys::TESTS, keys::STAGES])?;
                Ok(TestGroup {
                    tests: group.texts(keys::TESTS)?,
                    stages: group.texts(keys::STAGES)?,
                })
            })?,
            sharing_threads: sharing.package_tests(keys::TESTS)?,
            places: sharing.whole(keys::PLACES)?.unwrap_or(1),
            run_by_hand: file.package_tests(keys::RUN_BY_HAND)?,
            tests_for_code: file.read_each(keys::TESTS_FOR_CODE, |path, words| {
                Ok(CodeTests {
                    path: path.to_string(),
                    words: texts(path, words)?,
                })
            })?,
            test_programs_read: file.read_each(keys::TEST_PROGRAMS_READ, |program, paths| {
                Ok(ProgramReads {
                    program: program.to_string(),
                    paths: texts(program, paths)?,
                })
            })?,
            tool_versions: file.texts(keys::TOOL_VERSIONS)?,
        };
        plan.refuse_unknown_names()?;
        Ok(plan)
    }

    /// Refuse a stage or a step named where there is none of that name.
    fn refuse_unknown_names(&self) -> Result<(), String> {
        let stages = self.steps.iter().map(|step| (&step.name, &step.stages));
        let groups = self
            .test_groups
            .iter()
            .map(|group| (&group.tests[0], &group.stages));
        for (place, name) in stages
            .chain(groups)
            .flat_map(|(place, names)| names.iter().map(move |name| (place, name)))
        {
            self.stage(name)
                .ok_or_else(|| format!("{place}: {ERR_PLAN_NAME}{name}"))?;
        }
        for step in &self.steps {
            let is_step = |name: &&String| self.steps.iter().any(|other| other.is_named(name));
            if let Some(name) = step.after.iter().find(|name| !is_step(name)) {
                return Err(format!("{}: {ERR_PLAN_NAME}{name}", step.name));
            }
        }
        Ok(())
    }

    pub(super) fn stage(&self, name: &str) -> Option<&Stage> {
        self.stages.iter().find(|stage| stage.name == name)
    }

    pub(super) fn steps_of(&self, stage: &str) -> Vec<&PlanStep> {
        self.steps.iter().filter(|step| step.is_in(stage)).collect()
    }

    /// A step run by hand, by its name, after the steps run by hand that it waits for.
    pub(super) fn step_by_hand(&self, name: &str) -> Option<Vec<&PlanStep>> {
        let by_hand = self.steps_of(BY_HAND);
        let mut needed = vec![*by_hand.iter().find(|step| step.name == name)?];
        let mut read = 0;
        while let Some(step) = needed.get(read) {
            let waited_for = |other: &&PlanStep| step.after.iter().any(|name| other.is_named(name));
            let found: Vec<&PlanStep> = by_hand.iter().copied().filter(waited_for).collect();
            needed.extend(found);
            read += 1;
        }
        let is_needed = |step: &&PlanStep| needed.iter().any(|needed| needed.name == step.name);
        Some(by_hand.into_iter().filter(is_needed).collect())
    }
}

fn read_stage(name: &str, data: &Data) -> Result<Stage, String> {
    let stage = PlanEntry::new(name, data, &keys::STAGE)?;
    let changed_files = match stage.needed_text(keys::CHANGED_FILES)?.as_str() {
        keys::SINCE_MAIN => ChangedFiles::SinceMain,
        keys::EVERY => ChangedFiles::Every,
        _ => return Err(stage.problem(keys::CHANGED_FILES, ERR_PLAN_VALUE)),
    };
    Ok(Stage {
        name: name.to_string(),
        profile: stage.needed_text(keys::PROFILE)?,
        changed_files,
        on_main: stage.text(keys::ON_MAIN)?,
        lets_commit: stage.is_true(keys::LETS_COMMIT)?,
    })
}

/// The steps of one entry of the file: itself, or one for each item of its `each`.
fn read_steps(name: &str, data: &Data) -> Result<Vec<PlanStep>, String> {
    let entry = PlanEntry::new(name, data, &keys::STEP)?;
    let step = PlanStep {
        name: name.to_string(),
        group: name.to_string(),
        command: entry.needed_text(keys::COMMAND)?,
        stages: entry.texts(keys::STAGES)?,
        after: entry.texts(keys::AFTER)?,
        in_turn: entry.text(keys::IN_TURN)?,
        reads: entry.texts(keys::READS)?,
        reads_crates: entry.texts(keys::READS_CRATES)?,
        clock_seconds_limit: entry.whole(keys::CLOCK_SECONDS_LIMIT)?,
        tests_that_must_pass: entry.texts(keys::TESTS_THAT_MUST_PASS)?,
        compiles_nothing: entry.is_true(keys::COMPILES_NOTHING)?,
        shows_lines_with: entry.texts(keys::SHOWS_LINES_WITH)?,
        runs_in_main_checkout: entry.is_true(keys::RUNS_IN_MAIN_CHECKOUT)?,
    };
    if entry.get(keys::EACH).is_none() {
        return Ok(vec![step]);
    }
    let one = |item: &String| PlanStep {
        name: item.split(' ').next().unwrap_or_default().to_string(),
        command: step.command.replace(&placeholder(keys::EACH), item),
        ..step.clone()
    };
    Ok(entry.texts(keys::EACH)?.iter().map(one).collect())
}

/// What stands for a value in a command, by the value's name.
pub(super) fn placeholder(name: &str) -> String {
    format!("{{{name}}}")
}

/// One mapping of the file, with its place in it, which says what is wrong with it.
struct PlanEntry<'data> {
    place: &'data str,
    data: &'data Data,
}

impl<'data> PlanEntry<'data> {
    /// The mapping at a place, which has no key but the ones it may have.
    fn new(place: &'data str, data: &'data Data, known: &[&str]) -> Result<Self, String> {
        let entry = PlanEntry { place, data };
        let pairs = data
            .as_map()
            .ok_or_else(|| format!("{place}: {ERR_PLAN_NOT_MAP}"))?;
        let names = pairs
            .iter()
            .map(|(key, _)| key.as_str().unwrap_or_default());
        match names.into_iter().find(|name| !known.contains(name)) {
            Some(unknown) => Err(entry.problem(unknown, ERR_PLAN_KEY)),
            None => Ok(entry),
        }
    }

    fn problem(&self, key: &str, problem: &str) -> String {
        format!("{}: {key}: {problem}", self.place)
    }

    fn get(&self, key: &str) -> Option<&'data Data> {
        self.data.get(key)
    }

    /// A value read as its kind, none where the key is not there.
    fn value<T>(&self, key: &str, read: fn(&'data Data) -> Option<T>) -> Result<Option<T>, String> {
        let found = self.get(key);
        found
            .map(|data| read(data).ok_or_else(|| self.problem(key, ERR_PLAN_VALUE)))
            .transpose()
    }

    fn text(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.value(key, Data::as_str)?.map(str::to_string))
    }

    fn needed_text(&self, key: &str) -> Result<String, String> {
        self.text(key)?
            .ok_or_else(|| self.problem(key, ERR_PLAN_MISSING))
    }

    fn whole(&self, key: &str) -> Result<Option<i64>, String> {
        self.value(key, Data::as_i64)
    }

    fn is_true(&self, key: &str) -> Result<bool, String> {
        Ok(self.value(key, Data::as_bool)?.unwrap_or_default())
    }

    /// A list of texts, empty where the key is not there.
    fn texts(&self, key: &str) -> Result<Vec<String>, String> {
        self.get(key).map_or(Ok(Vec::new()), |data| {
            texts(&format!("{}: {key}", self.place), data)
        })
    }

    /// The entries of a mapping under a key, each with its name.
    fn entries(&self, key: &str) -> Result<Vec<(&'data str, &'data Data)>, String> {
        let pairs = self.value(key, Data::as_map)?.unwrap_or_default();
        Ok(pairs
            .iter()
            .filter_map(|(name, data)| Some((name.as_str()?, data)))
            .collect())
    }

    /// The tests of a mapping of packages under a key, a package's tests a list or the names of a mapping, each its
    /// package and its name.
    fn package_tests(&self, key: &str) -> Result<Vec<(String, String)>, String> {
        let tests = self.read_each(key, |package, tests| {
            let names = tests.pairs().iter().filter_map(|(name, _)| name.as_str());
            let names = match tests {
                Data::Map(_) => names.map(str::to_string).collect(),
                _ => texts(package, tests)?,
            };
            Ok(names.into_iter().map(|name| (package.to_string(), name)))
        })?;
        Ok(tests.into_iter().flatten().collect())
    }

    /// Each entry of a mapping under a key, read by its name and its value.
    fn read_each<T>(
        &self,
        key: &str,
        read: impl Fn(&'data str, &'data Data) -> Result<T, String>,
    ) -> Result<Vec<T>, String> {
        self.entries(key)?
            .into_iter()
            .map(|(name, data)| read(name, data))
            .collect()
    }
}

/// A list of texts at a place.
fn texts(place: &str, data: &Data) -> Result<Vec<String>, String> {
    let text = |item: &Data| item.as_str().map(str::to_string);
    data.as_list()
        .and_then(|items| items.iter().map(text).collect())
        .ok_or_else(|| format!("{place}: {ERR_PLAN_NOT_LIST}"))
}

#[cfg(test)]
mod tests {
    use super::super::testing::{plan, PLAN};
    use super::*;
    use crate::constants::test_plan::LAND;

    #[test]
    fn a_step_for_each_item_is_named_by_its_first_word_and_reads_what_its_entry_says() {
        let plan = plan();
        let mut read = Vec::new();
        for step in plan.steps_of(LAND) {
            let reads: Vec<&str> = step.reads.iter().map(String::as_str).collect();
            read.push((step.name.as_str(), step.command.as_str(), reads));
        }
        let expected = [
            ("build-page", "make page", vec![]),
            ("check-names", "{helper} check-names --all", vec![]),
            ("check-types", "{helper} check-types", vec![]),
            ("low-notes", "low-notes", vec!["src/low"]),
            ("high-notes", "high-notes", vec!["src/low"]),
        ];
        assert_eq!(read, expected);
    }

    #[test]
    fn a_step_run_by_hand_comes_after_those_it_waits_for() {
        let plan = plan();
        let names = |name: &str| {
            let steps = plan.step_by_hand(name)?;
            Some(
                steps
                    .iter()
                    .map(|step| step.name.as_str())
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(names("one-tour"), Some(vec!["build-page", "one-tour"]));
        assert_eq!(names("by-itself"), Some(vec!["by-itself"]));
        assert_eq!(names("check-names"), None);
    }

    #[test]
    fn a_plan_with_an_unknown_key_value_stage_or_step_is_refused_with_its_place() {
        for (text, wrong, problem) in [
            (
                "{command: tour",
                "{comand: tour",
                "one-tour: comand: no such key",
            ),
            (
                "{command: tour",
                "{command: 3",
                "one-tour: command: not a value it may have",
            ),
            (
                "{command: tour, ",
                "{",
                "one-tour: command: it must be given",
            ),
            (
                "stages: [by_hand], after",
                "stages: by_hand, after",
                "one-tour: stages: not a list of texts",
            ),
            (
                "command: alone, stages: [by_hand]",
                "command: alone, stages: [merge]",
                "by-itself: no stage or step has this name: merge",
            ),
            (
                "after: [build-page], tests",
                "after: [pages], tests",
                "one-tour: no stage or step has this name: pages",
            ),
        ] {
            let read = Plan::from_text(&PLAN.replace(text, wrong));
            assert_eq!(read.err().as_deref(), Some(problem), "{wrong}");
        }
    }
}
