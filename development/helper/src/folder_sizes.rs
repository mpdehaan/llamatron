// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much of the disk folders take, as du measures them: a file with several names is counted once.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::constants::builds::{AFTER_SIZE, A_LINE_EACH_IN_KILOBYTES, DISK_USAGE};
use crate::program_output::output_of;

const KILOBYTE: u64 = 1024;
/// The bytes of a gigabyte, as the disk's own sizes are shown.
pub(crate) const GIGABYTE: u64 = 1_000_000_000;

/// The bytes that each of some folders and files takes, in the order given; those that are not there are left out.
pub(crate) fn sizes(paths: &[PathBuf]) -> Result<Vec<(PathBuf, u64)>, String> {
    let there: Vec<&PathBuf> = paths.iter().filter(|path| path.exists()).collect();
    if there.is_empty() {
        return Ok(Vec::new());
    }
    let mut measure = Command::new(DISK_USAGE);
    let measured = output_of(measure.arg(A_LINE_EACH_IN_KILOBYTES).args(there))?;
    Ok(measured.lines().filter_map(size_of_line).collect())
}

/// The bytes that some folders and files take together.
pub(crate) fn whole_size(paths: &[PathBuf]) -> Result<u64, String> {
    Ok(sizes(paths)?.iter().map(|(_, bytes)| bytes).sum())
}

/// A path and its bytes, from a line of what du prints.
fn size_of_line(line: &str) -> Option<(PathBuf, u64)> {
    let (kilobytes, path) = line.split_once(AFTER_SIZE)?;
    let kilobytes: u64 = kilobytes.trim().parse().ok()?;
    Some((Path::new(path).to_path_buf(), kilobytes * KILOBYTE))
}

/// Bytes as gigabytes for a person to read, with one digit after the point.
pub(crate) fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / GIGABYTE as f64)
}
