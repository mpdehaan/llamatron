// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window, by which a change is shown to change nothing a person sees, made of the code in the
//! folder the helper runs in: every window test's descriptions and engine requests, and the tours' picture of every
//! stop.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use llamatron_checks::command_line::MISUSED;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_ux::window::constants::{PICTURES_VARIABLE, RECORD_VARIABLE};

use crate::constants::records::{
    CARGO, DESCRIPTIONS, MAKE_RECORD, PICTURES, RECORDS, TESTS_LOG, TOURS, TOURS_LOG, WINDOW_TESTS,
};
use crate::constants::test_plan::MAKE;
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::run_shown;
use crate::record_folders::{delete_record, newest_commit, RecordFolders, RecordName};
use crate::test_times::{exit_code, problem_at};
use crate::text::{
    ERR_MAIN_CHANGED, ERR_NO_RECORD_OF_MAIN, MSG_RECORDED, MSG_RECORD_FAILED, MSG_RECORD_IS_IN,
};
use crate::work_lanes::WorkLanes;

/// Record the code in the folder the helper runs in, as the record of main or of the branch, whichever it is.
pub(crate) fn record_window(arguments: &[String]) -> ExitCode {
    if !arguments.is_empty() {
        return ExitCode::from(MISUSED);
    }
    let folders = RecordFolders::of_this_build();
    let record = make_record(&folders, Path::new("."), run_window_tests);
    exit_code(record.map(|record| print_place(&record)))
}

/// Record main's newest commit where neither main nor the branch has a record of it.
pub(crate) fn record_main(arguments: &[String]) -> ExitCode {
    if !arguments.is_empty() {
        return ExitCode::from(MISUSED);
    }
    exit_code(record_of_main().map(|record| print_place(&record)))
}

/// Make a record for a program alone: run the program with the record's folder after its arguments, then delete it.
pub(crate) fn record_window_for(arguments: &[String]) -> ExitCode {
    let [program, given @ ..] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let make_and_use = || {
        let record = RecordFolders::of_this_build().start();
        let record = record.map_err(problem_at(RECORDS))?;
        run_window_tests(&record)?;
        run_shown(Command::new(program).args(given).arg(&record))?;
        delete_record(&record).map_err(problem_at(record.display()))?;
        Ok(ExitCode::SUCCESS)
    };
    exit_code(make_and_use())
}

/// Print where a record is.
fn print_place(record: &Path) -> ExitCode {
    let path = [(fill::PATH, record.display().to_string().into())];
    println!("{}", named(MSG_RECORD_IS_IN, &path));
    ExitCode::SUCCESS
}

/// Make a record of the code in a folder by what runs its tests into the record's own folder, and let it replace the
/// last one of main or of the branch; where the tests fail, every other record stays.
fn make_record(
    folders: &RecordFolders,
    code: &Path,
    run_tests: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let main_commit = newest_commit(code, MAIN_BRANCH)?;
    let reused = folders.of_main_at(&main_commit);
    reused.map_err(problem_at(RECORDS))?;
    let name = RecordName::from_code(code)?;
    let started = folders.start().map_err(problem_at(RECORDS))?;
    run_tests(&started)?;
    let name = name.once_made(&RecordName::from_code(code)?);
    let name = name.ok_or_else(|| main_changed(code))?;
    let record = folders.finish(&started, &name);
    record.map_err(problem_at(RECORDS))
}

/// The record of main's newest commit: the one there is, the branch's where main is now its commit, or a new one, made
/// in the main checkout by its own makefile, unless the code there is not main's.
fn record_of_main() -> Result<PathBuf, String> {
    let (lanes, folders) = (WorkLanes::of_this_build(), RecordFolders::of_this_build());
    let main_checkout = lanes.main();
    let commit = newest_commit(main_checkout, MAIN_BRANCH)?;
    let record = || folders.of_main_at(&commit).map_err(problem_at(RECORDS));
    if let Some(record) = record()? {
        return Ok(record);
    }
    if !is_at_main(main_checkout)? {
        return Err(main_changed(main_checkout));
    }
    let mut make = Command::new(MAKE);
    run_shown(make.args(MAKE_RECORD).current_dir(main_checkout))?;
    record()?.ok_or_else(|| ERR_NO_RECORD_OF_MAIN.to_string())
}

/// Whether a record of the code in a folder is one of main's newest commit.
fn is_at_main(code: &Path) -> Result<bool, String> {
    let main = RecordName::Main(newest_commit(code, MAIN_BRANCH)?);
    Ok(RecordName::from_code(code)? == main)
}

/// Why the code in a folder makes no record of main.
fn main_changed(code: &Path) -> String {
    let path = [(fill::PATH, code.display().to_string().into())];
    named(ERR_MAIN_CHANGED, &path)
}

/// Run the window's tests and its tours, which write a record into a folder, and say how much it contains; an error
/// that names the log of those that failed.
fn run_window_tests(record: &Path) -> Result<(), String> {
    let failed = run_tests_and_tours(record);
    if let Some(log) = failed.map_err(problem_at(record.display()))? {
        let file = [(fill::FILE, log.display().to_string().into())];
        return Err(named(MSG_RECORD_FAILED, &file));
    }
    let tests = file_names(&record.join(DESCRIPTIONS)).len();
    let pictures = pictures(&record.join(PICTURES)).len();
    println!("{}", sizes(MSG_RECORDED, tests, pictures));
    Ok(())
}

/// Run the window's tests, then its tours; the log of the run that failed, none where both passed.
fn run_tests_and_tours(folder: &Path) -> std::io::Result<Option<PathBuf>> {
    let helper = std::env::current_exe()?;
    let runs = [
        (
            Path::new(CARGO),
            &WINDOW_TESTS[..],
            RECORD_VARIABLE,
            DESCRIPTIONS,
            TESTS_LOG,
        ),
        (&helper, &TOURS[..], PICTURES_VARIABLE, PICTURES, TOURS_LOG),
    ];
    for (program, arguments, variable, part, log) in runs {
        let log = folder.join(log);
        let mut command = Command::new(program);
        command.args(arguments).env(variable, folder.join(part));
        if !is_recorded(&mut command, &log)? {
            return Ok(Some(log));
        }
    }
    Ok(None)
}

/// Whether a run of the tests passed, everything it printed written to its log.
fn is_recorded(command: &mut Command, log: &Path) -> std::io::Result<bool> {
    let file = fs::File::create(log)?;
    let errors = file.try_clone()?;
    let status = command
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(errors))
        .status()?;
    Ok(status.success())
}

/// A message filled with a record's counts of tests and of pictures.
pub(crate) fn sizes(template: &str, tests: usize, pictures: usize) -> String {
    named(
        template,
        &[(fill::COUNT, tests.into()), (fill::TOTAL, pictures.into())],
    )
}

/// The names of the files in a folder; none where it cannot be read.
pub(crate) fn file_names(folder: &Path) -> BTreeSet<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return BTreeSet::new();
    };
    entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Every picture of a record, by its path inside the folder: one folder a tour, a picture a stop.
pub(crate) fn pictures(folder: &Path) -> BTreeSet<PathBuf> {
    file_names(folder)
        .into_iter()
        .flat_map(|tour| {
            file_names(&folder.join(&tour))
                .into_iter()
                .map(move |stop| Path::new(&tour).join(stop))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::constants::records::HEAD;
    use crate::constants::worktrees::BRANCHES;
    use crate::shell_command::testing::{commit_once, run_git, test_repository};
    use crate::workspace::PROGRAM_SOURCE;

    /// The one file of a test's record of descriptions, and the two folders of every record.
    const DESCRIBED: &str = "descriptions/a_test";
    const FOLDERS: [&str; 2] = [DESCRIPTIONS, PICTURES];

    /// A main checkout with main in it, on a branch that has one commit more, and the folders of its records.
    struct Checkout {
        top: PathBuf,
        folders: RecordFolders,
    }

    impl Checkout {
        fn new(name: &str) -> Checkout {
            let top = test_repository(name);
            fs::write(top.join(".git/info/exclude"), "scratch\n").expect("scratch/ is ignored");
            commit_once(&top);
            let to_a_new_branch = ["switch", "-q", "-c", "a-lane"];
            run_git(&top, &to_a_new_branch);
            commit_once(&top);
            let folders = RecordFolders::new(&top);
            Checkout { top, folders }
        }

        fn commit_of(&self, branch: &str) -> String {
            newest_commit(&self.top, branch).expect("the branch has a commit")
        }

        /// Record the code as it is, a text in place of what the window's tests write; the name of the record's folder.
        fn record(&self, text: &str) -> String {
            let run_tests = |record: &Path| {
                fs::write(record.join(DESCRIBED), text).map_err(problem_at(DESCRIBED))
            };
            let record = make_record(&self.folders, &self.top, run_tests);
            let record = record.expect("the record is made");
            let name = record.file_name().unwrap_or_default();
            name.to_string_lossy().into_owned()
        }

        /// Make a folder among the records, with the folders named in it.
        fn make_folder(&self, name: &str, folders: &[&str]) {
            for folder in folders {
                let folder = self.top.join(RECORDS).join(name).join(folder);
                fs::create_dir_all(folder).expect("the folder is made");
            }
        }

        /// What the folder of the records contains.
        fn records(&self) -> Vec<String> {
            let names = file_names(&self.top.join(RECORDS));
            names.into_iter().collect()
        }

        /// The text that a record contains.
        fn text_of(&self, record: &str) -> String {
            let described = self.top.join(RECORDS).join(record).join(DESCRIBED);
            fs::read_to_string(described).unwrap_or_default()
        }

        /// Move main to the branch's commit, as a landing does; main's record then.
        fn land(&self) -> Option<PathBuf> {
            let main = format!("{BRANCHES}{MAIN_BRANCH}");
            run_git(&self.top, &["update-ref", &main, HEAD]);
            let commit = self.commit_of(MAIN_BRANCH);
            self.folders.of_main_at(&commit).expect("it is read")
        }
    }

    #[test]
    fn a_whole_record_deletes_the_last_of_the_branch_and_what_was_left_and_nothing_but_records() {
        let checkout = Checkout::new("records-replaced");
        let main = format!("main_{}", checkout.commit_of(MAIN_BRANCH));
        // No process has a number as high as the last one's.
        let replaced = ["branch_0a1b2c3d4", "lane_run339", "unfinished_999999999"];
        let (noted, pictured, linked) = ("with_a_note", "pictures_alone", "branch_linked");
        for record in [&main, noted].iter().chain(&replaced) {
            checkout.make_folder(record, &FOLDERS);
        }
        checkout.make_folder(pictured, &[PICTURES]);
        let records = checkout.top.join(RECORDS);
        let log = "lane_check.log";
        for file in ["with_a_note/note.txt", log] {
            fs::write(records.join(file), "a note").expect("the file is written");
        }
        checkout.make_folder("../mockups", &FOLDERS);
        let outside = checkout.top.join("scratch/mockups");
        symlink(&outside, records.join(linked)).expect("the link is made");
        let branch = checkout.record("the new one's");
        assert_eq!(branch, format!("branch_{}", checkout.commit_of(HEAD)));
        let stay = [&branch, linked, log, &main, pictured, noted];
        assert_eq!(checkout.records(), stay);
        assert_eq!(file_names(&outside).len(), FOLDERS.len());
    }

    #[test]
    fn a_record_whose_tests_fail_leaves_the_last_one_and_the_next_whole_one_deletes_what_it_left() {
        let checkout = Checkout::new("records-failed");
        let (older, newer) = ("the older one's", "the newer one's");
        let last = checkout.record(older);
        let fail = |_: &Path| Err("the tests failed".to_string());
        assert!(make_record(&checkout.folders, &checkout.top, fail).is_err());
        assert_eq!(checkout.text_of(&last), older);
        let next = checkout.record(newer);
        assert_eq!(checkout.records(), [next.as_str()]);
        assert_eq!(checkout.text_of(&next), newer);
    }

    #[test]
    fn the_branchs_record_becomes_mains_once_main_is_its_commit_with_a_document_changed() {
        let checkout = Checkout::new("records-reused");
        let before = format!("main_{}", checkout.commit_of(MAIN_BRANCH));
        checkout.make_folder(&before, &FOLDERS);
        fs::write(checkout.top.join("README.md"), "a change").expect("the file is written");
        let recorded = "the branch's";
        checkout.record(recorded);
        checkout.land();
        let main = format!("main_{}", checkout.commit_of(HEAD));
        assert_eq!(checkout.records(), [main.as_str()]);
        assert_eq!(checkout.text_of(&main), recorded);
        assert_eq!(is_at_main(&checkout.top), Ok(true));
    }

    #[test]
    fn a_record_of_code_with_changes_never_becomes_mains() {
        let checkout = Checkout::new("records-changed");
        let source = checkout.top.join(PROGRAM_SOURCE);
        fs::create_dir_all(&source).expect("the folder is made");
        fs::write(source.join("lib.rs"), "a change").expect("the file is written");
        let changed = checkout.record("the changed code's");
        let commit = checkout.commit_of(HEAD);
        assert_eq!(changed, format!("branch_{commit}_changed"));
        assert_eq!(checkout.land(), None);
        assert_eq!(checkout.records(), [changed]);
        assert_eq!(is_at_main(&checkout.top), Ok(false));
    }
}
