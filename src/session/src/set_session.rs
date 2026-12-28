// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set a person has open, as every front end holds it: the document, its playback, where the person is in it, a
//! draft held over the set while one is open, the operation waiting on a prompt, the dialog open, the drag under way,
//! the clipboard, the status message, the folder Open's chooser starts in, what the chooser waits to answer, the exports
//! written over, the export under way, quitting once saved, and the launch the command line asked for.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use llamatron_document::Document;
use llamatron_model::file::set_file::SetFile;
use llamatron_playback::launches::Playback;

use crate::clipboard::Clipboard;
use crate::dragging::Drag;
use crate::exporting::ExportUnderWay;
use crate::file_chooser::FileChoice;
use crate::keyboard::MidiKeyboard;
use crate::launch::LaunchProgress;
use crate::navigation::gesture::OpenGesture;
use crate::navigation::Navigation;
use crate::open_dialog::OpenDialog;
use crate::pattern_page::roll_behind::RollBehindFrom;
use crate::program_start::terminal_folder;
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
    /// The set being edited, kept behind a draft that every page edits and plays meanwhile, as the pattern editor does
    /// on a tune the song wizard has made and not yet put in a song.
    behind_draft: Option<Document>,
    /// The song a person is making, in a set of its own, while a part of it is listened to; none at any other time.
    pub(crate) heard_song: Option<Box<Document>>,
    /// The folder Open's chooser starts in while the program runs: the folder of the set last opened in place of
    /// another, else the one the program was started in from a terminal; none where the system chooses.
    pub(crate) open_folder: Option<PathBuf>,
    /// What the system's chooser was asked for, while it waits on its answer.
    pub(crate) choosing: Option<FileChoice>,
    /// The exports written over while the program runs, which are not asked about again.
    pub(crate) overwritten_exports: BTreeSet<PathBuf>,
    /// The export under way, or cancelled and not yet ended; none at any other time.
    pub(crate) export: Option<ExportUnderWay>,
    pub(crate) is_quitting: bool,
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
            behind_draft: None,
            heard_song: None,
            open_folder: None,
            choosing: None,
            overwritten_exports: BTreeSet::new(),
            export: None,
            is_quitting: false,
            launch: None,
            keyboard: MidiKeyboard::default(),
            roll_behind_from: None,
        }
    }

    /// Open a set in place of the one open, under the same global settings, whatever played of it stopped, the person
    /// back on Arrange of its first song, and Open's chooser starting next in the set's folder where it has a file.
    pub fn open_set(&mut self, mut document: Document) {
        self.playback.stop();
        if let Some(folder) = document.path().and_then(Path::parent) {
            self.open_folder = Some(folder.to_path_buf());
        }
        document.copy_global_file_from(&self.document);
        self.document = document;
        self.navigation.start_over();
    }

    /// Open's chooser starting in the folder the program was started in, where a terminal started it.
    pub fn start_open_in_terminal_folder(&mut self) {
        self.open_folder = terminal_folder();
    }

    /// Hold a draft of a set over the set being edited, under the same global settings: every page opened meanwhile edits and plays the draft, and the
    /// set cannot be saved, opened over or exported until the draft is closed. Nothing of either set plays on.
    pub fn open_draft(&mut self, mut draft: Document) {
        self.playback.stop();
        draft.copy_global_file_from(&self.document);
        self.behind_draft = Some(std::mem::replace(&mut self.document, draft));
    }

    /// Put the set being edited back, under the global settings as the draft left them, and hand back the draft that
    /// was held over it; None where none was.
    pub fn close_draft(&mut self) -> Option<Document> {
        let mut behind = self.behind_draft.take()?;
        self.playback.stop();
        behind.copy_global_file_from(&self.document);
        Some(std::mem::replace(&mut self.document, behind))
    }

    /// Whether a draft is held over the set being edited.
    pub fn is_drafting(&self) -> bool {
        self.behind_draft.is_some()
    }

    /// The set's file as the session holds it, which Save, Quit and New set act on.
    pub fn set_file(&self) -> SetFile {
        self.document.set_file(self.is_drafting())
    }
}
