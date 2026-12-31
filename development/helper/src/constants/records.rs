// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names a record of the window is made under, and what its comparison leaves aside.

use crate::constants::subcommands::RUN;

/// The folder of the records in the main checkout, and the file in it that names main's.
pub(crate) const RECORDS: &str = "scratch/records";
pub(crate) const OF_MAIN: &str = "of_main";
/// The starts of the names of a folder of descriptions and of one of pictures, before the digest of what the tests that
/// made it read, and how much of the digest the name has.
pub(crate) const DESCRIPTIONS: &str = "descriptions_";
pub(crate) const PICTURES: &str = "pictures_";
pub(crate) const DIGEST_LENGTH: usize = 16;
/// The package whose tests write what the window describes, and the files of the page itself, whose change alone can
/// change a picture and no description.
pub(crate) const WINDOW_PACKAGE: &str = "llamatron-ux";
pub(crate) const PAGE_FILES: &str = "src/ux/tauri";

/// The folder of the pictures made for one program, and the folder in it, or in a run's own, that the walks write into.
pub(crate) const PICTURES_FOR_PROGRAM: &str = "scratch/run/pictures_for_program";
pub(crate) const TAKEN_PICTURES: &str = "pictures";
/// The folder, in the copy of the repository they ran in, of the pictures of the walks that a person asked for last.
pub(crate) const PICTURES_OF_ASKED_WALKS: &str = "scratch/run/pictures_of_asked_walks";
/// How the walks of the page run by themselves.
pub(crate) const RUN_WALKS: [&str; 2] = [RUN, "walks"];
/// How far apart the web engine draws one color from run to run at most, in steps of a pixel's red, green and blue: it
/// rounds a tinted area's colors up in one run and down in the next.
pub(crate) const ROUNDED_BY: u8 = 2;
/// The ending of the file of a test's descriptions, and the file of the threads with no name, whose entries interleave
/// from run to run.
pub(crate) const DESCRIPTION_END: &str = ".jsonl";
pub(crate) const UNNAMED: &str = "unnamed.jsonl";
/// What a path in a description contains when the code ran in a worktree, up to the worktree's own name, and what the
/// comparison reads in its place, so that records of two worktrees compare.
pub(crate) const WORKTREES: &str = "scratch/worktrees/";
pub(crate) const WORKTREE: &str = "WORKTREE";
/// What the comparison reads as a value that only one test shows, in the other, and the most characters it prints of a
/// value.
pub(crate) const NOTHING: &str = "null";
pub(crate) const SHOWN_LENGTH: usize = 90;
