// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The capture files of the window as a whole, each one description in the text the bridge carries; the pages' own
//! captures are in `page_file`; and the made files that are no capture to start on.

use serde::de::DeserializeOwned;

use crate::captured_pages::constants::{
    FIXTURES, FIXTURE_EXTENSION, INFO_BAR_REFUSAL, LIGHTS, MADE, SIDEBAR, TOP_BAR,
};

/// One capture file, which knows its file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiCaptureFile {
    TopBar,
    InfoBarRefusal,
    Sidebar,
    Lights,
}

impl UiCaptureFile {
    /// Every capture file.
    pub const ALL: [UiCaptureFile; 4] = [
        UiCaptureFile::TopBar,
        UiCaptureFile::InfoBarRefusal,
        UiCaptureFile::Sidebar,
        UiCaptureFile::Lights,
    ];

    /// The file's name in the fixtures folder.
    pub fn file_name(self) -> &'static str {
        match self {
            UiCaptureFile::TopBar => TOP_BAR,
            UiCaptureFile::InfoBarRefusal => INFO_BAR_REFUSAL,
            UiCaptureFile::Sidebar => SIDEBAR,
            UiCaptureFile::Lights => LIGHTS,
        }
    }

    /// The capture's name: its file's name without its extension.
    pub fn name(self) -> &'static str {
        let file_name = self.file_name();
        file_name.strip_suffix(FIXTURE_EXTENSION).unwrap_or(file_name)
    }

    /// The file's text: the sidebar's from the captures made from the tracker's screens, the rest from the fixtures.
    pub fn text(self) -> std::io::Result<String> {
        let folder = if self == UiCaptureFile::Sidebar { MADE } else { FIXTURES };
        std::fs::read_to_string(std::path::Path::new(folder).join(self.file_name()))
    }

    /// The file read into its description's type.
    #[expect(
        clippy::expect_used,
        reason = "the spike's start-up check: every capture file reads into its type, as the walk of UiCaptureFile::ALL holds"
    )]
    pub fn read<T: DeserializeOwned>(self) -> T {
        let text = self.text().expect("every capture file is in the fixtures folder");
        serde_json::from_str(&text).expect("every capture file reads into its description's type")
    }
}

/// A file of the captures made from the tracker that is no capture to start on (the splash's frames), read into its type.
#[expect(
    clippy::expect_used,
    reason = "the spike's start-up check: the captures' maker writes the file before the window is built or tested"
)]
pub fn read_made<T: DeserializeOwned>(file_name: &str) -> T {
    let text = std::fs::read_to_string(std::path::Path::new(MADE).join(file_name))
        .expect("the captures' maker has written the file");
    serde_json::from_str(&text).expect("the made file reads into its description's type")
}
