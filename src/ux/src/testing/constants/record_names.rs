// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names by which the window's tests and the check's helper, whose program includes this file, share the record of
//! the window.

/// The variables naming the folders that the check's record of the window is written into: one file of descriptions a
/// window test, and a picture of every stop of the tours; how the line of a picture of a sound's part starts, which a
/// thread draws at another moment in each run, with the name of what it is made from after the word; and how the file
/// of a picture ends that shows something moving, which looks different in each run.
pub const RECORD_VARIABLE: &str = "LLAMATRON_RECORD";
pub const PICTURES_VARIABLE: &str = "LLAMATRON_PICTURES";
pub const PART_PICTURE_ENTRY: &str = "part_picture";
pub const MOVING_PICTURE_END: &str = ".moving.png";
