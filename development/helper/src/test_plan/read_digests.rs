// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The digest of all that a step or a test program reads: the files, as they are on disk, its text in the test plan,
//! how it is built and the versions of the tools. Two runs of one digest have the same result.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use super::checked_files::{CheckedFile, CheckedFiles};
use super::plan::{Plan, PlanStep};
use super::workspace_crates::WorkspaceCrates;
use crate::constants::shell_command::SHELL;
use crate::constants::test_plan::{CHECK_CHANGES, EVERY};
use crate::digests::sha512_hex;
use crate::program_output::output_of;
use crate::recorded_passes::package_of;
use crate::workspace::PROGRAM_SOURCE;

pub(super) struct ReadDigests<'plan> {
    plan: &'plan Plan,
    files: CheckedFiles,
    crates: WorkspaceCrates,
    /// What every digest contains besides: the build's features and profile, and what each tool says of its version.
    built_with: Vec<String>,
    test_programs: BTreeMap<String, String>,
}

impl<'plan> ReadDigests<'plan> {
    /// The digests of the plan's steps and tests, by the files on disk now.
    pub(super) fn new(plan: &'plan Plan, top: &Path) -> Result<ReadDigests<'plan>, String> {
        let mut built_with = vec![plan.features.clone(), plan.profile.clone()];
        for command in &plan.tool_versions {
            let said = output_of(Command::new(SHELL).args(["-c", command]));
            // A tool that is not installed says so, which is as much a version as another.
            built_with.push(said.unwrap_or_else(|problem| problem));
        }
        let mut digests = ReadDigests {
            plan,
            files: CheckedFiles::from_disk(plan, top)?,
            crates: WorkspaceCrates::from_cargo(top)?,
            built_with,
            test_programs: BTreeMap::new(),
        };
        digests.test_programs = digests.read_test_programs()?;
        Ok(digests)
    }

    /// The files that the digests are of.
    pub(super) fn files(&self) -> &CheckedFiles {
        &self.files
    }

    /// The digest of what a stage reads, as some files are: for check-changes the files that the check reads, and for the
    /// whole check every file of the repository, whose documents it reads too.
    pub(super) fn of_stage(&self, stage: &str, files: &CheckedFiles) -> String {
        if stage == CHECK_CHANGES {
            let read: Vec<&CheckedFile> = files.files.iter().collect();
            self.digest(stage, &read)
        } else {
            self.digest(&files.stamp, &[])
        }
    }

    /// The digest of a stage on the files that these digests are of.
    pub(super) fn of_stage_now(&self, stage: &str) -> String {
        self.of_stage(stage, &self.files)
    }

    /// The digest of a step; none where the plan does not say what it reads.
    pub(super) fn of_step(&self, step: &PlanStep) -> Result<Option<String>, String> {
        if step.reads.is_empty() && step.reads_crates.is_empty() {
            return Ok(None);
        }
        let mut files = self.at(&step.reads)?;
        for name in &step.reads_crates {
            files.extend(self.of_crate(name)?);
        }
        Ok(Some(self.digest(&format!("{step:?}"), &files)))
    }

    /// The digest of the test programs of each package, by the package's name, and of each program that reads more, by
    /// the program's own.
    pub(super) fn of_test_programs(&self) -> &BTreeMap<String, String> {
        &self.test_programs
    }

    fn read_test_programs(&self) -> Result<BTreeMap<String, String>, String> {
        let programs = &self.plan.test_programs_read;
        let paths_of = |name: &str| {
            let own = programs.iter().find(|reads| reads.program == name);
            own.into_iter().flat_map(|reads| &reads.paths)
        };
        let named = programs.iter().map(|reads| reads.program.as_str());
        let mut digests = BTreeMap::new();
        for name in self
            .crates
            .names()
            .chain(named.filter(|name| *name != EVERY))
        {
            let package = package_of(name);
            let mut files = self.of_crate(package)?;
            for paths in [EVERY, package, name].map(paths_of) {
                files.extend(self.at(paths)?);
            }
            digests.insert(name.to_string(), self.digest(name, &files));
        }
        Ok(digests)
    }

    /// The files of a crate and of those it uses, with the workspace's own.
    fn of_crate(&self, name: &str) -> Result<Vec<&CheckedFile>, String> {
        let mut files = self.files.directly_in(PROGRAM_SOURCE);
        for folder in self.crates.folders_of(name)? {
            files.extend(self.files.under(folder)?);
        }
        Ok(files)
    }

    fn at<'path>(
        &self,
        paths: impl IntoIterator<Item = &'path String>,
    ) -> Result<Vec<&CheckedFile>, String> {
        let found: Result<Vec<_>, String> = paths
            .into_iter()
            .map(|path| self.files.under(path))
            .collect();
        Ok(found?.concat())
    }

    /// The digest of a thing by its text and its files, each counted once.
    fn digest(&self, said: &str, files: &[&CheckedFile]) -> String {
        let contents: BTreeMap<&str, &str> = files
            .iter()
            .map(|file| (file.path.as_str(), file.content.as_str()))
            .collect();
        let read = (&self.built_with, said, contents);
        sha512_hex(format!("{read:?}").as_bytes())
    }
}
