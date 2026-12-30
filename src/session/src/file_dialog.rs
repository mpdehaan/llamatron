// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog that asks for a file or a folder: what it asks for, the folder it shows, the row marked there, the name
//! typed under it, and the place the keys are at, each key and click changing one of them.

use std::path::{Path, PathBuf};

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_document::folder::{Folder, FolderRow};
use llamatron_document::typed_path::TypedPath;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_importers::import::IMPORT_MIDI;
use llamatron_model::file::file_job::{FileJob, FileUse, ListedFiles, OPEN_SET, SAVE_SET};
use llamatron_strings::text::files::MSG_OPEN_FOLDER_BUTTON;

use crate::commands::dispatcher::{place_round, BACK_ONE, ON_ONE};
use crate::input::key::Key;
use crate::open_dialog::AnswerButton;

/// What a name typed may contain: the longest path the system takes.
const PATH_LIMIT: TextLimit = TextLimit::ONE_LINE.at_most(1024);

/// What the file or the folder chosen is for: opened as the set, the set saved in it, imported, or an export of a kind
/// written to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileAction {
    Open,
    Save,
    Import,
    Export(ExportKind),
}

impl FileAction {
    /// What the dialog asks for, as the program declares it.
    pub fn job(self) -> &'static FileJob {
        match self {
            FileAction::Open => &OPEN_SET,
            FileAction::Save => &SAVE_SET,
            FileAction::Import => &IMPORT_MIDI,
            FileAction::Export(kind) => kind.job(),
        }
    }
}

/// Where the keys are in the dialog: in the name's box, or on one of its buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilePlace {
    Name,
    Button(AnswerButton),
}

/// What the main button does: it shows a folder, or uses the file, or the folder of an export of several files, at a
/// path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChosenPath {
    Show(PathBuf),
    Use(PathBuf),
}

/// The dialog as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct FileDialog {
    action: FileAction,
    folder: Folder,
    marked: Option<usize>,
    typed: String,
    place: FilePlace,
}

impl FileDialog {
    /// The dialog of an action as it opens on a folder, no row marked, a name offered in its box.
    pub fn new(action: FileAction, folder: Folder, offered: String) -> FileDialog {
        FileDialog { action, folder, marked: None, typed: offered, place: FilePlace::Name }
    }

    /// What the file or the folder chosen is for.
    pub fn action(&self) -> FileAction {
        self.action
    }

    /// What it asks for.
    pub fn job(&self) -> &'static FileJob {
        self.action.job()
    }

    /// The folder it shows.
    pub fn folder(&self) -> &Folder {
        &self.folder
    }

    /// The row marked, where one is.
    pub fn marked(&self) -> Option<usize> {
        self.marked
    }

    /// Where the keys are.
    pub fn place(&self) -> FilePlace {
        self.place
    }

    /// The most characters its box takes.
    pub fn longest_name(&self) -> u32 {
        PATH_LIMIT.longest()
    }

    /// Whether it makes new folders: where a file is written.
    pub fn makes_folders(&self) -> bool {
        self.job().usage == FileUse::Writes
    }

    /// The row marked in the folder, where one is.
    fn marked_row(&self) -> Option<&FolderRow> {
        self.folder.rows().get(self.marked?)
    }

    /// The name in its box: that of the file marked, else the one typed.
    pub fn name(&self) -> &str {
        match self.marked_row() {
            Some(FolderRow::File(entry)) => &entry.name,
            _ => &self.typed,
        }
    }

    /// The folder the main button shows: the one marked, while no name is typed.
    fn marked_folder(&self) -> Option<PathBuf> {
        let row = self.marked_row().filter(|_| self.name().trim().is_empty())?;
        Some(self.folder.row_path(row))
    }

    /// The title of the main button.
    pub fn accept_title(&self) -> &'static str {
        self.marked_folder().map_or(self.job().accept, |_| MSG_OPEN_FOLDER_BUTTON)
    }

    /// What the main button does now; none where neither a name nor a row says.
    pub(crate) fn chosen(&self) -> Option<ChosenPath> {
        if let Some(row @ FolderRow::File(_)) = self.marked_row() {
            return Some(ChosenPath::Use(self.folder.row_path(row)));
        }
        match TypedPath::new(&self.typed, self.folder.path(), self.job()) {
            Some(TypedPath::Folder(path)) => Some(ChosenPath::Show(path)),
            Some(TypedPath::File(path)) => Some(ChosenPath::Use(path)),
            None => self.marked_folder().map(ChosenPath::Show).or_else(|| self.chosen_here()),
        }
    }

    /// The folder shown, used where the job asks for a folder.
    fn chosen_here(&self) -> Option<ChosenPath> {
        let is_folder_asked = self.job().listed == ListedFiles::None;
        is_folder_asked.then(|| ChosenPath::Use(self.folder.path().to_path_buf()))
    }

    /// Show another folder, no row marked and no name typed; refused, and nothing changed, where it cannot be read.
    pub(crate) fn show_folder(&mut self, path: &Path) -> Result<(), Refused> {
        self.folder = Folder::read(path.to_path_buf(), self.job().listed)?;
        self.marked = None;
        self.typed = String::new();
        Ok(())
    }

    /// Put a text in its box, typed in place of the name there.
    pub(crate) fn type_name(&mut self, text: &str) {
        self.typed = PATH_LIMIT.fit(text);
        self.marked = None;
        self.place = FilePlace::Name;
    }

    /// Move the keys to the name's box.
    pub(crate) fn enter_name(&mut self) {
        self.place = FilePlace::Name;
    }

    /// Mark a row, the keys in the name's box.
    pub(crate) fn mark(&mut self, row: usize) {
        self.marked = Some(row.min(self.folder.rows().len().saturating_sub(1)));
        self.place = FilePlace::Name;
    }

    /// A key: Up and Down mark the row before and after, the first where none is marked; Tab and Shift+Tab go round the
    /// name's box and the buttons; Left and Right go along the buttons; ENTER presses the button the keys are on, the
    /// main one from the box.
    pub(crate) fn press(&mut self, key: Key) -> Option<AnswerButton> {
        match (key, self.place) {
            (Key::Up, _) => self.mark(self.marked.map_or(0, |row| row.saturating_sub(1))),
            (Key::Down, _) => self.mark(self.marked.map_or(0, |row| row + 1)),
            (Key::Tab, _) => self.place = self.place_beside(ON_ONE),
            (Key::ShiftTab, _) => self.place = self.place_beside(BACK_ONE),
            (Key::Left | Key::Right, FilePlace::Button(button)) => {
                self.place = FilePlace::Button(button.beside(self.job().buttons(), key));
            }
            (Key::Enter, FilePlace::Button(button)) => return Some(button),
            (Key::Enter, FilePlace::Name) => return Some(AnswerButton::Yes),
            _ => {}
        }
        None
    }

    /// The place a step from the one the keys are at, round the name's box and the buttons in order.
    fn place_beside(&self, by: isize) -> FilePlace {
        let buttons = self.job().buttons().commands().filter_map(AnswerButton::of_command);
        let places: Vec<FilePlace> =
            [FilePlace::Name].into_iter().chain(buttons.map(FilePlace::Button)).collect();
        let at = places.iter().position(|place| *place == self.place).unwrap_or_default();
        places.get(place_round(at, by, places.len())).copied().unwrap_or(FilePlace::Name)
    }
}
