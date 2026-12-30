// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A new set started, or a set file opened in the window, chosen through Open or dropped on it: asked first where the
//! set open has unsaved changes; then whatever plays stopped, the set opened as the program opens one at its start,
//! and the window back on Arrange of its first song. A file that does not open is refused in the status.

use std::path::Path;

use llamatron_core::editing::refused::Refused;
use llamatron_document::{Document, LoadedDocument};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::set_file::OPEN;
use llamatron_session::program_start::open_at_start;
use llamatron_strings::text::messages::MSG_STARTED_NEW;

use crate::window::UiWindow;

impl UiWindow {
    /// Open a set file, asking first where the set open has changes not saved.
    pub(crate) fn open_set_file(&mut self, path: String) {
        let file = self.session.document.set_file();
        self.run_operation(&OPEN, Request::new(Target::Opening { file, path }));
    }

    /// Open a set file now, the window back on Arrange of its first song, the tracks that cannot play told in a dialog;
    /// refused in the status where it does not open.
    pub(crate) fn open_set_now(&mut self, path: &str) {
        match open_at_start(Some(Path::new(path))) {
            Ok(LoadedDocument { document, note }) => {
                self.session.open_set(document);
                self.session.tell(note.unwrap_or_default());
                self.session.tell_unplayable_tracks();
            }
            Err(problem) => self.session.show_refusal(Refused::said(problem.into_message())),
        }
    }

    /// Start a new set now, the window back on Arrange of its song, the status saying so.
    pub(crate) fn start_new_set(&mut self) {
        match Document::new_set() {
            Ok(document) => {
                self.session.open_set(document);
                self.session.tell(MSG_STARTED_NEW.to_string());
            }
            Err(problem) => self.session.show_refusal(Refused::said(problem.into_message())),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use llamatron_document::Document;
    use llamatron_model::commands::action::DialogAnswer;
    use llamatron_model::commands::command::Command;
    use llamatron_session::commands::host::CommandHost as _;

    use crate::description::page::UiPageDescription;
    use crate::description::subwindow::UiSubwindowDescription;
    use crate::testing::choose_path;
    use crate::testing::constants::TEST_SET;
    use crate::window::input::{UiChosenAction, UiDroppedFile, UiUserInput};
    use crate::window::UiWindow;

    /// A set file that is nowhere.
    const NO_SUCH_SET: &str = "no such set.yml";

    /// The tests' set chosen through Open.
    fn open_test_set(window: &mut UiWindow) {
        window.perform(UiUserInput::Action(UiChosenAction { action: Command::Open }));
        choose_path(window, Path::new(TEST_SET));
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
        open_test_set(&mut window);
        assert_eq!(scene_names(&mut window), scenes, "Arrange shows the opened set's first song");
        let file = opened.file_name().expect("the set has a file");
        assert_eq!(window.set_name(), file, "the top bar names the opened file");
        window.session.ask_song();
        let UiSubwindowDescription::Dropdown { list, .. } = &window.subwindow() else {
            panic!("the songs' dropdown opens");
        };
        let listed: Vec<String> = list.rows.iter().map(|row| row.name().to_string()).collect();
        for name in opened.setlist().song_names() {
            assert!(listed.iter().any(|row| row == name), "the dropdown lists {name}");
        }
    }

    /// Opening over a set with unsaved changes asks first: Cancel leaves the set open, and "Open without saving" opens
    /// the file; a file dropped that does not open is refused in the status, and the set stays open.
    #[test]
    fn opening_over_unsaved_changes_asks_first_and_a_missing_file_is_refused() {
        let mut window = UiWindow::on_set(None).expect("a new set opens");
        let before = scene_names(&mut window);
        window.session.document.change_set(|_| {});
        open_test_set(&mut window);
        assert!(window.session.prompt().is_some(), "unsaved changes are asked about first");
        window.answer_dialog(DialogAnswer::No);
        assert_eq!(scene_names(&mut window), before, "Cancel leaves the set open");
        open_test_set(&mut window);
        window.answer_dialog(DialogAnswer::Discard);
        assert_ne!(scene_names(&mut window), before, "the file opens without saving");
        let opened = scene_names(&mut window);
        window.perform(UiUserInput::Dropped(UiDroppedFile { path: NO_SUCH_SET.to_string() }));
        assert!(
            window.session.status().is_refusal,
            "a missing file dropped is refused in the status"
        );
        assert_eq!(scene_names(&mut window), opened, "the set stays open");
    }
}
