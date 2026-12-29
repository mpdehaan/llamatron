// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The workspace's crates as cargo lists them: the folder of each, and those of them that it uses.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use llamatron_core::data::Data;
use llamatron_model::file::data::loading::load;

use crate::constants::notices::{keys, CARGO};
use crate::constants::test_plan::LIST_CRATES;
use crate::program_output::output_of;
use crate::test_times::problem_at;
use crate::text::ERR_NO_SUCH_CRATE;

/// The crates by their names.
pub(super) struct WorkspaceCrates {
    crates: BTreeMap<String, WorkspaceCrate>,
}

/// A crate's folder, from the top folder, and the names of the packages it uses to run, to build or in its tests.
struct WorkspaceCrate {
    folder: String,
    uses: Vec<String>,
}

impl WorkspaceCrates {
    pub(super) fn from_cargo(top: &Path) -> Result<WorkspaceCrates, String> {
        let listed = output_of(Command::new(CARGO).args(LIST_CRATES).current_dir(top))?;
        let listed = load(&listed).map_err(|problem| problem_at(CARGO)(problem.0))?;
        let crates = list(&listed, keys::PACKAGES).iter().map(|package| {
            let name = text(package, keys::NAME);
            let read = read_crate(package, top).ok_or_else(|| no_such_crate(&name));
            read.map(|found| (name, found))
        });
        Ok(WorkspaceCrates {
            crates: crates.collect::<Result<_, String>>()?,
        })
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.crates.keys().map(String::as_str)
    }

    /// The folders of a crate and of every crate of the workspace that it uses, at any depth.
    pub(super) fn folders_of(&self, name: &str) -> Result<Vec<&str>, String> {
        let first = self.crates.get(name).ok_or_else(|| no_such_crate(name))?;
        let mut found = vec![first];
        let mut read = 0;
        while let Some(one) = found.get(read) {
            let used = one.uses.iter().filter_map(|used| self.crates.get(used));
            let new: Vec<_> = used.filter(|used| !is_among(used, &found)).collect();
            found.extend(new);
            read += 1;
        }
        Ok(found.into_iter().map(|one| one.folder.as_str()).collect())
    }
}

fn is_among(one: &WorkspaceCrate, found: &[&WorkspaceCrate]) -> bool {
    found.iter().any(|other| other.folder == one.folder)
}

/// A package of cargo's list as a crate; none where it is outside the top folder.
fn read_crate(package: &Data, top: &Path) -> Option<WorkspaceCrate> {
    let manifest = text(package, keys::MANIFEST_PATH);
    let folder = Path::new(&manifest).parent()?.strip_prefix(top).ok()?;
    let used = list(package, keys::DEPENDENCIES);
    Some(WorkspaceCrate {
        folder: folder.to_string_lossy().into_owned(),
        uses: used.iter().map(|used| text(used, keys::NAME)).collect(),
    })
}

/// A list in what cargo said, empty where it is not there.
fn list<'data>(data: &'data Data, key: &str) -> &'data [Data] {
    data.get(key).and_then(Data::as_list).unwrap_or_default()
}

/// A text of a package, empty where it has none.
fn text(package: &Data, key: &str) -> String {
    let text = package.get(key).and_then(Data::as_str);
    text.unwrap_or_default().to_string()
}

fn no_such_crate(name: &str) -> String {
    format!("{ERR_NO_SUCH_CRATE}{name}")
}
