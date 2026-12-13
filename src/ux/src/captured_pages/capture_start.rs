// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window's command line asks for: the set it opens, or the capture it opens on, named on its command line,
//! and the list of every capture's name with what it shows. The captures are fixture only: they go in stage 1, when
//! the window opens on real pages.

use std::path::PathBuf;

use llamatron_strings::characters::NEWLINE;
use llamatron_strings::named;
use llamatron_strings::text::cli::ERR_CLI_UNKNOWN_OPTION;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    ERR_WINDOW_UNKNOWN_CAPTURE, MSG_WINDOW_CAPTURE_LIGHTS, MSG_WINDOW_CAPTURE_LINE,
    MSG_WINDOW_CAPTURE_PAGE, MSG_WINDOW_CAPTURE_REFUSAL, MSG_WINDOW_CAPTURE_SIDEBAR,
    MSG_WINDOW_CAPTURE_STRESS_TABLE, MSG_WINDOW_CAPTURE_TOP_BAR,
};

use crate::captured_pages::capture_file::UiCaptureFile;
use crate::captured_pages::constants::{
    CAPTURE_OPTION, LIST_CAPTURES_OPTION, OPTION_START, STRESS_TABLE,
};
use crate::captured_pages::page_capture::UiPageFile;
use crate::window::page_address::UiPageAddress;

/// A capture the window can open on: one of the window's capture files, an object's page by its file's name, or the
/// stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiCaptureStart {
    File(UiCaptureFile),
    Page(String),
    StressTable,
}

/// Where a window opened on a capture stands: on Arrange, on a page over it, with the keys in the sidebar, or with the
/// capture refusal lit in the info bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiCaptureOpening {
    Arrange,
    Page(UiPageAddress),
    Sidebar,
    ValueError,
}

/// What the window's command line asks for: the window on the set named, else on a new set; the window on a capture;
/// or the list of the captures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStartRequest {
    Set(Option<PathBuf>),
    Capture(UiCaptureStart),
    List,
}

impl UiCaptureStart {
    /// Every capture: the window's files in their order, every object's page by its file's name, then the stress
    /// table.
    pub fn all() -> impl Iterator<Item = UiCaptureStart> {
        let files = UiCaptureFile::ALL.into_iter().map(UiCaptureStart::File);
        let pages = UiPageFile::names().into_iter().map(UiCaptureStart::Page);
        files.chain(pages).chain(std::iter::once(UiCaptureStart::StressTable))
    }

    /// The capture's name on the command line: its file's name without its extension.
    pub fn name(&self) -> &str {
        match self {
            UiCaptureStart::File(file) => file.name(),
            UiCaptureStart::Page(name) => name,
            UiCaptureStart::StressTable => STRESS_TABLE,
        }
    }

    /// The capture with a name; refused, with the list of the captures, for a name no capture has.
    pub fn named(name: &str) -> Result<UiCaptureStart, String> {
        let found = UiCaptureStart::all().find(|capture| capture.name() == name);
        let words =
            [(fill::NAME, name.into()), (fill::NAMES, UiCaptureStart::listing().as_str().into())];
        found.ok_or_else(|| named(ERR_WINDOW_UNKNOWN_CAPTURE, &words))
    }

    /// Every capture's name with what the window opened on it shows, a line each.
    pub fn listing() -> String {
        let line = |capture: UiCaptureStart| {
            let shows = capture.shows();
            named(
                MSG_WINDOW_CAPTURE_LINE,
                &[(fill::NAME, capture.name().into()), (fill::TEXT, shows.as_str().into())],
            )
        };
        UiCaptureStart::all().map(line).collect::<Vec<_>>().join(&NEWLINE.to_string())
    }

    /// What the window opened on the capture shows.
    fn shows(&self) -> String {
        let text = match self {
            UiCaptureStart::File(UiCaptureFile::TopBar) => MSG_WINDOW_CAPTURE_TOP_BAR,
            UiCaptureStart::File(UiCaptureFile::InfoBarRefusal) => MSG_WINDOW_CAPTURE_REFUSAL,
            UiCaptureStart::File(UiCaptureFile::Sidebar) => MSG_WINDOW_CAPTURE_SIDEBAR,
            UiCaptureStart::File(UiCaptureFile::Lights) => MSG_WINDOW_CAPTURE_LIGHTS,
            UiCaptureStart::StressTable => MSG_WINDOW_CAPTURE_STRESS_TABLE,
            UiCaptureStart::Page(name) => {
                return named(MSG_WINDOW_CAPTURE_PAGE, &[(fill::NAME, name.as_str().into())]);
            }
        };
        text.to_string()
    }

    /// The page an object's page capture is; none for any other capture.
    pub fn address(&self) -> Option<UiPageAddress> {
        match self {
            UiCaptureStart::Page(name) => UiPageFile::read(name).ok().map(|file| file.address),
            UiCaptureStart::File(_) | UiCaptureStart::StressTable => None,
        }
    }
}

impl UiStartRequest {
    /// What the command line's words, past the program's name, ask for: a word that is no option names the set;
    /// refused for an option the window does not know, and for a capture's name no capture has.
    pub fn read(arguments: &[String]) -> Result<UiStartRequest, String> {
        match arguments {
            [] => Ok(UiStartRequest::Set(None)),
            [set] if !set.starts_with(OPTION_START) => Ok(UiStartRequest::Set(Some(set.into()))),
            [option] if option == LIST_CAPTURES_OPTION => Ok(UiStartRequest::List),
            [option, name @ ..] if option == CAPTURE_OPTION && name.len() <= 1 => {
                let name = name.first().map_or("", String::as_str);
                UiCaptureStart::named(name).map(UiStartRequest::Capture)
            }
            [option, ..] => {
                Err(named(ERR_CLI_UNKNOWN_OPTION, &[(fill::OPTION, option.as_str().into())]))
            }
        }
    }
}
