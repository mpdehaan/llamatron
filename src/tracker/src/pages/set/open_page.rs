// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that picks a set to open, or a MIDI file to import.

use std::path::{Path, PathBuf};

use llamatron_importers::import::MidiImport;
use llamatron_session::constants::environment;
use llamatron_session::document::lists::ListedRow;
use llamatron_session::document::Document;
use llamatron_session::drawing::{Align, Styles, INDENT};
use llamatron_session::playback::realtime::backend::device_port_names;
use llamatron_session::playback::silent_instruments::{silent_instrument_lines, Outputs};
use llamatron_strings::{errors, messages};

use crate::constants::pages;
use crate::dialogs::import::ImportDialog;
use crate::dialogs::MessageDialog;
use crate::keybindings::{KeyClass, OpenPage as Keys};
use crate::page_core::everywhere::SET_SUFFIXES;
use crate::page_core::page::{HasKeyClass, Identity, ReportedTime};
use crate::pages::list_page::{on_item, ListKeyEntry, ListPage, ListPageContent, RowSource};
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const PARENT: &str = "..";
const HIDDEN_PREFIX: char = '.';
const MIDI_SUFFIXES: [&str; 2] = [".mid", ".midi"];

static COLUMNS: [TableColumn<'static>; 1] = [TableColumn {
    heading: labels::ColumnHeadings::SELECT_FILE,
    width: None,
    align: Align::Left,
    picks: false,
}];

pub(crate) struct OpenPage {
    folder: PathBuf,
    midi: bool,
}

impl OpenPage {
    pub(crate) fn new(app: &App) -> ListPage<OpenPage> {
        let folder = match &app.view.last_set_folder {
            Some(folder) if folder.is_dir() => folder.clone(),
            _ if Path::new(pages::EXAMPLES).is_dir() => PathBuf::from(pages::EXAMPLES),
            _ => PathBuf::from(pages::THIS_FOLDER),
        };
        ListPage::new(OpenPage { folder, midi: false })
    }

    pub(crate) fn for_midi(app: &App) -> ListPage<OpenPage> {
        let folder = match &app.view.last_midi_folder {
            Some(folder) if folder.is_dir() => folder.clone(),
            _ => std::env::var_os(environment::HOME)
                .map_or_else(|| PathBuf::from(pages::THIS_FOLDER), PathBuf::from),
        };
        ListPage::new(OpenPage { folder, midi: true })
    }

    fn suffixes(&self) -> &'static [&'static str] {
        if self.midi {
            &MIDI_SUFFIXES
        } else {
            &SET_SUFFIXES
        }
    }

    fn remember_folder(&self, app: &mut App) {
        if self.midi {
            app.view.last_midi_folder = Some(self.folder.clone());
        } else {
            app.view.last_set_folder = Some(self.folder.clone());
        }
    }

    fn offer_import(app: &mut App, path: &Path) {
        let file =
            path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        let read = std::fs::read(path)
            .map_err(|problem| problem.to_string())
            .and_then(|bytes| MidiImport::new(&bytes).map_err(|problem| problem.0));
        match read {
            Ok(import) => {
                let song = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().to_string())
                    .unwrap_or_default();
                let dialog = ImportDialog::new(app, import, &song);
                app.show_dialog(Box::new(dialog));
            }
            Err(problem) => {
                let said = named(
                    errors::ERR_CANT_READ_MIDI,
                    &[(fill::FILE, file.as_str().into()), (fill::PROBLEM, problem.as_str().into())],
                );
                let dialog = MessageDialog::new(errors::ERR_CANT_IMPORT_TITLE, vec![said]);
                app.show_dialog(Box::new(dialog));
            }
        }
    }

    fn is_folder(&self, name: &str) -> bool {
        self.folder.join(name).is_dir() && !name.starts_with(HIDDEN_PREFIX)
    }

    fn path_of(&self, name: &str) -> PathBuf {
        let joined = self.folder.join(name);
        if name == PARENT {
            return std::path::absolute(&joined)
                .ok()
                .and_then(|path| path.parent().and_then(Path::parent).map(Path::to_path_buf))
                .unwrap_or(joined);
        }
        joined
    }

    fn shown_path(&self) -> String {
        std::path::absolute(&self.folder)
            .map_or_else(|_| self.folder.display().to_string(), |path| path.display().to_string())
    }

    fn open_file(app: &mut App, path: &Path) {
        match Document::open_with_note(path) {
            Ok(opened) => {
                app.go_back();
                take_up(app, opened.document, opened.note);
            }
            Err(error) => {
                let dialog = MessageDialog::new(errors::ERR_CANT_OPEN_TITLE, vec![error]);
                app.show_dialog(Box::new(dialog));
            }
        }
    }
}

pub(crate) fn take_up(app: &mut App, document: Document, note: Option<String>) {
    let path = document.path().map(|path| path.display().to_string()).unwrap_or_default();
    app.session.document = document;
    app.say(
        &note.unwrap_or_else(|| named(messages::MSG_OPENED, &[(fill::PATH, path.as_str().into())])),
    );
    warn_of_silent_instruments(app);
}

/// Tell in a dialog which of the open set's instruments will not sound here, if any.
pub(crate) fn warn_of_silent_instruments(app: &mut App) {
    let outputs = Outputs {
        fluidsynth_installed: app.session.fluidsynth_installed,
        connected: device_port_names(),
    };
    let lines = silent_instrument_lines(app.session.document.setlist(), &outputs);
    if !lines.is_empty() {
        app.show_dialog(Box::new(MessageDialog::new(errors::ERR_SILENT_INSTRUMENTS_TITLE, lines)));
    }
}

impl HasKeyClass for OpenPage {
    fn name(&self) -> &'static str {
        "OpenPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for OpenPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        if self.midi {
            return vec![labels::Crumb::IMPORT_MIDI.to_string()];
        }
        vec![labels::Crumb::FILE.to_string(), labels::Crumb::OPEN.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SET_FILE)
    }

    fn duration(&self, _app: &App) -> ReportedTime {
        ReportedTime::Nothing
    }
}

impl ListPageContent for OpenPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn row_source(&self) -> RowSource {
        RowSource::Files
    }

    fn name_column_width(&self) -> Option<usize> {
        None
    }

    fn rows(&self, _app: &App) -> Vec<ListedRow> {
        let mut names: Vec<String> = std::fs::read_dir(&self.folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        names.sort_by_key(|name| name.to_lowercase());
        let parent = ListedRow::new(PARENT.to_string(), vec![marks::MSG_PARENT_ROW.to_string()]);
        let mut rows = vec![parent];
        for name in names.iter().filter(|name| self.is_folder(name)) {
            rows.push(ListedRow::new(
                name.clone(),
                vec![named(marks::MSG_FOLDER_ROW, &[(fill::NAME, name.as_str().into())])],
            ));
        }
        for name in &names {
            let lowered = name.to_lowercase();
            if self.suffixes().iter().any(|suffix| lowered.ends_with(suffix)) {
                rows.push(ListedRow::new(name.clone(), vec![name.clone()]));
            }
        }
        rows
    }

    fn lines_above(&self, _app: &App) -> Vec<Text> {
        vec![Text::styled(&format!("{INDENT}{}", self.shown_path()), Styles::DIM), Text::default()]
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }
}

static KEY_ENTRIES: &[ListKeyEntry<OpenPage>] =
    &[ListKeyEntry { binding: &Keys::OPEN, when: on_item, action: OpenPage::open_row }];

impl OpenPage {
    fn open_row(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let path = self.path_of(row?);
        if path.is_dir() {
            self.folder = path;
            self.remember_folder(app);
            return Some(PARENT.to_string());
        }
        self.remember_folder(app);
        if self.midi {
            Self::offer_import(app, &path);
        } else {
            Self::open_file(app, &path);
        }
        None
    }
}

#[cfg(test)]
mod opening_tests {
    use llamatron_core::data::Data;
    use llamatron_midi::MAX_VELOCITY;
    use llamatron_model::file::constants::file_format::PatternRowWords;

    use super::*;
    use crate::testing::scenarios::Scenario;
    use crate::testing::sets::set_path;
    use crate::testing::test_names::TUNE;

    #[test]
    fn a_set_with_a_value_past_its_range_opens_at_once_with_the_nearest_value() {
        let path = set_path("opening/velocity_too_loud.yml");
        let mut tracker = Scenario::MIXED_KINDS.open();
        OpenPage::open_file(&mut tracker.app, &path);
        assert_eq!(tracker.app.session.document.path(), Some(path.as_path()));
        assert!(!tracker.app.session.document.is_dirty());
        let tune = tracker.app.session.document.setlist().pattern(TUNE).expect("the pattern opens");
        let first =
            tune.row(PatternRowWords::VELOCITY).and_then(|row| row.first()).and_then(Data::as_i64);
        assert_eq!(first, Some(MAX_VELOCITY));
    }
}
