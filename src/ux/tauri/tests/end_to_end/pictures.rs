// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of a record of the window (`llamatron-helper record-window`): where a record is being made, each look
//! a test shows is pictured once, in a folder of the test's own, under the name of what it shows; any other run takes
//! no picture, since the tests hold the page by what it says of itself.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{env, fs, thread};

use llamatron_ux::window::constants::PICTURES_VARIABLE;

use crate::constants::PICTURE_EXTENSION;

/// The pictures one test takes: its folder in the record being made, none in any other run, and the looks pictured.
pub(crate) struct UiPictures {
    folder: Option<PathBuf>,
    looks: BTreeSet<String>,
}

impl UiPictures {
    /// The pictures of the test running, in the record the environment names, where it names one.
    pub(crate) fn from_environment() -> UiPictures {
        let test = thread::current().name().unwrap_or_default().replace("::", ".");
        let folder = env::var_os(PICTURES_VARIABLE).map(|record| PathBuf::from(record).join(test));
        UiPictures { folder, looks: BTreeSet::new() }
    }

    /// Where the picture of a look is saved, by the name of what it shows; none where no record is being made or the
    /// test has pictured the look already.
    pub(crate) fn path_of_new(&mut self, look: &str, name: &str) -> Option<PathBuf> {
        let folder = self.folder.as_ref()?;
        if !self.looks.insert(look.to_string()) {
            return None;
        }
        fs::create_dir_all(folder).expect("the test's folder of pictures is made");
        let file: String =
            name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        let path = folder.join(file).with_extension(PICTURE_EXTENSION);
        assert!(!path.exists(), "two looks are pictured under one name: {name}");
        Some(path)
    }
}
