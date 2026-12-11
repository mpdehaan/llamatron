// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sample a window opens on, named on its command line, and the list of every name with what it shows. Fixture
//! only: it goes in stage 1 with the samples, when the window opens on real pages.

use llamatron_strings::characters::NEWLINE;
use llamatron_strings::named;
use llamatron_strings::text::cli::ERR_CLI_UNKNOWN_OPTION;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    ERR_WINDOW_UNKNOWN_SAMPLE, MSG_WINDOW_SAMPLE_ARRANGE, MSG_WINDOW_SAMPLE_CLIP,
    MSG_WINDOW_SAMPLE_LIGHTS, MSG_WINDOW_SAMPLE_LINE, MSG_WINDOW_SAMPLE_REFUSAL,
    MSG_WINDOW_SAMPLE_SIDEBAR, MSG_WINDOW_SAMPLE_STRESS_TABLE, MSG_WINDOW_SAMPLE_TOP_BAR,
    MSG_WINDOW_SAMPLE_TRACK_TAB,
};

use crate::description::details::DetailsDescription;
use crate::sample_pages::constants::{LIST_SAMPLES_OPTION, SAMPLE_OPTION, STRESS_TABLE};
use crate::sample_pages::sample_file::SampleFile;
use crate::window::page_address::PageAddress;

/// A sample the window can open on: one of the sample files, or the stress table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleStart {
    File(SampleFile),
    StressTable,
}

/// Where a window opened on a sample stands: on Arrange, on a page over it, with the keys in the sidebar, or with the
/// sample refusal lit in the info bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SampleOpening {
    Arrange,
    Page(PageAddress),
    Sidebar,
    Refusal,
}

/// What the window's command line asks for: the window, on a sample where one is named, or the list of the samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleRequest {
    Open(Option<SampleStart>),
    List,
}

impl SampleStart {
    /// Every sample, the files' in their order, then the stress table.
    pub fn all() -> impl Iterator<Item = SampleStart> {
        SampleFile::ALL
            .into_iter()
            .map(SampleStart::File)
            .chain(std::iter::once(SampleStart::StressTable))
    }

    /// The sample's name on the command line: its file's name without its extension.
    pub fn name(self) -> &'static str {
        match self {
            SampleStart::File(file) => file.name(),
            SampleStart::StressTable => STRESS_TABLE,
        }
    }

    /// The sample with a name; refused, with the list of the samples, for a name no sample has.
    pub fn named(name: &str) -> Result<SampleStart, String> {
        let found = SampleStart::all().find(|sample| sample.name() == name);
        let words =
            [(fill::NAME, name.into()), (fill::NAMES, SampleStart::listing().as_str().into())];
        found.ok_or_else(|| named(ERR_WINDOW_UNKNOWN_SAMPLE, &words))
    }

    /// Every sample's name with what the window opened on it shows, a line each.
    pub fn listing() -> String {
        let line = |sample: SampleStart| {
            let shows = sample.shows();
            named(
                MSG_WINDOW_SAMPLE_LINE,
                &[(fill::NAME, sample.name().into()), (fill::TEXT, shows.as_str().into())],
            )
        };
        SampleStart::all().map(line).collect::<Vec<_>>().join(&NEWLINE.to_string())
    }

    /// What the window opened on the sample shows.
    fn shows(self) -> String {
        let SampleStart::File(file) = self else {
            return MSG_WINDOW_SAMPLE_STRESS_TABLE.to_string();
        };
        let text = match file {
            SampleFile::TopBar => MSG_WINDOW_SAMPLE_TOP_BAR,
            SampleFile::InfoBarRefusal => MSG_WINDOW_SAMPLE_REFUSAL,
            SampleFile::Arrange => MSG_WINDOW_SAMPLE_ARRANGE,
            SampleFile::ClipSettings => MSG_WINDOW_SAMPLE_CLIP,
            SampleFile::SidebarPatterns => MSG_WINDOW_SAMPLE_SIDEBAR,
            SampleFile::Lights => MSG_WINDOW_SAMPLE_LIGHTS,
            SampleFile::TrackSettings
            | SampleFile::TrackMidiCcs
            | SampleFile::TrackChords
            | SampleFile::TrackArp
            | SampleFile::TrackAccompaniment
            | SampleFile::TrackMusician
            | SampleFile::TrackTiming
            | SampleFile::TrackPhrasing
            | SampleFile::TrackMoreGenerators => {
                let details: DetailsDescription = file.read();
                let tab = details.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
                return named(MSG_WINDOW_SAMPLE_TRACK_TAB, &[(fill::TAB, tab.as_str().into())]);
            }
        };
        text.to_string()
    }
}

impl SampleRequest {
    /// What the command line's words, past the program's name, ask for; refused for an option the window does not
    /// know, and for a sample's name no sample has.
    pub fn read(arguments: &[String]) -> Result<SampleRequest, String> {
        match arguments {
            [] => Ok(SampleRequest::Open(None)),
            [option] if option == LIST_SAMPLES_OPTION => Ok(SampleRequest::List),
            [option, name @ ..] if option == SAMPLE_OPTION && name.len() <= 1 => {
                let name = name.first().map_or("", String::as_str);
                SampleStart::named(name).map(|sample| SampleRequest::Open(Some(sample)))
            }
            [option, ..] => {
                Err(named(ERR_CLI_UNKNOWN_OPTION, &[(fill::OPTION, option.as_str().into())]))
            }
        }
    }
}
