// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What cargo's build folder contains, by name, and the program that measures folders.

/// The folder of the main checkout that every trial is compiled into.
pub(crate) const TRIAL_BUILDS: &str = "scratch/cargo";
/// What cargo has in the folder of a profile: the builds, a folder for each package with one for each build of it, and
/// what it saves of each crate so that the next compile is faster.
pub(crate) const BUILDS: &str = "build";
pub(crate) const SAVED_FOR_NEXT: &str = "incremental";
/// The files in the folder of a profile that cargo locks while it compiles into it.
pub(crate) const COMPILE_LOCKS: [&str; 2] = [".cargo-lock", ".cargo-build-lock"];
/// The folder in a build's own that says what the build is, and the end of the name of the file that says it.
pub(crate) const FINGERPRINT: &str = "fingerprint";
pub(crate) const FINGERPRINT_END: &str = "json";
/// How the name of each of llamatron's own packages starts, and that of the fingerprint of a build script's run, which
/// says nothing of what it is a run of.
pub(crate) const OWN_PACKAGE: &str = "llamatron";
pub(crate) const SCRIPT_RUN: &str = "run-build-script";
/// What a fingerprint says of what a build is, beside the name of its file: the crate's features, which of its programs
/// or libraries it is, and the kind of computer it runs on. All else is what it was made from and by.
pub(crate) const WHAT_IT_IS: [&str; 3] = ["features", "target", "compile_kind"];

/// The program that measures folders, with its options for one line a folder, in kilobytes, and what is between the size
/// and the path on a line.
pub(crate) const DISK_USAGE: &str = "du";
pub(crate) const A_LINE_EACH_IN_KILOBYTES: &str = "-sk";
pub(crate) const AFTER_SIZE: char = '\t';
