// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The maker of the captures: it reads the tracker's screens after keys, walks a page's tabs, and writes each page's
//! file and the sidebar's.

use std::path::{Path, PathBuf};

use llamatron_ux::captured_pages::page_capture::{UiPageFile, UiPageView};
use llamatron_ux::description::details::{UiDetailsDescription, UiPageColor};
use llamatron_ux::keys::constants::PAGEDOWN;
use llamatron_ux::window::page_address::UiPageAddress;
use serde::Serialize;

use crate::choices::UiChoiceReader;
use crate::constants::{
    JSON_EXTENSION, MOST_TABS, NAME_JOIN, NAME_MARK, PAGES, PATTERN_SCREEN, SCREEN, STEPS_SCREEN,
    THREAD_STOPPED, TITLES_JOINED, WRITING_EXTENSION,
};
use crate::screen_pages::{rows_of, tab_capture, tab_row, tab_titles};
use crate::screens::{cursor_lines, UiScreenReader};

/// The screens' reader, the reader of the choice fields' pickers, the folder the captures are written into, and the
/// files written.
pub struct UiCaptureMaker {
    reader: UiScreenReader,
    choices: UiChoiceReader,
    folder: PathBuf,
    pub written: Vec<PathBuf>,
}

impl UiCaptureMaker {
    pub fn of(reader: UiScreenReader, folder: &Path) -> UiCaptureMaker {
        let choices = UiChoiceReader::default();
        UiCaptureMaker { reader, choices, folder: folder.to_path_buf(), written: Vec::new() }
    }

    /// The screen after keys; no lines where the set does not open.
    pub fn screen(&self, keys: &[&str]) -> Vec<String> {
        self.reader.screen(keys, SCREEN).unwrap_or_default()
    }

    /// A pattern's screen after keys, the size of the glass's room for its drawing; no lines where the set does not
    /// open.
    pub fn pattern_screen(&self, keys: &[&str]) -> Vec<String> {
        self.reader.screen(keys, PATTERN_SCREEN).unwrap_or_default()
    }

    /// A pattern's steps after keys, every row of them drawn; no lines where the set does not open.
    pub fn steps_screen(&self, keys: &[&str]) -> Vec<String> {
        self.reader.screen(keys, STEPS_SCREEN).unwrap_or_default()
    }

    /// Every tab of a page the keys reach, PgDn by PgDn, until a tab comes round again or the page has none; each
    /// capture with the rows of the page's tallest tab and its choice fields' choices. Refused where a tab or side is of
    /// no kind known.
    pub fn tabs(
        &mut self,
        keys: &[&str],
        color: UiPageColor,
    ) -> Result<Vec<UiDetailsDescription>, String> {
        let mut captures: Vec<UiDetailsDescription> = Vec::new();
        let mut pressed = keys.to_vec();
        for _ in 0..MOST_TABS {
            let Some(tracker) = self.reader.tracker(&pressed, SCREEN) else {
                break;
            };
            let lines = cursor_lines(&tracker.screen_drawn().lines);
            if tab_row(&lines).is_none() {
                break;
            }
            let unknown = || tab_titles(&lines).join(TITLES_JOINED);
            let mut capture = tab_capture(&lines, color).ok_or_else(unknown)?;
            let title = capture.chosen_tab().map(|tab| tab.title.clone());
            if captures.iter().any(|seen| seen.chosen_tab().map(|tab| tab.title.clone()) == title) {
                break;
            }
            self.choices.read(tracker, &mut capture, color);
            captures.push(capture);
            pressed.push(PAGEDOWN);
        }
        Ok(same_box(captures))
    }

    /// Write a page's file, its tabs' or its views' captures, named by its kind and its object's names.
    pub fn write_page(
        &mut self,
        names: &[&str],
        address: UiPageAddress,
        captures: UiCaptures,
    ) -> Result<(), String> {
        let (tabs, views) = match captures {
            UiCaptures::Tabs(tabs) => (tabs, Vec::new()),
            UiCaptures::Views(views) => (Vec::new(), views),
        };
        let path = self.folder.join(PAGES).join(file_name(names)).with_extension(JSON_EXTENSION);
        self.write(&path, &UiPageFile { address, tabs, views })
    }

    /// Write a value as JSON at a path, its folder made where it is missing: written beside it first and then put in
    /// its place whole, so that a window reading the captures while they are made never reads a file half written.
    pub fn write(&mut self, path: &Path, value: &impl Serialize) -> Result<(), String> {
        let text = serde_json::to_string(value).map_err(|problem| problem.to_string())?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|problem| problem.to_string())?;
        }
        let beside = path.with_extension(WRITING_EXTENSION);
        std::fs::write(&beside, text).map_err(|problem| problem.to_string())?;
        std::fs::rename(&beside, path).map_err(|problem| problem.to_string())?;
        self.written.push(path.to_path_buf());
        Ok(())
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// A maker of the same set and folder for one thread, with no choices read and nothing written yet.
    pub fn apart(&self) -> UiCaptureMaker {
        UiCaptureMaker::of(self.reader.clone(), &self.folder)
    }

    /// Each job's result, every job worked out on a thread of its own with a maker of its own, in the jobs' order;
    /// the first job refused, or a thread that stopped, refuses them all.
    pub fn on_threads<T: Send>(
        &self,
        jobs: Vec<impl FnOnce(&mut UiCaptureMaker) -> Result<T, String> + Send>,
    ) -> Result<Vec<T>, String> {
        std::thread::scope(|scope| {
            let running: Vec<_> = jobs
                .into_iter()
                .map(|job| {
                    let mut own = self.apart();
                    scope.spawn(move || job(&mut own))
                })
                .collect();
            let joined = running
                .into_iter()
                .map(|thread| thread.join().map_err(|_| THREAD_STOPPED.to_string()));
            joined.map(|result| result.and_then(|done| done)).collect()
        })
    }
}

/// A page's captures: a tab each, or a view each.
pub enum UiCaptures {
    Tabs(Vec<UiDetailsDescription>),
    Views(Vec<UiPageView>),
}

/// The captures of one page, each with the rows of its tallest tab, so that the tab box keeps its size.
pub fn same_box(mut captures: Vec<UiDetailsDescription>) -> Vec<UiDetailsDescription> {
    let tallest = captures.iter().map(rows_of).max().unwrap_or_default();
    for capture in &mut captures {
        capture.tab_box.rows = tallest;
    }
    captures
}

/// A page file's name: its kind's and its object's names, each a run of lowercase letters and digits.
fn file_name(names: &[&str]) -> String {
    let words = names.iter().map(|name| {
        let marked: String = name
            .to_lowercase()
            .chars()
            .map(|cell| if cell.is_alphanumeric() { cell } else { NAME_MARK })
            .collect();
        marked.trim_matches(NAME_MARK).to_string()
    });
    words.collect::<Vec<_>>().join(&NAME_JOIN.to_string())
}
