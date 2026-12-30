// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! FluidSynth's library and its SoundFont inside the Mac app, where llamatron runs from an app packaged with them
//! (`src/ux/tauri/tauri.download.conf.json`).

use std::path::{Path, PathBuf};

/// Where the app has each, from its Contents folder.
pub(crate) const APP_LIBRARY: &str = "Frameworks/libfluidsynth.3.dylib";
pub(crate) const APP_SOUNDFONT: &str = "Resources/GeneralUser-GS.sf2";
/// The folder of an app's Contents that its programs are in.
const PROGRAMS_FOLDER: &str = "MacOS";

/// The program now running, whose place says whether it runs from an app; an empty path where the system cannot say.
pub(crate) fn running_program() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}

/// A file of the app that a program is in, by its place in the app's Contents folder; None where the program is in no
/// app, or in one without the file.
pub(crate) fn app_file(program: &Path, place: &str) -> Option<PathBuf> {
    let programs = program.parent().filter(|folder| folder.ends_with(PROGRAMS_FOLDER))?;
    programs.parent().map(|contents| contents.join(place)).filter(|file| file.is_file())
}

#[cfg(test)]
pub(crate) mod tests {
    use self::test_names::{ONE_FILE, PROGRAM};
    use super::*;

    /// The app's program, and the folders that these and playback's other tests make their apps in.
    pub(crate) mod test_names {
        pub(crate) const PROGRAM: &str = "llamatron";
        pub(crate) const ONE_FILE: &str = "one_file";
        pub(crate) const WITH_SOUNDFONT: &str = "with_soundfont";
        pub(crate) const WITH_LIBRARY: &str = "with_library";
        pub(crate) const ANOTHER: &str = "another";
    }

    /// Where these tests make their apps, in the scratch folder, which git ignores.
    const APPS_FOLDER: &str = "../../scratch/tests/app_files";
    const CONTENTS: &str = "llamatron.app/Contents";

    /// The program of an app made in a folder of this name, the app's copies of the files at these places being empty
    /// files, since nothing here plays through them.
    pub(crate) fn program_of_app_with(folder: &str, places: &[&str]) -> PathBuf {
        let contents = Path::new(APPS_FOLDER).join(folder).join(CONTENTS);
        for place in places {
            let file = contents.join(place);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder is made");
            std::fs::write(file, []).expect("the file is made");
        }
        contents.join(PROGRAMS_FOLDER).join(PROGRAM)
    }

    #[test]
    fn an_app_gives_its_own_file_and_nothing_where_it_has_none() {
        let program = program_of_app_with(ONE_FILE, &[APP_SOUNDFONT]);
        let found = app_file(&program, APP_SOUNDFONT).expect("the app has a SoundFont");
        assert!(found.ends_with(Path::new(CONTENTS).join(APP_SOUNDFONT)), "{found:?}");
        assert_eq!(app_file(&program, APP_LIBRARY), None);
    }

    #[test]
    fn a_program_in_no_app_has_no_files_of_an_app() {
        assert_eq!(app_file(Path::new("src/target/release/llamatron"), APP_LIBRARY), None);
        assert_eq!(app_file(Path::new(""), APP_LIBRARY), None);
    }
}
