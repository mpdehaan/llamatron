// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A file written whole: the new one beside the older one, then in its place, so that a disk that fills or a computer
//! that stops leaves the older file as it was.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::Path;

/// What stands after a file's name in the name of the new file beside it.
const PARTIAL_SUFFIX: &str = ".part";

/// Write a file at a path, in the place of an older one where one is there; the file a link names is replaced, and the
/// link stays. Where it cannot be written, the older file is as it was and nothing is left beside it.
pub fn replace_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut name = path.file_name().map(OsString::from).unwrap_or_default();
    name.push(PARTIAL_SUFFIX);
    let partial = path.with_file_name(name);
    let mut file = File::create(&partial)?;
    let written =
        write_like_older(&mut file, &path, bytes).and_then(|()| fs::rename(&partial, &path));
    if written.is_err() {
        // The refusal of the writing is what is told, whether or not the part written can be removed.
        let _ = fs::remove_file(&partial);
    }
    written
}

/// Write a new file to the disk with the permissions of the older one it takes the place of, refused where the older
/// one may not be written.
fn write_like_older(file: &mut File, older: &Path, bytes: &[u8]) -> io::Result<()> {
    if older.exists() {
        let permissions = fs::metadata(older)?.permissions();
        if permissions.readonly() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        file.set_permissions(permissions)?;
    }
    file.write_all(bytes)?;
    file.sync_all()
}
