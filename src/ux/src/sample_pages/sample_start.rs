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
    ERR_WINDOW_UNKNOWN_SAMPLE, MSG_WINDOW_SAMPLE_ARRANGE, MSG_WINDOW_SAMPLE_LIGHTS,
    MSG_WINDOW_SAMPLE_LINE, MSG_WINDOW_SAMPLE_PAGE, MSG_WINDOW_SAMPLE_REFUSAL,
    MSG_WINDOW_SAMPLE_SIDEBAR, MSG_WINDOW_SAMPLE_STRESS_TABLE, MSG_WINDOW_SAMPLE_TOP_BAR,
};

use crate::sample_pages::constants::{LIST_SAMPLES_OPTION, SAMPLE_OPTION, STRESS_TABLE};
use crate::sample_pages::page_sample::UiPageFile;
use crate::sample_pages::sample_file::UiSampleFile;
use crate::window::page_address::UiPageAddress;

/// A sample the window can open on: one of the window's sample files, an object's page by its file's name, or the
/// stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiSampleStart {
    File(UiSampleFile),
    Page(String),
    StressTable,
}

/// Where a window opened on a sample stands: on Arrange, on a page over it, with the keys in the sidebar, or with the
/// sample refusal lit in the info bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiSampleOpening {
    Arrange,
    Page(UiPageAddress),
    Sidebar,
    ValueError,
}

/// What the window's command line asks for: the window, on a sample where one is named, or the list of the samples.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiSampleRequest {
    Open(Option<UiSampleStart>),
    List,
}

impl UiSampleStart {
    /// Every sample: the window's files in their order, every object's page by its file's name, then the stress
    /// table.
    pub fn all() -> impl Iterator<Item = UiSampleStart> {
        let files = UiSampleFile::ALL.into_iter().map(UiSampleStart::File);
        let pages = UiPageFile::names().into_iter().map(UiSampleStart::Page);
        files.chain(pages).chain(std::iter::once(UiSampleStart::StressTable))
    }

    /// The sample's name on the command line: its file's name without its extension.
    pub fn name(&self) -> &str {
        match self {
            UiSampleStart::File(file) => file.name(),
            UiSampleStart::Page(name) => name,
            UiSampleStart::StressTable => STRESS_TABLE,
        }
    }

    /// The sample with a name; refused, with the list of the samples, for a name no sample has.
    pub fn named(name: &str) -> Result<UiSampleStart, String> {
        let found = UiSampleStart::all().find(|sample| sample.name() == name);
        let words =
            [(fill::NAME, name.into()), (fill::NAMES, UiSampleStart::listing().as_str().into())];
        found.ok_or_else(|| named(ERR_WINDOW_UNKNOWN_SAMPLE, &words))
    }

    /// Every sample's name with what the window opened on it shows, a line each.
    pub fn listing() -> String {
        let line = |sample: UiSampleStart| {
            let shows = sample.shows();
            named(
                MSG_WINDOW_SAMPLE_LINE,
                &[(fill::NAME, sample.name().into()), (fill::TEXT, shows.as_str().into())],
            )
        };
        UiSampleStart::all().map(line).collect::<Vec<_>>().join(&NEWLINE.to_string())
    }

    /// What the window opened on the sample shows.
    fn shows(&self) -> String {
        let text = match self {
            UiSampleStart::File(UiSampleFile::TopBar) => MSG_WINDOW_SAMPLE_TOP_BAR,
            UiSampleStart::File(UiSampleFile::InfoBarRefusal) => MSG_WINDOW_SAMPLE_REFUSAL,
            UiSampleStart::File(UiSampleFile::Arrange) => MSG_WINDOW_SAMPLE_ARRANGE,
            UiSampleStart::File(UiSampleFile::Sidebar) => MSG_WINDOW_SAMPLE_SIDEBAR,
            UiSampleStart::File(UiSampleFile::Lights) => MSG_WINDOW_SAMPLE_LIGHTS,
            UiSampleStart::StressTable => MSG_WINDOW_SAMPLE_STRESS_TABLE,
            UiSampleStart::Page(name) => {
                return named(MSG_WINDOW_SAMPLE_PAGE, &[(fill::NAME, name.as_str().into())]);
            }
        };
        text.to_string()
    }

    /// The page an object's page sample is; none for any other sample.
    pub fn address(&self) -> Option<UiPageAddress> {
        match self {
            UiSampleStart::Page(name) => UiPageFile::read(name).ok().map(|file| file.address),
            UiSampleStart::File(_) | UiSampleStart::StressTable => None,
        }
    }
}

impl UiSampleRequest {
    /// What the command line's words, past the program's name, ask for; refused for an option the window does not
    /// know, and for a sample's name no sample has.
    pub fn read(arguments: &[String]) -> Result<UiSampleRequest, String> {
        match arguments {
            [] => Ok(UiSampleRequest::Open(None)),
            [option] if option == LIST_SAMPLES_OPTION => Ok(UiSampleRequest::List),
            [option, name @ ..] if option == SAMPLE_OPTION && name.len() <= 1 => {
                let name = name.first().map_or("", String::as_str);
                UiSampleStart::named(name).map(|sample| UiSampleRequest::Open(Some(sample)))
            }
            [option, ..] => {
                Err(named(ERR_CLI_UNKNOWN_OPTION, &[(fill::OPTION, option.as_str().into())]))
            }
        }
    }
}
