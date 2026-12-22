// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The global settings with their file, `~/.llamatron/settings.yml` as the program starts: read once, made the first time
//! a global setting changes, and written again at each change (3639 A).

use std::path::{Path, PathBuf};

use llamatron_model::objects::global::GlobalSettings;
use llamatron_strings::errors::ERR_NO_HOME_FOLDER;

use crate::error::DocumentError;
use crate::file_replacing::replace_file;
use crate::saving::HOME;

/// The folder of the home folder the global settings' file stands in.
const GLOBAL_FOLDER: &str = ".llamatron";
/// The global settings' file's name.
const GLOBAL_FILE: &str = "settings.yml";

/// The global settings, the file they are saved to where they have one, and what that file last held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobalFile {
    settings: GlobalSettings,
    saved: GlobalSettings,
    path: Option<PathBuf>,
}

impl GlobalFile {
    /// The global settings a file holds, or their start where it is not there yet, saved to it from now on; refused,
    /// with the reason, where it is there and cannot be read.
    pub fn open(path: &Path) -> Result<GlobalFile, DocumentError> {
        let settings = match std::fs::read_to_string(path) {
            Ok(text) => GlobalSettings::read_text(&text)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => GlobalSettings::new(),
            Err(error) => return Err(error.into()),
        };
        Ok(GlobalFile { saved: settings.clone(), settings, path: Some(path.to_path_buf()) })
    }

    /// The global settings of the person running the program, in the settings file of their home folder.
    pub fn at_home() -> Result<GlobalFile, DocumentError> {
        GlobalFile::in_home(std::env::var_os(HOME).map(PathBuf::from))
    }

    /// The global settings in the settings file of a home folder; refused where there is none.
    fn in_home(home: Option<PathBuf>) -> Result<GlobalFile, DocumentError> {
        let home = home
            .filter(|folder| !folder.as_os_str().is_empty())
            .ok_or_else(|| DocumentError::new(ERR_NO_HOME_FOLDER.to_string()))?;
        GlobalFile::open(&home.join(GLOBAL_FOLDER).join(GLOBAL_FILE))
    }

    pub fn settings(&self) -> &GlobalSettings {
        &self.settings
    }

    pub(crate) fn settings_mut(&mut self) -> &mut GlobalSettings {
        &mut self.settings
    }

    /// Write the global settings to their file where they changed since it was last written, its folder made where it
    /// is not there; nothing for settings that have no file, as in a test.
    pub fn save_changes(&mut self) -> Result<(), DocumentError> {
        if self.settings == self.saved {
            return Ok(());
        }
        if let Some(path) = &self.path {
            if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
                std::fs::create_dir_all(folder)?;
            }
            replace_file(path, self.settings.to_text().as_bytes())?;
        }
        self.saved = self.settings.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With no home folder, or one named by nothing, the settings are refused, so that none are read from or written to
    /// the folder the program was started in.
    #[test]
    fn with_no_home_folder_the_global_settings_have_no_file() {
        for home in [None, Some(PathBuf::new())] {
            let refused = GlobalFile::in_home(home).map_err(DocumentError::into_message);
            assert_eq!(refused, Err(ERR_NO_HOME_FOLDER.to_string()));
        }
    }
}
