// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set a person has open, as every front end uses it: the document, its playback, where the person is in it, the
//! operation waiting on a prompt, the dialog open, the drag under way, the clipboard, the status message, the folders
//! files are asked for in, the export under way, what waits until the set is saved, and the launch the command line
//! asked for.

use llamatron_document::Document;
use llamatron_model::commands::outcome::AfterSaving;
use llamatron_playback::launches::Playback;

use crate::clipboard::Clipboard;
use crate::dragging::Drag;
use crate::exporting::ExportUnderWay;
use crate::file_chooser::FileFolders;
use crate::keyboard::MidiKeyboard;
use crate::launch::LaunchProgress;
use crate::navigation::gesture::OpenGesture;
use crate::navigation::Navigation;
use crate::open_dialog::OpenDialog;
use crate::pattern_page::roll_behind::RollBehindFrom;
use crate::prompts::PromptState;
use crate::status::StatusMessage;

/// The set a person has open, with its playback.
pub struct SetSession {
    pub document: Document,
    pub playback: Playback,
    /// Where the person is: the pages open, the sidebar, the region the keys go to and the bars' cursors.
    pub navigation: Navigation,
    /// The operation waiting on a prompt, where one is.
    pub(crate) prompt: Option<PromptState>,
    /// What was last cut or copied on Arrange.
    pub(crate) clipboard: Clipboard,
    /// What the last input told.
    pub(crate) status: StatusMessage,
    /// The dialog open over the page, where one is.
    pub(crate) dialog: Option<OpenDialog>,
    /// The drag under way, where one is.
    pub(crate) drag: Option<Drag>,
    /// The gesture whose changes are one undo step, from its first change until it ends; none before one.
    pub(crate) gesture: Option<OpenGesture>,
    /// The folders the dialog that asks for a file opens in.
    pub(crate) files: FileFolders,
    /// The export under way, or cancelled and not yet ended; none at any other time.
    pub(crate) export: Option<ExportUnderWay>,
    /// What waits until the set is saved, where something does.
    pub(crate) after_saving: Option<AfterSaving>,
    /// The launch the command line asked for, under way; none where it asked for none.
    pub(crate) launch: Option<LaunchProgress>,
    /// The MIDI keyboard: the input opened and the keys held down.
    pub(crate) keyboard: MidiKeyboard,
    /// What the backdrop of the piano roll shown was last worked out from; none before the first.
    pub(crate) roll_behind_from: Option<RollBehindFrom>,
}

impl SetSession {
    pub fn new(document: Document) -> SetSession {
        SetSession {
            document,
            playback: Playback::default(),
            navigation: Navigation::default(),
            prompt: None,
            clipboard: Clipboard::default(),
            status: StatusMessage::default(),
            dialog: None,
            drag: None,
            gesture: None,
            files: FileFolders::default(),
            export: None,
            after_saving: None,
            launch: None,
            keyboard: MidiKeyboard::default(),
            roll_behind_from: None,
        }
    }

    /// Open a set in place of the one open, under the same global settings, whatever played of it stopped, the dialog
    /// that asked for its file closed and what waited until it was saved given up, the person back on Arrange of its
    /// first song.
    pub fn open_set(&mut self, mut document: Document) {
        self.playback.stop();
        self.close_file_dialog();
        self.after_saving = None;
        document.copy_global_file_from(&self.document);
        self.document = document;
        self.navigation.start_over();
    }
}
