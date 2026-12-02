// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Open page: picks a set file to open, starting in the
//! examples folder, or the folder it was last in this session. Ctrl+O shows it from every page. A folder's rows are the
//! folder above, then its folders, then its set files, each sorted by name with capitals ignored.

use std::path::{Path, PathBuf};

use llamatron_importers::import::MidiImport;
use llamatron_model::file::corrections::Correction;
use llamatron_names::{environment, fill, page_names};
use llamatron_strings::{errors, labels, marks, messages, named};

use crate::dialogs::import::ImportDialog;
use crate::dialogs::{Answer, ConfirmDialog, MessageDialog, OpensOn};
use crate::document::{Document, OpenedSet};
use crate::keybindings::{KeyClass, OpenPage as Keys};
use crate::page_core::app::App;
use crate::page_core::everywhere::SET_SUFFIXES;
use crate::page_core::page::{Duration, Identity, Named};
use crate::pages::list_page::{on_a_thing, ListKeyEntry, ListPage, Listing, Row};
use crate::playback::silent_instruments::warn_of_silent_instruments;
use crate::screen::drawing::{Align, Style, INDENT};
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::table::TableColumn;

/// The row of the folder above, and what starts a hidden folder's name.
const PARENT: &str = "..";
const HIDDEN_PREFIX: char = '.';
const MIDI_SUFFIXES: [&str; 2] = [".mid", ".midi"];

static COLUMNS: [TableColumn<'static>; 1] = [TableColumn {
    heading: labels::Column::SELECT_FILE,
    width: None,
    align: Align::Left,
    picks: false,
}];

/// The Open page: a folder's rows, and ENTER going into a folder, or opening a set file, or, as the MIDI import's picker,
/// reading a MIDI file and asking how to import it.
pub struct OpenPage {
    folder: PathBuf,
    /// Whether it picks a MIDI file to import rather than a set to open.
    midi: bool,
}

impl OpenPage {
    /// The Open page in the folder it was last in this session, or the examples folder, or here.
    pub fn new(app: &App) -> ListPage<OpenPage> {
        let folder = match &app.session.last_set_folder {
            Some(folder) if folder.is_dir() => folder.clone(),
            _ if Path::new(page_names::EXAMPLES).is_dir() => PathBuf::from(page_names::EXAMPLES),
            _ => PathBuf::from(page_names::THIS_FOLDER),
        };
        ListPage::new(OpenPage {
            folder,
            midi: false,
        })
    }

    /// The MIDI import's picker, in the folder it was last in this session, or the home folder, since a MIDI file may be
    /// anywhere on the computer.
    pub fn for_midi(app: &App) -> ListPage<OpenPage> {
        let folder = match &app.session.last_midi_folder {
            Some(folder) if folder.is_dir() => folder.clone(),
            _ => std::env::var_os(environment::HOME)
                .map_or_else(|| PathBuf::from(page_names::THIS_FOLDER), PathBuf::from),
        };
        ListPage::new(OpenPage { folder, midi: true })
    }

    /// The endings of the files it lists.
    fn suffixes(&self) -> &'static [&'static str] {
        if self.midi {
            &MIDI_SUFFIXES
        } else {
            &SET_SUFFIXES
        }
    }

    /// Keep the folder shown for the session, so that the next picker of these files starts in it.
    fn remember_folder(&self, app: &mut App) {
        if self.midi {
            app.session.last_midi_folder = Some(self.folder.clone());
        } else {
            app.session.last_set_folder = Some(self.folder.clone());
        }
    }

    /// Read a MIDI file and ask how to import it, or say in a dialog why it cannot be read.
    fn offer_import(app: &mut App, path: &Path) {
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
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
                    &[
                        (fill::FILE, file.as_str().into()),
                        (fill::PROBLEM, problem.as_str().into()),
                    ],
                );
                let told = MessageDialog::new(errors::ERR_CANT_IMPORT_TITLE, vec![said]);
                app.show_dialog(Box::new(told));
            }
        }
    }

    /// Whether a name in the folder is a folder the picker shows, hidden ones left out.
    fn is_folder(&self, name: &str) -> bool {
        self.folder.join(name).is_dir() && !name.starts_with(HIDDEN_PREFIX)
    }

    /// The path a row leads to, the folder above taken as its parent.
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

    /// The whole path of the folder, which the page shows over its rows.
    fn shown_path(&self) -> String {
        std::path::absolute(&self.folder).map_or_else(
            |_| self.folder.display().to_string(),
            |path| path.display().to_string(),
        )
    }

    /// Open a set file in place of the set open now, and say so; a file that cannot be opened is told in a dialog, saying
    /// why.
    fn open_file(app: &mut App, path: &Path) {
        match Document::open_corrected(path) {
            Ok(opened) if opened.corrections.is_empty() => {
                app.go_back();
                take_up(app, opened.document, opened.note);
            }
            Ok(opened) => {
                app.go_back();
                offer_corrected(app, opened);
            }
            Err(error) => {
                let told = MessageDialog::new(errors::ERR_CANT_OPEN_TITLE, vec![error]);
                app.show_dialog(Box::new(told));
            }
        }
    }
}

/// The most corrections the Corrections dialog lists, the rest counted, so that it fits with each on two lines.
const MOST_CORRECTIONS_SHOWN: usize = 4;

/// Open a set in place of the set open now, and say so, or say what converting its older file changed.
pub fn take_up(app: &mut App, document: Document, note: Option<String>) {
    let path = document
        .path()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    app.document = document;
    app.say(
        &note.unwrap_or_else(|| named(messages::MSG_OPENED, &[(fill::PATH, path.as_str().into())])),
    );
    warn_of_silent_instruments(app);
}

/// Ask whether to open a set whose file's values had to be corrected, listing the corrections, and open it on YES; on NO
/// nothing opens.
pub fn offer_corrected(app: &mut App, opened: OpenedSet) {
    let OpenedSet {
        document,
        corrections,
        note,
    } = opened;
    let file = document.file_name().unwrap_or_default();
    let shown = corrections.len().min(MOST_CORRECTIONS_SHOWN);
    let mut lines = vec![named(
        messages::MSG_CORRECTIONS_INTRO,
        &[(fill::FILE, file.as_str().into())],
    )];
    lines.extend(corrections[..shown].iter().map(Correction::described));
    if corrections.len() > shown {
        lines.push(named(
            messages::MSG_CORRECTIONS_MORE,
            &[(fill::COUNT, ((corrections.len() - shown) as i64).into())],
        ));
    }
    lines.push(messages::MSG_CORRECTIONS_WARNING.to_string());
    let offered = std::cell::RefCell::new(Some((document, note)));
    let dialog = ConfirmDialog::new(
        messages::MSG_CORRECTIONS_TITLE,
        lines,
        OpensOn::Yes,
        Asks::ToConfirm,
    )
    .then(Box::new(move |app: &mut App, _: &Answer| {
        if let Some((document, note)) = offered.borrow_mut().take() {
            take_up(app, document, note);
        }
    }));
    app.show_dialog(Box::new(dialog));
}

impl Named for OpenPage {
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
        vec![
            labels::Crumb::FILE.to_string(),
            labels::Crumb::OPEN.to_string(),
        ]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SET_FILE)
    }

    fn duration(&self, _app: &App) -> Duration {
        Duration::Nothing
    }
}

impl Listing for OpenPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn can_add(&self) -> bool {
        false
    }

    fn name_column_width(&self) -> Option<usize> {
        None
    }

    fn rows(&self, _app: &App) -> Vec<Row> {
        let mut names: Vec<String> = std::fs::read_dir(&self.folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        names.sort_by_key(|name| name.to_lowercase());
        let parent = Row::new(PARENT.to_string(), vec![marks::MSG_PARENT_ROW.to_string()]);
        let mut rows = vec![parent];
        for name in names.iter().filter(|name| self.is_folder(name)) {
            rows.push(Row::new(
                name.clone(),
                vec![named(
                    marks::MSG_FOLDER_ROW,
                    &[(fill::NAME, name.as_str().into())],
                )],
            ));
        }
        for name in &names {
            let lowered = name.to_lowercase();
            if self
                .suffixes()
                .iter()
                .any(|suffix| lowered.ends_with(suffix))
            {
                rows.push(Row::new(name.clone(), vec![name.clone()]));
            }
        }
        rows
    }

    fn lines_above(&self, _app: &App) -> Vec<Text> {
        vec![
            Text::styled(&format!("{INDENT}{}", self.shown_path()), Style::DIM),
            Text::default(),
        ]
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        OFFERS
    }
}

/// The Open page's own key: ENTER opens the folder or the file under the cursor.
static OFFERS: &[ListKeyEntry<OpenPage>] = &[ListKeyEntry {
    binding: &Keys::OPEN,
    when: on_a_thing,
    action: OpenPage::open_row,
}];

impl OpenPage {
    /// ENTER: a folder shown, the cursor on its way back up, or a file opened or offered to import.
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
mod corrections_tests {
    use super::*;
    use crate::keybindings::ConfirmDialog as ConfirmKeys;
    use crate::keys::shown::first_key;
    use crate::main::tracker::Tracker;
    use crate::testing::scenarios::Scenario;
    use crate::testing::screen_reader::Screen;

    /// A set whose file needed corrections opens only after the Corrections dialog, listing them, is answered YES, and
    /// then opens unsaved.
    #[test]
    fn a_corrected_set_opens_unsaved_after_yes() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/velocity_too_loud.yml");
        let mut tracker = tracker_offered(&path);
        let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
        assert!(title.contains(messages::MSG_CORRECTIONS_TITLE), "{title}");
        assert!(
            tracker.app.document.path().is_none(),
            "nothing opens before the answer"
        );
        tracker.press(first_key(&ConfirmKeys::ANSWER));
        assert_eq!(tracker.app.document.path(), Some(path.as_path()));
        assert!(tracker.app.document.is_dirty());
    }

    /// A set with a generator of a kind there is no generator for opens only after the dialog, which names the
    /// generator and its kind, is answered YES, and then opens unsaved.
    #[test]
    fn a_generator_of_an_unknown_kind_is_named_before_the_set_opens() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/generator_of_unknown_kind.yml");
        let mut tracker = tracker_offered(&path);
        let generator = "ghost";
        let kind = "sparkler";
        let said = named(
            messages::MSG_CORRECTED_UNKNOWN_KIND,
            &[(fill::NAME, generator.into()), (fill::KIND, kind.into())],
        );
        // The line wraps in the dialog's box after its first clause.
        let clause = said.split(',').next().expect("the line's first clause");
        assert!(Screen::of(&tracker).shows(clause), "{said}");
        assert!(tracker.app.document.path().is_none());
        tracker.press(first_key(&ConfirmKeys::ANSWER));
        assert_eq!(tracker.app.document.path(), Some(path.as_path()));
        assert!(tracker.app.document.is_dirty());
    }

    /// The tracker on a set with no file, offered a set whose file needed corrections.
    fn tracker_offered(path: &Path) -> Tracker {
        let opened = Document::open_corrected(path).expect("the set opens corrected");
        assert!(!opened.corrections.is_empty());
        let mut tracker = Scenario::MIXED_KINDS.open();
        offer_corrected(&mut tracker.app, opened);
        tracker.process_requests();
        tracker
    }
}
