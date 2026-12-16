// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A new set started, or a set file opened in the window, chosen through Open or dropped on it, Open's chooser taking
//! only a set file and starting in the folder a terminal started the program in: asked first where the set open has unsaved
//! changes, as the text UI asks; then whatever plays stopped, the set opened as the program opens one at its start, and
//! the window back on Arrange of its first song, its sidebar and its songs read from it. A file that does not open is
//! refused in the status, the set open kept.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use llamatron_core::editing::refused::Refused;
use llamatron_document::{Document, LoadedDocument};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::SET_EXTENSIONS;
use llamatron_model::file::set_file::OPEN;
use llamatron_session::program_start::open_at_start;
use llamatron_strings::text::messages::MSG_STARTED_NEW;

use crate::window::engine_request::UiFileChoice;
use crate::window::UiWindow;

impl UiWindow {
    /// Ask the system's chooser for a set file to open, only a file of the set's first extension, starting in the
    /// folder the program was started in from a terminal.
    pub(crate) fn ask_set_file(&mut self) {
        let folder = self.open_folder.clone();
        self.choose_file(UiFileChoice::Open { folder, extension: SET_EXTENSIONS[0] });
    }

    /// Open a set file, asking first where the set open has changes not saved.
    pub(crate) fn open_set_file(&mut self, path: String) {
        let file = self.session.document.set_file(self.session.is_drafting());
        self.run_operation(&OPEN, Request::new(Target::Opening { file, path }));
    }

    /// Open a set file now, the window back on Arrange of its first song; refused in the status where it does not
    /// open.
    pub(crate) fn open_set_now(&mut self, path: &str) {
        match open_at_start(Some(Path::new(path))) {
            Ok(LoadedDocument { document, note }) => {
                self.session.open_set(document);
                self.session.tell(note.unwrap_or_default());
            }
            Err(problem) => self.show_refusal(Refused::said(problem)),
        }
    }

    /// Start a new set now, the window back on Arrange of its song, the status saying so.
    pub(crate) fn start_new_set(&mut self) {
        match Document::new_set() {
            Ok(document) => {
                self.session.open_set(document);
                self.session.tell(MSG_STARTED_NEW.to_string());
            }
            Err(problem) => self.show_refusal(Refused::said(problem)),
        }
    }
}

/// The folder the program was started in, where it was started from a terminal; none where it was started from the
/// desktop, which gives it no terminal.
pub(in crate::window) fn terminal_folder() -> Option<PathBuf> {
    if !std::io::stdin().is_terminal() {
        return None;
    }
    std::env::current_dir().ok()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use llamatron_document::Document;

    use crate::description::page::UiPageDescription;
    use crate::description::subwindow::UiSubwindowDescription;
    use crate::subwindows::confirmation::UiAnswer;
    use crate::testing::constants::TEST_SET;
    use crate::window::input::{UiChosenPath, UiDroppedFile, UiUserInput};
    use crate::window::UiWindow;

    /// A set file that is nowhere.
    const NO_SUCH_SET: &str = "no such set.yml";

    /// A set file chosen through Open.
    fn chosen(path: &str) -> UiUserInput {
        UiUserInput::Chosen(UiChosenPath { path: Some(path.to_string()) })
    }

    /// Arrange's scenes as the window shows them now, by name.
    fn scene_names(window: &mut UiWindow) -> Vec<String> {
        match &*window.describe_page() {
            UiPageDescription::Arrange(arrange) => {
                arrange.scenes.iter().map(|row| row.header.name.clone()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// A set file chosen in the window opens it: Arrange shows its first song's scenes, the songs' dropdown lists its
    /// songs, and the top bar names its file, the set open before it gone.
    #[test]
    fn a_set_chosen_through_open_shows_its_first_song_its_songs_and_its_name() {
        let opened = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
        let song = opened.song();
        let scenes: Vec<String> =
            (0..song.scenes().len()).map(|index| song.scene_name(index)).collect();
        let mut window = UiWindow::on_set(None).expect("a new set opens");
        assert_ne!(scene_names(&mut window), scenes, "a new set's song is not the one opened");
        window.perform(chosen(TEST_SET));
        assert_eq!(scene_names(&mut window), scenes, "Arrange shows the opened set's first song");
        let file = opened.file_name().expect("the set has a file");
        assert_eq!(window.set_name(), file, "the top bar names the opened file");
        window.open_songs_picker();
        let UiSubwindowDescription::Dropdown { list, .. } = &window.subwindow else {
            panic!("the songs' dropdown opens");
        };
        let listed: Vec<String> = list.rows.iter().map(|row| row.name().to_string()).collect();
        for name in opened.setlist().song_names() {
            assert!(listed.iter().any(|row| row == name), "the dropdown lists {name}");
        }
    }

    /// Opening over a set with unsaved changes asks first: NO keeps the set open, YES opens the file; a file dropped
    /// that does not open is refused in the status, the set open kept.
    #[test]
    fn opening_over_unsaved_changes_asks_first_and_a_missing_file_is_refused() {
        let mut window = UiWindow::on_set(None).expect("a new set opens");
        let before = scene_names(&mut window);
        window.session.document.change_set(|_| {});
        window.perform(chosen(TEST_SET));
        assert!(window.has_answer(), "unsaved changes are asked about first");
        window.answer(UiAnswer::No);
        assert_eq!(scene_names(&mut window), before, "NO keeps the set open");
        window.perform(chosen(TEST_SET));
        window.answer(UiAnswer::Yes);
        assert_ne!(scene_names(&mut window), before, "YES opens the file");
        let opened = scene_names(&mut window);
        window.perform(UiUserInput::Dropped(UiDroppedFile { path: NO_SUCH_SET.to_string() }));
        assert!(
            window.session.status().is_refusal,
            "a missing file dropped is refused in the status"
        );
        assert_eq!(scene_names(&mut window), opened, "the set open is kept");
    }
}
