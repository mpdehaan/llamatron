// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window, by which the check says what a change changes of what a person sees: what the window's
//! tests described, and the pictures the tours of its page took, each in a folder named for the digest of what its
//! tests read; and which of the folders are main's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

use llamatron_checks::command_line::MISUSED;

use crate::constants::records::{OF_MAIN, PICTURES_FOR_PROGRAM, RUN_WALKS, TAKEN_PICTURES};
use crate::program_output::run_shown;
use crate::record_comparison::{compare_descriptions, compare_pictures};
use crate::record_names::PICTURES_VARIABLE;
use crate::recorded_passes::forget_passes;
use crate::shared_records::{name_of, SharedRecords};
use crate::shell_command::repository;
use crate::test_times::{exit_code, problem_at};
use crate::text::{
    MSG_NO_PICTURES_OF_MAIN, MSG_NO_RECORD_OF_MAIN, MSG_PICTURES_TAKEN, MSG_WINDOW_SAME,
};

/// The record of the window as the files of a copy of the repository are now: the digest of what its tests read, and,
/// where the page itself has changed, the digest of what the tours read, which then take pictures.
pub(crate) struct WindowRecord {
    records: SharedRecords,
    copy: PathBuf,
    tests_digest: String,
    tours_digest: Option<String>,
}

impl WindowRecord {
    pub(crate) fn new(
        records: SharedRecords,
        copy: &Path,
        tests_digest: &str,
        tours_digest: Option<&str>,
    ) -> WindowRecord {
        WindowRecord {
            records,
            copy: copy.to_path_buf(),
            tests_digest: tests_digest.to_string(),
            tours_digest: tours_digest.map(str::to_string),
        }
    }

    /// Make the folders that the window's tests and the tours write into, and delete those that neither main nor any
    /// copy of the repository uses. Where a folder is not there, none of its tests counts as passed, so that each writes
    /// into it.
    pub(crate) fn make_folders(&self) -> Result<(), String> {
        let _lock = self.records.lock()?;
        let mut folders = vec![self.descriptions()];
        folders.extend(self.pictures());
        self.records.save_uses_of(&self.copy, &folders)?;
        let digests = [&self.tests_digest].into_iter().chain(&self.tours_digest);
        for (digest, folder) in digests.zip(&folders) {
            if !folder.exists() {
                forget_passes(digest)?;
                fs::create_dir_all(folder).map_err(problem_at(folder.display()))?;
            }
        }
        let of_main = MainRecord::read(&self.records).map(|main| main.folders());
        self.records.delete_unused(&of_main.unwrap_or_default())
    }

    fn descriptions(&self) -> PathBuf {
        self.records.descriptions(&self.tests_digest)
    }

    fn pictures(&self) -> Option<PathBuf> {
        let digest = self.tours_digest.as_deref()?;
        Some(self.records.pictures(digest))
    }

    /// Say where the tours of this run save their pictures.
    pub(crate) fn say_pictures(&self) {
        if let Some(folder) = self.pictures() {
            println!("{MSG_PICTURES_TAKEN}{}", folder.display());
        }
    }

    /// Say what the window shows that main's does not.
    pub(crate) fn compare_with_main(&self) -> Result<(), String> {
        let _lock = self.records.lock()?;
        let Some(main) = MainRecord::read(&self.records) else {
            println!("{MSG_NO_RECORD_OF_MAIN}");
            return Ok(());
        };
        let own = self.descriptions();
        if main.descriptions == own || compare_descriptions(&main.descriptions, &own) {
            println!("{MSG_WINDOW_SAME}");
        }
        if let Some(own) = self.pictures() {
            main.compare_pictures(&own);
        }
        Ok(())
    }

    /// Make this record main's, once main is the commit it was made of. Where it has no pictures, main's stay those of
    /// the commit they were taken of.
    pub(crate) fn save_as_mains(&self, commit: &str) -> Result<(), String> {
        let _lock = self.records.lock()?;
        let own = self.pictures().filter(|folder| folder.exists());
        let own = own.map(|folder| (folder, commit.to_string()));
        let main = MainRecord {
            descriptions: self.descriptions(),
            pictures: own.or_else(|| MainRecord::read(&self.records)?.pictures),
        };
        main.write(&self.records)
    }
}

/// Which folders are main's: that of the descriptions, and that of the pictures with the commit they were taken of.
struct MainRecord {
    descriptions: PathBuf,
    pictures: Option<(PathBuf, String)>,
}

impl MainRecord {
    /// Main's record; none where none was made, or its descriptions are gone.
    fn read(records: &SharedRecords) -> Option<MainRecord> {
        let folder = records.path();
        let written = fs::read_to_string(folder.join(OF_MAIN)).ok()?;
        let mut lines = written.lines();
        let record = MainRecord {
            descriptions: folder.join(lines.next()?),
            pictures: lines
                .next()
                .and_then(|line| line.split_once(' '))
                .map(|(pictures, commit)| (folder.join(pictures), commit.to_string())),
        };
        Some(record).filter(|record| record.descriptions.exists())
    }

    fn write(&self, records: &SharedRecords) -> Result<(), String> {
        let line = |(folder, commit): &(PathBuf, String)| format!("{} {commit}\n", name_of(folder));
        let pictures = self.pictures.as_ref().map(line).unwrap_or_default();
        let file = records.path().join(OF_MAIN);
        fs::write(
            &file,
            format!("{}\n{pictures}", name_of(&self.descriptions)),
        )
        .map_err(problem_at(file.display()))
    }

    fn folders(self) -> Vec<PathBuf> {
        let pictures = self.pictures.map(|(folder, _)| folder);
        [self.descriptions].into_iter().chain(pictures).collect()
    }

    /// Say which pictures of a record differ from main's, and of which commit main's are.
    fn compare_pictures(&self, own: &Path) {
        match &self.pictures {
            Some((folder, commit)) => compare_pictures((folder, commit), own),
            None => println!("{MSG_NO_PICTURES_OF_MAIN}"),
        }
    }
}

/// Take the pictures of the walks for a program alone: run the program with the folder that contains them after its
/// arguments, then delete it.
pub(crate) fn record_window_for(arguments: &[String]) -> ExitCode {
    let [program, given @ ..] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let make_and_use = || {
        let record = repository().join(PICTURES_FOR_PROGRAM);
        if record.exists() {
            fs::remove_dir_all(&record).map_err(problem_at(record.display()))?;
        }
        let helper = env::current_exe().map_err(problem_at(PICTURES_FOR_PROGRAM))?;
        let mut walks = Command::new(helper);
        run_shown(
            walks
                .args(RUN_WALKS)
                .env(PICTURES_VARIABLE, record.join(TAKEN_PICTURES)),
        )?;
        run_shown(Command::new(program).args(given).arg(&record))?;
        fs::remove_dir_all(&record).map_err(problem_at(record.display()))?;
        Ok(ExitCode::SUCCESS)
    };
    exit_code(make_and_use())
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
