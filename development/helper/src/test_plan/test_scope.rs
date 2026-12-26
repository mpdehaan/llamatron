// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choice of tests that changed files need, as a filter of cargo-nextest: the tests of each crate changed and of
//! every crate that depends on one, the tests crate by its folders, each named with the crates its tests use in
//! src/tests/folder_crates.txt, and every test for a file that every crate reads.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use llamatron_core::data::Data;
use llamatron_model::file::data::loading::load;

use crate::constants::records::CARGO;
use crate::constants::test_plan::{
    DEPENDENCIES, DEPENDENCY_PATH, PACKAGES, PACKAGE_MANIFEST, PACKAGE_NAME, WORKSPACE_DESCRIPTION,
};
use crate::program_output::output_of;
use crate::text::{ERR_FOLDER_CRATES, ERR_FOLDER_WITHOUT_CRATES};
use crate::workspace::{EXAMPLES, MANIFEST};

/// The crate whose tests use every other, its folder, the file that names its folders, and their table.
const TESTS_CRATE: &str = "llamatron-tests";
const TESTS_FOLDER: &str = "src/tests";
const FOLDERS_FILE: &str = "src/tests/main.rs";
const FOLDER_CRATES: &str = "src/tests/folder_crates.txt";
/// The folders whose files every crate's tests read; the start and the end of the workspace's own files, each crate's
/// manifest and lint settings among them; and the workspace's lock file.
const READ_BY_EVERY_CRATE: [&str; 2] = [EXAMPLES, "src/tests/data"];
const WORKSPACE: &str = "src/";
const SETTINGS_END: &str = ".toml";
const LOCK_FILE: &str = "src/Cargo.lock";
const COMMENT: char = '#';

/// What every test is, as a filter.
pub(super) const EVERY_TEST: &str = "all()";

/// The workspace's crates, and the tests crate's folders.
pub(super) struct TestScope {
    crates: Vec<CrateFolder>,
    /// Each folder of the tests crate, with the crates its tests use.
    folders: Vec<(String, Vec<String>)>,
}

/// A crate, its folder from the top folder, and the workspace's crates it depends on.
struct CrateFolder {
    name: String,
    folder: String,
    uses: Vec<String>,
}

impl TestScope {
    /// The crates and folders of the copy of the repository whose top folder is given.
    pub(super) fn from_repository(top: &Path) -> Result<TestScope, String> {
        let mut cargo = Command::new(CARGO);
        cargo.args(WORKSPACE_DESCRIPTION).current_dir(top);
        let metadata = load(&output_of(&mut cargo)?).map_err(|problem| problem.0)?;
        let read = |file: &str| {
            fs::read_to_string(top.join(file)).map_err(|problem| format!("{file}: {problem}"))
        };
        let crates = read_crates(&metadata, &format!("{}/", top.display()));
        TestScope::new(crates, &read(FOLDERS_FILE)?, &read(FOLDER_CRATES)?)
    }

    /// The scope of some crates, from the text of the tests crate's main file and of its folders' table, refused where
    /// a folder has no line in the table, or a line names no such folder or crate.
    fn new(crates: Vec<CrateFolder>, main_file: &str, table: &str) -> Result<TestScope, String> {
        let modules = main_file
            .lines()
            .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';'));
        let modules: BTreeSet<&str> = modules.collect();
        let lines = table.lines().filter(|line| !line.starts_with(COMMENT));
        let folders: Vec<(String, Vec<String>)> = lines
            .filter_map(|line| {
                let mut words = line.split_whitespace().map(str::to_string);
                Some((words.next()?, words.collect()))
            })
            .collect();
        let listed: BTreeSet<&str> = folders.iter().map(|(folder, _)| folder.as_str()).collect();
        if let Some(folder) = modules.difference(&listed).next() {
            return Err(format!(
                "{FOLDER_CRATES}: {ERR_FOLDER_WITHOUT_CRATES}{folder}"
            ));
        }
        let is_crate = |name: &String| crates.iter().any(|known| known.name == *name);
        let used = folders
            .iter()
            .flat_map(|(_, used)| used)
            .filter(|name| !is_crate(name));
        let unknown = listed
            .difference(&modules)
            .copied()
            .chain(used.map(String::as_str))
            .next();
        if let Some(unknown) = unknown {
            return Err(format!("{FOLDER_CRATES}: {ERR_FOLDER_CRATES}{unknown}"));
        }
        Ok(TestScope { crates, folders })
    }

    /// The tests that some changed files need; none where no test can be affected.
    pub(super) fn filter(&self, changed: &[String]) -> Option<String> {
        if changed.iter().any(|path| is_read_by_every_crate(path)) {
            return Some(EVERY_TEST.to_string());
        }
        let mut crates = BTreeSet::new();
        let mut folders = BTreeSet::new();
        for path in changed {
            match self.tests_folder(path) {
                Some(folder) => folders.insert(folder),
                None => self.crate_of(path).is_some_and(|name| crates.insert(name)),
            };
        }
        let reached = self.dependents(&crates);
        let is_reached = |used: &[String]| used.iter().any(|name| reached.contains(name.as_str()));
        let is_whole = crates.remove(TESTS_CRATE);
        let run = self
            .folders
            .iter()
            .filter(|(_, used)| is_whole || is_reached(used));
        folders.extend(run.map(|(folder, _)| folder.as_str()));
        let crates = joined(&crates, |name| format!("rdeps(={name})"));
        let folders = joined(&folders, |folder| format!("test(/^{folder}::/)"));
        let crates = crates.map(|terms| format!("(({terms}) - package(={TESTS_CRATE}))"));
        let folders = folders.map(|terms| format!("(package(={TESTS_CRATE}) & ({terms}))"));
        let terms: Vec<String> = crates.into_iter().chain(folders).collect();
        (!terms.is_empty()).then(|| terms.join(" | "))
    }

    /// The folder of the tests crate that a path is in.
    fn tests_folder(&self, path: &str) -> Option<&str> {
        let folders = self.folders.iter().map(|(folder, _)| folder.as_str());
        folders
            .into_iter()
            .find(|folder| is_under(path, &format!("{TESTS_FOLDER}/{folder}")))
    }

    /// The crate a path is in: the one of the longest folder that contains it.
    fn crate_of(&self, path: &str) -> Option<&str> {
        let around = self
            .crates
            .iter()
            .filter(|known| is_under(path, &known.folder));
        around
            .max_by_key(|known| known.folder.len())
            .map(|known| known.name.as_str())
    }

    /// Some crates and every crate that depends on one of them.
    fn dependents<'a>(&'a self, crates: &BTreeSet<&'a str>) -> BTreeSet<&'a str> {
        let mut reached = crates.clone();
        loop {
            let uses_one = |known: &&CrateFolder| {
                known
                    .uses
                    .iter()
                    .any(|name| reached.contains(name.as_str()))
            };
            let more: BTreeSet<&str> = self
                .crates
                .iter()
                .filter(uses_one)
                .map(|known| known.name.as_str())
                .collect();
            if more.is_subset(&reached) {
                return reached;
            }
            reached.extend(more);
        }
    }
}

/// The workspace's crates in what cargo says of it, their folders read from the top folder's path on.
fn read_crates(metadata: &Data, top: &str) -> Vec<CrateFolder> {
    let text = |data: &Data, key: &str| {
        data.get(key)
            .and_then(Data::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let packages = metadata.get(PACKAGES).map(Data::items).unwrap_or_default();
    let read = |package: &Data| {
        let used = package
            .get(DEPENDENCIES)
            .map(Data::items)
            .unwrap_or_default();
        let in_workspace = used.iter().filter(|used| {
            used.get(DEPENDENCY_PATH)
                .is_some_and(|path| !path.is_null())
        });
        let manifest = text(package, PACKAGE_MANIFEST);
        let folder = manifest.trim_start_matches(top).trim_end_matches(MANIFEST);
        CrateFolder {
            name: text(package, PACKAGE_NAME),
            folder: folder.trim_end_matches('/').to_string(),
            uses: in_workspace.map(|used| text(used, PACKAGE_NAME)).collect(),
        }
    };
    packages.iter().map(read).collect()
}

/// Whether a path is one of the files that every crate's tests read, or that say how every crate is built.
fn is_read_by_every_crate(path: &str) -> bool {
    let is_setting = path.starts_with(WORKSPACE) && path.ends_with(SETTINGS_END);
    is_setting
        || path == LOCK_FILE
        || READ_BY_EVERY_CRATE
            .iter()
            .any(|folder| is_under(path, folder))
}

/// Whether a path is a file or folder itself, or is in that folder.
pub(super) fn is_under(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// A filter's term for each name, any of which a test may meet; none where there is no name.
fn joined(names: &BTreeSet<&str>, term: impl Fn(&str) -> String) -> Option<String> {
    let terms: Vec<String> = names.iter().map(|name| term(name)).collect();
    (!terms.is_empty()).then(|| terms.join("|"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN_FILE: &str = "mod playing;\nmod wizard;\npub(crate) mod support;\n";
    const TABLE: &str = "# A comment.\nplaying llamatron-engine\nwizard llamatron-model\n";

    /// A workspace of a model, an engine that uses it, a tool that uses neither, and the tests crate.
    fn scope(table: &str) -> Result<TestScope, String> {
        let crates = [
            ("llamatron-model", "src/model", &[][..]),
            ("llamatron-engine", "src/engine", &["llamatron-model"]),
            ("llamatron-engine-tool", "src/engine/tool", &[]),
            (
                TESTS_CRATE,
                TESTS_FOLDER,
                &["llamatron-model", "llamatron-engine"],
            ),
        ];
        let crates = crates.map(|(name, folder, uses)| CrateFolder {
            name: name.to_string(),
            folder: folder.to_string(),
            uses: uses.iter().map(ToString::to_string).collect(),
        });
        TestScope::new(crates.into(), MAIN_FILE, table)
    }

    #[test]
    fn a_change_runs_the_tests_of_its_crate_of_those_that_depend_on_it_and_of_the_folders_that_use_them(
    ) {
        let scope = scope(TABLE).expect("the table names every folder");
        let every = Some(EVERY_TEST);
        for (path, filter) in [
            ("src/engine/src/lib.rs", Some("((rdeps(=llamatron-engine)) - package(=llamatron-tests)) | (package(=llamatron-tests) & (test(/^playing::/)))")),
            ("src/model/src/lib.rs", Some("((rdeps(=llamatron-model)) - package(=llamatron-tests)) | (package(=llamatron-tests) & (test(/^playing::/)|test(/^wizard::/)))")),
            ("src/engine/tool/src/main.rs", Some("((rdeps(=llamatron-engine-tool)) - package(=llamatron-tests))")),
            ("src/tests/wizard/traits.rs", Some("(package(=llamatron-tests) & (test(/^wizard::/)))")),
            ("src/tests/support/mod.rs", Some("(package(=llamatron-tests) & (test(/^playing::/)|test(/^wizard::/)))")),
            ("examples/learning/08_tie.yml", every),
            ("src/tests/data/pages/kit.yml", every),
            ("src/engine/clippy.toml", every),
            ("src/Cargo.lock", every),
            ("development/scripts/commit.sh", None),
        ] {
            assert_eq!(scope.filter(&[path.to_string()]).as_deref(), filter, "{path}");
        }
    }

    #[test]
    fn a_table_without_a_folder_or_with_an_unknown_name_is_refused_with_that_name() {
        for (table, name) in [
            ("playing llamatron-engine\n", " wizard"),
            ("playing llamatron-engine\nwizard\nsynths\n", " synths"),
            (
                "playing llamatron-engine\nwizard llamatron-songs\n",
                "llamatron-songs",
            ),
        ] {
            let refused = scope(table).err().unwrap_or_default();
            assert!(
                refused.starts_with(FOLDER_CRATES) && refused.ends_with(name),
                "{refused}"
            );
        }
    }
}
