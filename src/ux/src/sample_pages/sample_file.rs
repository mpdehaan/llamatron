// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sample files of the window as a whole, each one description in the text the bridge carries; the pages' own
//! samples are in `page_file`; and the made files that are no sample to start on.

use serde::de::DeserializeOwned;

use crate::sample_pages::constants::{
    ARRANGE, FIXTURES, FIXTURE_EXTENSION, INFO_BAR_REFUSAL, LIGHTS, MADE, SIDEBAR, TOP_BAR,
};

/// One sample file, which knows its file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSampleFile {
    TopBar,
    InfoBarRefusal,
    Arrange,
    Sidebar,
    Lights,
}

impl UiSampleFile {
    /// Every sample file.
    pub const ALL: [UiSampleFile; 5] = [
        UiSampleFile::TopBar,
        UiSampleFile::InfoBarRefusal,
        UiSampleFile::Arrange,
        UiSampleFile::Sidebar,
        UiSampleFile::Lights,
    ];

    /// The file's name in the fixtures folder.
    pub fn file_name(self) -> &'static str {
        match self {
            UiSampleFile::TopBar => TOP_BAR,
            UiSampleFile::InfoBarRefusal => INFO_BAR_REFUSAL,
            UiSampleFile::Arrange => ARRANGE,
            UiSampleFile::Sidebar => SIDEBAR,
            UiSampleFile::Lights => LIGHTS,
        }
    }

    /// The sample's name: its file's name without its extension.
    pub fn name(self) -> &'static str {
        let file_name = self.file_name();
        file_name.strip_suffix(FIXTURE_EXTENSION).unwrap_or(file_name)
    }

    /// The file's text: the sidebar's from the samples made from the tracker's screens, the rest from the fixtures.
    pub fn text(self) -> std::io::Result<String> {
        let folder = if self == UiSampleFile::Sidebar { MADE } else { FIXTURES };
        std::fs::read_to_string(std::path::Path::new(folder).join(self.file_name()))
    }

    /// The file read into its description's type.
    #[expect(
        clippy::expect_used,
        reason = "the spike's start-up check: every sample file reads into its type, as the walk of UiSampleFile::ALL holds"
    )]
    pub fn read<T: DeserializeOwned>(self) -> T {
        let text = self.text().expect("every sample file is in the fixtures folder");
        serde_json::from_str(&text).expect("every sample file reads into its description's type")
    }
}

/// A file of the samples made from the tracker that is no sample to start on (the splash's frames), read into its type.
#[expect(
    clippy::expect_used,
    reason = "the spike's start-up check: the samples' maker writes the file before the window is built or tested"
)]
pub fn read_made<T: DeserializeOwned>(file_name: &str) -> T {
    let text = std::fs::read_to_string(std::path::Path::new(MADE).join(file_name))
        .expect("the samples' maker has written the file");
    serde_json::from_str(&text).expect("the made file reads into its description's type")
}
