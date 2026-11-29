// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the commit check's readers of the Rust source share: the walk of the source's files.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use llamatron_names::words;

/// The folder of the build's output, never read.
const BUILT_FOLDER: &str = words::TARGET;

/// Every file under a folder and its folders, the build's output left out.
pub fn every_file(folder: &std::path::Path, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_built = path.file_name().is_some_and(|name| name == BUILT_FOLDER);
        if path.is_dir() && !is_built {
            every_file(&path, files);
        } else if let Some(text) = path.to_str() {
            files.push(text.to_string());
        }
    }
}
