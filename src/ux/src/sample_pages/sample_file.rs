// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sample pages' files, each one description in the text the bridge carries.

use serde::de::DeserializeOwned;

use crate::sample_pages::constants::{
    ARRANGE, CLIP_SETTINGS, FIXTURES, FIXTURE_EXTENSION, INFO_BAR_REFUSAL, LIGHTS,
    SIDEBAR_PATTERNS, TOP_BAR, TRACK_ACCOMPANIMENT, TRACK_ARP, TRACK_CHORDS, TRACK_MIDI_CCS,
    TRACK_MORE_GENERATORS, TRACK_MUSICIAN, TRACK_PHRASING, TRACK_SETTINGS, TRACK_TIMING,
};

/// One sample file, which knows its file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFile {
    TopBar,
    InfoBarRefusal,
    Arrange,
    TrackSettings,
    TrackMidiCcs,
    TrackChords,
    TrackArp,
    TrackAccompaniment,
    TrackMusician,
    TrackTiming,
    TrackPhrasing,
    TrackMoreGenerators,
    ClipSettings,
    SidebarPatterns,
    Lights,
}

impl SampleFile {
    /// Every sample file.
    pub const ALL: [SampleFile; 15] = [
        SampleFile::TopBar,
        SampleFile::InfoBarRefusal,
        SampleFile::Arrange,
        SampleFile::TrackSettings,
        SampleFile::TrackMidiCcs,
        SampleFile::TrackChords,
        SampleFile::TrackArp,
        SampleFile::TrackAccompaniment,
        SampleFile::TrackMusician,
        SampleFile::TrackTiming,
        SampleFile::TrackPhrasing,
        SampleFile::TrackMoreGenerators,
        SampleFile::ClipSettings,
        SampleFile::SidebarPatterns,
        SampleFile::Lights,
    ];

    /// The track's page, a file a tab, in the tabs' order.
    pub const TRACK_TABS: [SampleFile; 9] = [
        SampleFile::TrackSettings,
        SampleFile::TrackMidiCcs,
        SampleFile::TrackChords,
        SampleFile::TrackArp,
        SampleFile::TrackAccompaniment,
        SampleFile::TrackMusician,
        SampleFile::TrackTiming,
        SampleFile::TrackPhrasing,
        SampleFile::TrackMoreGenerators,
    ];

    /// The file's name in the fixtures folder.
    pub fn file_name(self) -> &'static str {
        match self {
            SampleFile::TopBar => TOP_BAR,
            SampleFile::InfoBarRefusal => INFO_BAR_REFUSAL,
            SampleFile::Arrange => ARRANGE,
            SampleFile::TrackSettings => TRACK_SETTINGS,
            SampleFile::TrackMidiCcs => TRACK_MIDI_CCS,
            SampleFile::TrackChords => TRACK_CHORDS,
            SampleFile::TrackArp => TRACK_ARP,
            SampleFile::TrackAccompaniment => TRACK_ACCOMPANIMENT,
            SampleFile::TrackMusician => TRACK_MUSICIAN,
            SampleFile::TrackTiming => TRACK_TIMING,
            SampleFile::TrackPhrasing => TRACK_PHRASING,
            SampleFile::TrackMoreGenerators => TRACK_MORE_GENERATORS,
            SampleFile::ClipSettings => CLIP_SETTINGS,
            SampleFile::SidebarPatterns => SIDEBAR_PATTERNS,
            SampleFile::Lights => LIGHTS,
        }
    }

    /// The sample's name: its file's name without its extension.
    pub fn name(self) -> &'static str {
        let file_name = self.file_name();
        file_name.strip_suffix(FIXTURE_EXTENSION).unwrap_or(file_name)
    }

    /// The file's text.
    pub fn text(self) -> std::io::Result<String> {
        std::fs::read_to_string(std::path::Path::new(FIXTURES).join(self.file_name()))
    }

    /// The file read into its description's type.
    #[expect(
        clippy::expect_used,
        reason = "the spike's start-up check: every sample file reads into its type, as the walk of SampleFile::ALL holds"
    )]
    pub fn read<T: DeserializeOwned>(self) -> T {
        let text = self.text().expect("every sample file is in the fixtures folder");
        serde_json::from_str(&text).expect("every sample file reads into its description's type")
    }
}
