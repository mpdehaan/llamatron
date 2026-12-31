// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of the window: where `PICTURES_VARIABLE` names a folder, a test takes the pictures that two tables ask of
//! it, each once, in a folder of the test's own there, under the name of what it shows. The tables are that of the user
//! guide's screenshots and that of the looks that no screenshot shows.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs, thread};

use llamatron_ux::testing::constants::record_names::{MOVING_PICTURE_END, PICTURES_VARIABLE};

use crate::constants::PICTURE_END;

/// The tables of the pictures: on each line a picture by its test and its file, then what it is for.
const TABLES: [&str; 2] = [
    include_str!("../../../../../development/scripts/docs_site/screenshots.txt"),
    include_str!("looks.txt"),
];
const COMMENT: char = '#';

/// Whether anything on the page moves by itself, as where a song plays, so that no two runs picture it the same.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiMotion {
    Still,
    Moving,
}

/// A picture that a table asks for: where it is saved, and whether what it shows moves, which the end of its file's
/// name says.
pub(crate) struct UiAwaitedPicture {
    pub(crate) path: PathBuf,
    pub(crate) motion: UiMotion,
}

/// The pictures of one test: its folder in the record being made, none in any other run, and those that the tables ask
/// of it and that no stop has shown yet, each file's name by the same name without its end.
pub(crate) struct UiPictures {
    folder: Option<PathBuf>,
    awaited: BTreeMap<String, &'static str>,
}

impl UiPictures {
    /// The pictures of the test running, in the record the environment names, where it names one.
    pub(crate) fn from_environment() -> UiPictures {
        let test = thread::current().name().unwrap_or_default().replace("::", ".");
        let folder = env::var_os(PICTURES_VARIABLE).map(|record| PathBuf::from(record).join(&test));
        UiPictures { folder, awaited: pictures_of(&test) }
    }

    /// The picture that a table asks for of what the page shows, by the name of that; none where no table asks for it,
    /// where it is taken already, and where no record is being made.
    pub(crate) fn take_awaited(&mut self, name: &str) -> Option<UiAwaitedPicture> {
        let look: String =
            name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        let file = self.awaited.remove(&look)?;
        let folder = self.folder.as_ref()?;
        fs::create_dir_all(folder).expect("the test's folder of pictures is made");
        let is_moving = file.ends_with(MOVING_PICTURE_END);
        let motion = if is_moving { UiMotion::Moving } else { UiMotion::Still };
        Some(UiAwaitedPicture { path: folder.join(file), motion })
    }

    /// The files of the pictures that the tables ask for and that no stop has shown.
    pub(crate) fn awaited(&self) -> Vec<&'static str> {
        self.awaited.values().copied().collect()
    }
}

/// The pictures that the tables ask of a test, each file's name by the same name without its end.
fn pictures_of(test: &str) -> BTreeMap<String, &'static str> {
    let lines = TABLES.iter().flat_map(|table| table.lines());
    let paths =
        lines.filter(|line| !line.starts_with(COMMENT)).filter_map(|line| line.split(' ').next());
    let files = paths.filter_map(|path| path.strip_prefix(test)?.strip_prefix('/'));
    files.map(|file| (without_end(file).to_string(), file)).collect()
}

/// The name of a picture's file without its end, whether or not that says that something moves.
fn without_end(file: &str) -> &str {
    file.strip_suffix(MOVING_PICTURE_END).or_else(|| file.strip_suffix(PICTURE_END)).unwrap_or(file)
}
