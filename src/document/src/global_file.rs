// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The global settings and the computer's MIDI devices, each with its file, `~/.llamatron/settings.yml` and
//! `~/.llamatron/devices.yml` as the program starts: read once, made the first time a thing they save changes, and
//! written again at each change (3639 A).

use std::path::{Path, PathBuf};

use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::midi_devices::MidiDevices;
use llamatron_strings::errors::ERR_NO_HOME_FOLDER;

use crate::error::DocumentError;
use crate::file_replacing::replace_file;
use crate::saving::HOME;

/// The folder of the home folder that the files are in.
const GLOBAL_FOLDER: &str = ".llamatron";
/// The global settings' file's name.
const GLOBAL_FILE: &str = "settings.yml";
/// The name of the file of the computer's MIDI devices, which is beside the global settings' file.
const DEVICES_FILE: &str = "devices.yml";

/// A file that is written where its text changes: its path, none where it has none, as in a test, and the text it was
/// last read or written as.
#[derive(Clone, Debug, Default, PartialEq)]
struct SavedFile {
    path: Option<PathBuf>,
    saved: String,
}

impl SavedFile {
    /// Writes a text where it is not the one last read or written, the file's folder made where it is not there.
    fn save(&mut self, text: String) -> Result<(), DocumentError> {
        if text == self.saved {
            return Ok(());
        }
        if let Some(path) = &self.path {
            if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
                std::fs::create_dir_all(folder)?;
            }
            replace_file(path, text.as_bytes())?;
        }
        self.saved = text;
        Ok(())
    }
}

/// The text of a file; none where the file is not there yet.
fn text_of_file(path: &Path) -> Result<Option<String>, DocumentError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// What the files last read as, why any of them could not be read, and the files they are saved to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobalFile {
    settings: GlobalSettings,
    settings_file: SavedFile,
    devices_file: SavedFile,
    refusals: Vec<String>,
}

impl GlobalFile {
    /// The global settings that a file saves, with the MIDI devices of the file beside it, each as it starts where its
    /// file is not there yet, and saved to it from now on. A file that is there and cannot be read stays as it is: the
    /// reason is one of the refusals, and nothing is saved over it.
    pub fn open(path: &Path) -> GlobalFile {
        let devices_path = path.with_file_name(DEVICES_FILE);
        let mut refusals = Vec::new();
        let (settings, settings_path) = match read_settings(path) {
            Ok(settings) => (settings, Some(path.to_path_buf())),
            Err(error) => {
                refusals.push(error.into_message());
                (GlobalSettings::new(), None)
            }
        };
        let devices = read_devices(&devices_path);
        refusals.extend(devices.refusal().map(str::to_string));
        let settings_file = SavedFile { path: settings_path, saved: settings.to_text() };
        let devices_file = SavedFile { path: Some(devices_path), saved: devices.to_text() };
        let settings = settings.with_midi_devices(devices);
        GlobalFile { settings, settings_file, devices_file, refusals }
    }

    /// The global settings and the MIDI devices of the person running the program, in the files of their home folder.
    pub fn at_home() -> Result<GlobalFile, DocumentError> {
        GlobalFile::in_home(std::env::var_os(HOME).map(PathBuf::from))
    }

    /// Those in the files of a home folder; refused where there is none.
    fn in_home(home: Option<PathBuf>) -> Result<GlobalFile, DocumentError> {
        let home = home
            .filter(|folder| !folder.as_os_str().is_empty())
            .ok_or_else(|| DocumentError::new(ERR_NO_HOME_FOLDER.to_string()))?;
        Ok(GlobalFile::open(&home.join(GLOBAL_FOLDER).join(GLOBAL_FILE)))
    }

    pub fn settings(&self) -> &GlobalSettings {
        &self.settings
    }

    /// Why any of the files could not be read; empty where each could.
    pub fn refusals(&self) -> &[String] {
        &self.refusals
    }

    pub(crate) fn settings_mut(&mut self) -> &mut GlobalSettings {
        &mut self.settings
    }

    /// Writes the global settings and the MIDI devices, each to its file where it changed since it was last written; the
    /// one is written also where the other could not be.
    pub fn save_changes(&mut self) -> Result<(), DocumentError> {
        let settings = self.settings_file.save(self.settings.to_text());
        let devices = self.devices_file.save(self.settings.midi_devices().to_text());
        settings.and(devices)
    }
}

/// The global settings that a file saves, or their start where it is not there.
fn read_settings(path: &Path) -> Result<GlobalSettings, DocumentError> {
    match text_of_file(path)? {
        Some(text) => Ok(GlobalSettings::read_text(&text)?),
        None => Ok(GlobalSettings::new()),
    }
}

/// The MIDI devices that a file saves, none where it is not there; where it cannot be read, devices that cannot be
/// changed, for that reason.
fn read_devices(path: &Path) -> MidiDevices {
    let read = text_of_file(path).and_then(|text| match text {
        Some(text) => Ok(MidiDevices::read_text(&text)?),
        None => Ok(MidiDevices::default()),
    });
    read.unwrap_or_else(|error| {
        MidiDevices::unreadable(&path.display().to_string(), &error.into_message())
    })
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
