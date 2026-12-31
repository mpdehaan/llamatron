// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The folder in the main checkout of the records of the window, which every copy of the repository shares: the name of
//! each record's folder, which copy uses which of them, and the deletion of those that none uses.

use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::constants::records::{
    DESCRIPTIONS, DIGEST_LENGTH, IN_USE, NEW_IN_USE, PICTURES, RECORDS, RECORDS_LOCK,
};
use crate::records::file_names;
use crate::run_lock::take_lock;
use crate::test_times::problem_at;
use crate::text::MSG_RECORDS_WAIT;
use crate::work_lanes::WorkLanes;

pub(crate) struct SharedRecords {
    main: PathBuf,
}

/// A record's folder, by its name, and the top folder of a copy of the repository that uses it.
struct RecordUse {
    record: String,
    copy: PathBuf,
}

impl SharedRecords {
    pub(crate) fn new(main: &Path) -> SharedRecords {
        SharedRecords {
            main: main.to_path_buf(),
        }
    }

    pub(crate) fn of_this_build() -> SharedRecords {
        SharedRecords::new(WorkLanes::of_this_build().main())
    }

    pub(crate) fn path(&self) -> PathBuf {
        self.main.join(RECORDS)
    }

    /// The folder of what the window's tests describe while the files they read have a digest.
    pub(crate) fn descriptions(&self, tests_digest: &str) -> PathBuf {
        self.record(DESCRIPTIONS, tests_digest)
    }

    /// The folder that the tours save their pictures into while the files they read have a digest.
    pub(crate) fn pictures(&self, tours_digest: &str) -> PathBuf {
        self.record(PICTURES, tours_digest)
    }

    fn record(&self, start: &str, digest: &str) -> PathBuf {
        let digest: String = digest.chars().take(DIGEST_LENGTH).collect();
        self.path().join(format!("{start}{digest}"))
    }

    /// Take the lock that whoever chooses, reads or deletes records has while it does.
    pub(crate) fn lock(&self) -> Result<File, String> {
        take_lock(&self.main, RECORDS_LOCK, MSG_RECORDS_WAIT)
    }

    /// Record that a copy of the repository uses some records, and none that it used before. The caller has the lock
    /// from before this until it has deleted the records that are not used.
    pub(crate) fn save_uses_of(&self, copy: &Path, records: &[PathBuf]) -> Result<(), String> {
        let mut uses = self.uses()?;
        uses.retain(|used| used.copy != copy);
        uses.extend(records.iter().map(|record| RecordUse {
            record: name_of(record),
            copy: copy.to_path_buf(),
        }));
        let line = |used: &RecordUse| format!("{} {}\n", used.record, used.copy.display());
        let lines: String = uses.iter().map(line).collect();
        // Renamed into its place, so that a check that is stopped here leaves the file whole.
        let written = self.path().join(NEW_IN_USE);
        let file = self.path().join(IN_USE);
        fs::write(&written, lines)
            .and_then(|()| fs::rename(&written, &file))
            .map_err(problem_at(file.display()))
    }

    /// Delete each record that is not one of main's and that no copy of the repository uses.
    pub(crate) fn delete_unused(&self, of_main: &[PathBuf]) -> Result<(), String> {
        let uses = self.uses()?;
        for name in file_names(&self.path()) {
            let folder = self.path().join(&name);
            let is_record = name.starts_with(DESCRIPTIONS) || name.starts_with(PICTURES);
            let is_used = of_main.contains(&folder) || uses.iter().any(|used| used.record == name);
            if is_record && !is_used {
                fs::remove_dir_all(&folder).map_err(problem_at(folder.display()))?;
            }
        }
        Ok(())
    }

    /// Which copy uses which record. A copy that is gone uses none.
    fn uses(&self) -> Result<Vec<RecordUse>, String> {
        let file = self.path().join(IN_USE);
        let written = match fs::read_to_string(&file) {
            Err(problem) if problem.kind() == ErrorKind::NotFound => String::new(),
            read => read.map_err(problem_at(file.display()))?,
        };
        let uses = written.lines().filter_map(|line| line.split_once(' '));
        let uses = uses.map(|(record, copy)| RecordUse {
            record: record.to_string(),
            copy: PathBuf::from(copy),
        });
        Ok(uses.filter(|used| used.copy.exists()).collect())
    }
}

/// The name of a record's folder.
pub(crate) fn name_of(record: &Path) -> String {
    let name = record.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::WindowRecord;
    use crate::work_lanes::testing::{test_lanes, LANES};

    /// The digests of the files of the first lane, and of those of the second lane before and after a change.
    mod test_names {
        pub(super) const OF_FIRST: &str = "a1b2c3";
        pub(super) const OF_SECOND_BEFORE: &str = "d4e5f6";
        pub(super) const OF_SECOND: &str = "f7a8b9";
    }
    use test_names::{OF_FIRST, OF_SECOND, OF_SECOND_BEFORE};

    #[test]
    fn a_check_deletes_a_record_once_no_copy_of_the_repository_uses_it() {
        let lanes = test_lanes("records-of-two-lanes");
        let [first, second] = LANES.map(|lane| lanes.worktree(lane));
        let check = |copy: &Path, tests_digest: &str| {
            let records = SharedRecords::new(lanes.main());
            let folder = records.descriptions(tests_digest);
            let record = WindowRecord::new(records, copy, tests_digest, None);
            record.make_folders().expect("the folders are made");
            folder
        };
        let of_first = check(&first, OF_FIRST);
        let replaced = check(&second, OF_SECOND_BEFORE);
        let of_second = check(&second, OF_SECOND);
        let are_there = || [&of_first, &replaced, &of_second].map(|folder| folder.exists());
        assert_eq!(are_there(), [true, false, true]);
        fs::remove_dir_all(&first).expect("the first worktree is removed");
        check(&second, OF_SECOND);
        assert_eq!(are_there(), [false, false, true]);
    }
}
