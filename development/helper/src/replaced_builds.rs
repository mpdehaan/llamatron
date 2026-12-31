// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Deletes the builds of llamatron's own crates and of the trials that a newer build of the same thing replaced, which
//! cargo never deletes: for each crate the newest is left of each name, set of features, profile and target. The outside
//! libraries change only with their versions, and are not deleted.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::SystemTime;

use llamatron_checks::command_line::MISUSED;
use serde_json::{from_str, Value};

use crate::constants::builds::{
    BUILDS, COMPILE_LOCKS, FINGERPRINT, FINGERPRINT_END, OWN_PACKAGE, SAVED_FOR_NEXT, SCRIPT_RUN,
    TRIAL_BUILDS, WHAT_IT_IS,
};
use crate::folder_sizes::{gigabytes, whole_size};
use crate::shell_command::repository;
use crate::test_times::{exit_code, problem_at};
use crate::text::{MSG_BUILDS_DELETED, MSG_NO_BUILD_REPLACED};
use crate::work_lanes::WorkLanes;
use crate::workspace::{BUILD_OUTPUT, PROGRAM_SOURCE};

/// One build of a crate: its folder, what it is, when it was made, and the name of its crate as cargo writes it.
struct CrateBuild {
    folder: PathBuf,
    identity: String,
    made: SystemTime,
    name: String,
}

/// Delete the replaced builds of a profile, or of every one, and say how much that was.
pub(crate) fn prune_builds(arguments: &[String]) -> ExitCode {
    let profile = match arguments {
        [] => None,
        [profile] => Some(profile.as_str()),
        _ => return ExitCode::from(MISUSED),
    };
    let deleted = delete_replaced_builds(&repository(), profile);
    exit_code(deleted.map(|said| {
        println!(
            "{}",
            said.unwrap_or_else(|| MSG_NO_BUILD_REPLACED.to_string())
        );
        ExitCode::SUCCESS
    }))
}

/// Delete the replaced builds of a profile, or of every one, of a copy of the repository, and those of the trials in
/// every profile, since a trial may be built in another than the check is; what is said of them, where there were any.
pub(crate) fn delete_replaced_builds(
    top: &Path,
    profile: Option<&str>,
) -> Result<Option<String>, String> {
    let of_trials = WorkLanes::of_this_build().main().join(TRIAL_BUILDS);
    let mut folders = profile_folders(&own_builds(top), profile);
    folders.extend(profile_folders(&of_trials, None));
    let mut replaced = Vec::new();
    // The locks are released where the function ends, once everything is deleted.
    let mut locks = Vec::new();
    for folder in folders {
        let Some(taken) = lock_against_compiles(&folder)? else {
            continue;
        };
        locks.extend(taken);
        let (left, older) = newest_of_each(builds_in(&folder));
        replaced.extend(older.into_iter().map(|build| build.folder));
        replaced.extend(replaced_saved(&folder.join(SAVED_FOR_NEXT), &left));
    }
    if replaced.is_empty() {
        return Ok(None);
    }
    let size = gigabytes(whole_size(&replaced)?);
    for folder in &replaced {
        fs::remove_dir_all(folder).map_err(problem_at(folder.display()))?;
    }
    Ok(Some(format!(
        "{MSG_BUILDS_DELETED}{}, {size}",
        replaced.len()
    )))
}

/// Take cargo's locks of the folder of a profile, so that nothing is compiled into it until they are dropped; none
/// where something is being compiled into it now.
fn lock_against_compiles(profile: &Path) -> Result<Option<Vec<File>>, String> {
    let mut locks = Vec::new();
    for path in COMPILE_LOCKS.map(|name| profile.join(name)) {
        if !path.is_file() {
            continue;
        }
        let file = File::open(&path).map_err(problem_at(path.display()))?;
        match file.try_lock() {
            Ok(()) => locks.push(file),
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(problem)) => return Err(problem_at(path.display())(problem)),
        }
    }
    Ok(Some(locks))
}

/// The folders of builds in a copy of the repository that can each be deleted alone, the programs that were built left
/// where they are.
pub(crate) fn deletable_folders(top: &Path) -> Vec<PathBuf> {
    let built = [own_builds(top), top.join(TRIAL_BUILDS)];
    let profiles = built
        .iter()
        .flat_map(|folder| profile_folders(folder, None));
    profiles
        .flat_map(|profile| [BUILDS, SAVED_FOR_NEXT].map(|name| profile.join(name)))
        .collect()
}

fn own_builds(top: &Path) -> PathBuf {
    top.join(PROGRAM_SOURCE).join(BUILD_OUTPUT)
}

/// The folders of a profile, or of every one, under the folder that cargo builds into: beside each other, and in the
/// folder of a target, of the lint or of a trial's own copy of the workspace.
fn profile_folders(built: &Path, profile: Option<&str>) -> Vec<PathBuf> {
    let beside = folders_in(built);
    let inside: Vec<PathBuf> = beside
        .iter()
        .flat_map(|folder| folders_in(folder))
        .collect();
    let is_asked = |folder: &PathBuf| {
        let has_name = |name: &str| folder.file_name().is_some_and(|own| own == name);
        folder.join(BUILDS).is_dir() && profile.is_none_or(has_name)
    };
    beside.into_iter().chain(inside).filter(is_asked).collect()
}

/// Every build of llamatron's own crates and of the trials' in the folder of a profile. A trial's crate has a name of
/// its own, and is known by what cargo saves of it for the next compile, which it does for no outside library.
fn builds_in(profile: &Path) -> Vec<CrateBuild> {
    let saved = folders_in(&profile.join(SAVED_FOR_NEXT));
    let saved: BTreeSet<String> = saved.iter().filter_map(|path| saved_crate(path)).collect();
    let is_own = |folder: &PathBuf| {
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with(OWN_PACKAGE) || saved.contains(&name.replace('-', "_"))
    };
    let packages = folders_in(&profile.join(BUILDS)).into_iter().filter(is_own);
    let builds = packages.flat_map(|package| folders_in(&package));
    builds.filter_map(CrateBuild::from_folder).collect()
}

impl CrateBuild {
    /// The build in a folder; none where the folder does not say what it is.
    fn from_folder(folder: PathBuf) -> Option<CrateBuild> {
        let paths = paths_in(&folder.join(FINGERPRINT));
        let is_named = |path: &&PathBuf| path.extension().is_some_and(|end| end == FINGERPRINT_END);
        let file = paths.iter().find(is_named)?;
        let name = file.file_stem()?.to_string_lossy().into_owned();
        if name.starts_with(SCRIPT_RUN) {
            return None;
        }
        let says: Value = from_str(&fs::read_to_string(file).ok()?).ok()?;
        let what = WHAT_IT_IS.map(|key| says[key].to_string()).join(" ");
        let package = folder.parent()?.display();
        Some(CrateBuild {
            identity: format!("{package} {name} {what}"),
            made: fs::metadata(file).ok()?.modified().ok()?,
            name,
            folder,
        })
    }

    /// Whether this is a build of a crate, by the crate's name: the last part of the build's own, after what kind of
    /// program or library it is.
    fn is_of_crate(&self, name: &str) -> bool {
        let own = self.name.replace('-', "_");
        own.strip_suffix(name)
            .is_some_and(|kind| kind.ends_with('_'))
    }
}

/// The newest build of each thing, and the older ones.
fn newest_of_each(mut builds: Vec<CrateBuild>) -> (Vec<CrateBuild>, Vec<CrateBuild>) {
    builds.sort_by_key(|build| build.made);
    let mut newest: BTreeMap<String, CrateBuild> = BTreeMap::new();
    let mut older = Vec::new();
    for build in builds {
        older.extend(newest.insert(build.identity.clone(), build));
    }
    (newest.into_values().collect(), older)
}

/// The folders of what cargo saved for the next compile that no build left uses: of each crate the newest are left, as
/// many as there are builds of it.
fn replaced_saved(folder: &Path, left: &[CrateBuild]) -> Vec<PathBuf> {
    let mut of_crates: BTreeMap<String, Vec<(SystemTime, PathBuf)>> = BTreeMap::new();
    for saved in folders_in(folder) {
        let changed = fs::metadata(&saved).and_then(|about| about.modified());
        if let (Some(name), Ok(changed)) = (saved_crate(&saved), changed) {
            of_crates.entry(name).or_default().push((changed, saved));
        }
    }
    let replaced = of_crates.into_iter().flat_map(|(name, mut saved)| {
        let used = left.iter().filter(|build| build.is_of_crate(&name)).count();
        saved.sort_by(|(first, _), (second, _)| second.cmp(first));
        saved.into_iter().skip(used).map(|(_, folder)| folder)
    });
    replaced.collect()
}

/// The crate that a folder of what cargo saved for the next compile is of, whose name is before the last dash.
fn saved_crate(folder: &Path) -> Option<String> {
    let name = folder.file_name()?.to_string_lossy();
    let (of_crate, _) = name.rsplit_once('-')?;
    Some(of_crate.to_string())
}

fn folders_in(folder: &Path) -> Vec<PathBuf> {
    let mut folders = paths_in(folder);
    folders.retain(|path| path.is_dir());
    folders
}

/// The paths of what a folder contains; none where it cannot be read.
fn paths_in(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).collect()
}
