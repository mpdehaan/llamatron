// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the files and folders the test plugins' bundles are made from, and of the file beside them that the
//! test synth writes.

/// The start of the test plugins' library's name as cargo writes it.
pub(crate) const LIBRARY_START: &str = "libllamatron_test_plugins";
/// A plugin's folder ends with this extension.
pub(crate) const BUNDLE_EXTENSION: &str = "vst3";
/// The folders of a cargo build where a library may be: its build folders, their output, and the older `deps`.
pub(crate) const BUILD: &str = "build";
pub(crate) const BUILT: &str = "out";
pub(crate) const DEPENDENCIES: &str = "deps";
/// The mark between a test's modules in its name, and the mark between folders its folder takes in its place.
pub(crate) const TEST_PATH_MARK: &str = "::";
pub(crate) const FOLDER_MARK: &str = "/";
/// The file, in a bundle's folder, of the notes the test synth has received.
pub(crate) const RECEIVED_NOTES: &str = "received notes.txt";
/// The words that a line of that file starts with: of a note's start, and of its end.
pub(crate) const NOTE_START: &str = "start";
pub(crate) const NOTE_END: &str = "end";
