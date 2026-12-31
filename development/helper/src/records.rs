// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window, by which the check says what a change changes of what a person sees: what the window's
//! tests described, and the pictures the walks of its page took, each in a folder named for the digest of what its
//! tests read; and which of the folders are main's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

use llamatron_checks::command_line::MISUSED;
use llamatron_ux::window::constants::PICTURES_VARIABLE;

use crate::constants::records::{
    DESCRIPTIONS, DIGEST_LENGTH, OF_MAIN, PICTURES, PICTURES_FOR_PROGRAM, PICTURES_OF_ASKED_WALKS,
    RECORDS, RUN_WALKS, TAKEN_PICTURES,
};
use crate::program_output::run_shown;
use crate::record_comparison::{compare_descriptions, compare_pictures};
use crate::recorded_passes::forget_passes;
use crate::shell_command::repository;
use crate::test_times::{exit_code, problem_at};
use crate::text::{
    MSG_NO_PICTURES_OF_MAIN, MSG_NO_RECORD_OF_MAIN, MSG_PICTURES_TAKEN, MSG_WINDOW_SAME,
};
use crate::work_lanes::WorkLanes;

/// The record of the window as the files are now: the digest of what its tests read, and, where the page itself has
/// changed, the folder of its pictures.
pub(crate) struct WindowRecord {
    tests_digest: String,
    pictures: Option<PictureFolder>,
}

/// Where the pictures that the walks take go. Those of asked walks are only some of the pictures, so they have a folder
/// apart from the records, which a whole check takes as complete.
pub(crate) enum PictureFolder {
    TakenOnce(PathBuf),
    ReplacedByEachRun(PathBuf),
}

impl PictureFolder {
    pub(crate) fn of_record(walks_digest: &str) -> PictureFolder {
        PictureFolder::TakenOnce(record_folder(PICTURES, walks_digest))
    }

    pub(crate) fn of_asked_walks(top: &Path) -> PictureFolder {
        PictureFolder::ReplacedByEachRun(top.join(PICTURES_OF_ASKED_WALKS))
    }

    fn path(&self) -> &Path {
        match self {
            PictureFolder::TakenOnce(path) | PictureFolder::ReplacedByEachRun(path) => path,
        }
    }

    fn lacks_pictures(&self) -> bool {
        match self {
            PictureFolder::TakenOnce(path) => !path.exists(),
            PictureFolder::ReplacedByEachRun(_) => true,
        }
    }
}

impl WindowRecord {
    pub(crate) fn new(tests_digest: &str, pictures: Option<PictureFolder>) -> WindowRecord {
        WindowRecord {
            tests_digest: tests_digest.to_string(),
            pictures,
        }
    }

    /// Make the folder that the window's tests write into. Where it is not there, no test counts as passed, so that
    /// each writes what it describes.
    pub(crate) fn make_folder(&self) -> Result<(), String> {
        let folder = descriptions_folder(&self.tests_digest);
        if !folder.exists() {
            forget_passes(&self.tests_digest)?;
            fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
        }
        Ok(())
    }

    /// Whether the walks of this run are to take pictures.
    pub(crate) fn lacks_pictures(&self) -> bool {
        self.pictures
            .as_ref()
            .is_some_and(PictureFolder::lacks_pictures)
    }

    /// The variable, as a shell reads it, that gives the walks the folder in a run's own that they write pictures into.
    pub(crate) fn picture_variable(&self, run_folder: &Path) -> String {
        let folder = run_folder.join(TAKEN_PICTURES);
        format!("'{PICTURES_VARIABLE}={}'", folder.display())
    }

    /// Move the pictures that the walks took in a run that passed into their folder, in place of those there.
    pub(crate) fn take_pictures(&self, run_folder: &Path) -> Result<(), String> {
        let taken = run_folder.join(TAKEN_PICTURES);
        let Some(folder) = self.pictures.as_ref().filter(|_| taken.exists()) else {
            return Ok(());
        };
        let path = folder.path();
        if path.exists() {
            fs::remove_dir_all(path).map_err(problem_at(path.display()))?;
        }
        fs::rename(&taken, path).map_err(problem_at(path.display()))?;
        println!("{MSG_PICTURES_TAKEN}{}", path.display());
        Ok(())
    }

    /// Say what the window shows that main's does not, and delete the records that are neither main's nor this one.
    pub(crate) fn compare_with_main(&self) -> Result<(), String> {
        let Some(main) = MainRecord::read() else {
            println!("{MSG_NO_RECORD_OF_MAIN}");
            return Ok(());
        };
        let (mains, own) = (main.descriptions(), descriptions_folder(&self.tests_digest));
        if mains == own || compare_descriptions(&mains, &own) {
            println!("{MSG_WINDOW_SAME}");
        }
        if let Some(own) = &self.pictures {
            main.compare_pictures(own.path());
        }
        self.delete_replaced(&main)
    }

    /// Delete the folders of every record but main's and this one.
    fn delete_replaced(&self, main: &MainRecord) -> Result<(), String> {
        let mut needed = vec![main.descriptions(), descriptions_folder(&self.tests_digest)];
        needed.extend(main.pictures());
        needed.extend(self.pictures.iter().map(|own| own.path().to_path_buf()));
        let records = records_folder();
        for name in file_names(&records) {
            let folder = records.join(&name);
            let is_of_record = name.starts_with(DESCRIPTIONS) || name.starts_with(PICTURES);
            if is_of_record && !needed.contains(&folder) {
                fs::remove_dir_all(&folder).map_err(problem_at(folder.display()))?;
            }
        }
        Ok(())
    }

    /// Make this record main's, once main is the commit it was made of. Where it has no pictures, main's stay those of
    /// the commit they were taken of.
    pub(crate) fn save_as_mains(&self, commit: &str) -> Result<(), String> {
        let name_of = |folder: &Path| {
            let name = folder.file_name().unwrap_or_default();
            name.to_string_lossy().into_owned()
        };
        let own = self.pictures.as_ref().map(PictureFolder::path);
        let own = own.filter(|folder| folder.exists());
        let own = own.map(|folder| (name_of(folder), commit.to_string()));
        let main = MainRecord {
            descriptions: name_of(&descriptions_folder(&self.tests_digest)),
            pictures: own.or_else(|| MainRecord::read()?.pictures),
        };
        main.write()
    }
}

/// Which folders are main's: that of the descriptions, and that of the pictures with the commit they were taken of.
struct MainRecord {
    descriptions: String,
    pictures: Option<(String, String)>,
}

impl MainRecord {
    /// Main's record; none where none was made, or its descriptions are gone.
    fn read() -> Option<MainRecord> {
        let written = fs::read_to_string(records_folder().join(OF_MAIN)).ok()?;
        let mut lines = written.lines();
        let record = MainRecord {
            descriptions: lines.next()?.to_string(),
            pictures: lines
                .next()
                .and_then(|line| line.split_once(' '))
                .map(|(folder, commit)| (folder.to_string(), commit.to_string())),
        };
        Some(record).filter(|record| record.descriptions().exists())
    }

    fn write(&self) -> Result<(), String> {
        let line = |(folder, commit): &(String, String)| format!("{folder} {commit}\n");
        let pictures = self.pictures.as_ref().map(line).unwrap_or_default();
        let file = records_folder().join(OF_MAIN);
        fs::write(&file, format!("{}\n{pictures}", self.descriptions))
            .map_err(problem_at(file.display()))
    }

    fn descriptions(&self) -> PathBuf {
        records_folder().join(&self.descriptions)
    }

    fn pictures(&self) -> Option<PathBuf> {
        let (folder, _) = self.pictures.as_ref()?;
        Some(records_folder().join(folder))
    }

    /// Say which pictures of a record differ from main's, and of which commit main's are.
    fn compare_pictures(&self, own: &Path) {
        match &self.pictures {
            Some((folder, commit)) => {
                compare_pictures((&records_folder().join(folder), commit), own);
            }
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

/// The folder in the main checkout, which every worktree shares, of all the records.
fn records_folder() -> PathBuf {
    WorkLanes::of_this_build().main().join(RECORDS)
}

/// The folder that the window's tests write into while the files they read have a digest.
pub(crate) fn descriptions_folder(tests_digest: &str) -> PathBuf {
    record_folder(DESCRIPTIONS, tests_digest)
}

fn record_folder(start: &str, digest: &str) -> PathBuf {
    let digest: String = digest.chars().take(DIGEST_LENGTH).collect();
    records_folder().join(format!("{start}{digest}"))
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
