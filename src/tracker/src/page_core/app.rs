// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every page reaches: the set being edited, the status line every page shares, what the session remembers, and
//! what a page asks of the stack of pages while its key is handled.

use llamatron_strings::messages;

use crate::dialogs::{Answer, ConfirmDialog, OpensOn};
use crate::document::history::Renames;
use crate::document::Document;
use crate::page_core::page::{Dialog, Layer, Page};
use crate::pages::pattern::rows_view::OPEN_AT_START;
use crate::pages::set::open_page::OpenPage;
use crate::playback::realtime::preview::PatternPreview;
use crate::playback::realtime::transport::Transport;
use crate::preferences::track_instrument::for_new_track;
use crate::preferences::Preferences;
use crate::widgets::geometry::Size;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::tree_view::OpenHeadings;

/// The smallest screen every page fits, and the large one every page is checked at too.
pub const SMALL_WIDTH: usize = 80;
pub const SMALL_HEIGHT: usize = 24;
pub const LARGE_WIDTH: usize = 160;
pub const LARGE_HEIGHT: usize = 50;

/// The dim line above the legend: what the last key did, or why it did nothing, in amber.
#[derive(Default)]
pub struct StatusLine {
    text: String,
    refusal: bool,
}

impl StatusLine {
    pub fn say(&mut self, text: &str) {
        self.text = text.to_string();
        self.refusal = false;
    }

    pub fn refuse(&mut self, text: &str) {
        self.text = text.to_string();
        self.refusal = true;
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.refusal = false;
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_refusal(&self) -> bool {
        self.refusal
    }
}

/// What the session remembers of how the pages were left, which no file keeps.
pub struct Session {
    /// Whether the tracker plays for a recording, which leaves the save mark off the header.
    pub recording: bool,
    /// The settings pages' sections open now, by name.
    pub open_field_sections: OpenHeadings,
    /// The tab each kind of page with a tab box last showed, by the page's name.
    pub chosen_tabs: std::collections::HashMap<String, String>,
    /// Whether the pattern editor shows the piano roll rather than the rows, kept as you move between patterns.
    pub on_roll: bool,
    /// The headings of the pattern editor's Munge dialog left open, which the next Munge dialog opens on.
    pub open_munge_groups: OpenHeadings,
    /// The pattern editor's open sections, by name, kept for the session.
    pub open_sections: OpenHeadings,
    /// Whether Arrange shows its details view, kept for the session.
    pub shows_arrange_details: bool,
    /// The folder the Open page was last in, where the next one starts.
    pub last_set_folder: Option<std::path::PathBuf>,
    /// The folder the MIDI import's picker was last in, where the next one starts.
    pub last_midi_folder: Option<std::path::PathBuf>,
    /// The Live sets the person has said this session may be written over, asked about only the first time.
    pub confirmed_overwrites: Vec<std::path::PathBuf>,
}

impl Default for Session {
    fn default() -> Session {
        Session {
            open_field_sections: Default::default(),
            chosen_tabs: Default::default(),
            on_roll: true,
            open_sections: OpenHeadings::of(&OPEN_AT_START),
            shows_arrange_details: false,
            recording: false,
            last_set_folder: None,
            last_midi_folder: None,
            open_munge_groups: OpenHeadings::default(),
            confirmed_overwrites: Vec::new(),
        }
    }
}

/// What a page asks of the stack, done once its key is handled.
pub enum Request {
    /// A page or a dialog opened over the top.
    Open(Layer),
    Back,
    /// A rename made by a dialog's answer, which every open page follows.
    Renamed(Renames),
    /// The row, by its key, that a dialog's answer puts the cursor of the page it answered on, such as a row it added.
    CursorTo(String),
    /// A dialog's answer, for the page that is on top once the dialog has closed.
    Answer(Answer),
}

/// What every page reaches: the set, the status line, what the session remembers, and the requests of the key in hand.
pub struct App {
    pub document: Document,
    pub status: StatusLine,
    pub session: Session,
    /// Whether FluidSynth is installed to play General MIDI, which offers Listen on a pattern whose song names no Preview
    /// instrument.
    pub fluidsynth_installed: bool,
    /// The settings kept for every set, in the config file; in memory alone for a tracker made for a test.
    pub preferences: Preferences,
    /// The screen's size as last laid out, which a page that fits itself to the whole screen reads.
    pub screen: Size,
    requests: Vec<Request>,
    /// Whether the tracker is to close, once the key that said so is handled.
    pub quitting: bool,
    /// Real-time playback: the sender, the player and what plays.
    pub transport: Transport,
    /// The pattern preview, which plays a pattern or a clip beside the song.
    pub preview: PatternPreview,
}

impl App {
    pub fn new(document: Document) -> App {
        App {
            document,
            status: StatusLine::default(),
            session: Session::default(),
            fluidsynth_installed: false,
            preferences: Preferences::default(),
            screen: Size {
                width: SMALL_WIDTH,
                height: SMALL_HEIGHT,
            },
            requests: Vec::new(),
            quitting: false,
            transport: Transport::default(),
            preview: PatternPreview::default(),
        }
    }

    pub fn show_page(&mut self, page: Box<dyn Page>) {
        self.requests.push(Request::Open(Layer::Page(page)));
    }

    /// Open a dialog over the top, asking one thing.
    pub fn show_dialog(&mut self, dialog: Box<dyn Dialog>) {
        self.requests.push(Request::Open(Layer::Dialog(dialog)));
    }

    /// Show the Open page to pick a set file, which Ctrl+O and the File page's Open do; a set with unsaved changes asks
    /// first.
    pub fn open_set(&mut self) {
        self.unless_unsaved(|app: &mut App| {
            let page = OpenPage::new(app);
            app.show_page(Box::new(page));
        });
    }

    /// Start a new set in place of the open one, after asking where it has unsaved changes, and say so.
    pub fn new_set(&mut self) {
        self.unless_unsaved(|app: &mut App| {
            let instrument =
                |drum: bool| for_new_track(&app.preferences, app.fluidsynth_installed, drum);
            let for_a_notes_track = false;
            let for_a_drum_track = true;
            let main = instrument(for_a_notes_track);
            let drum = instrument(for_a_drum_track);
            match Document::new_set(main, drum) {
                Ok(document) => {
                    app.document = document;
                    app.say(messages::MSG_STARTED_NEW);
                }
                Err(problem) => app.refuse(&problem),
            }
        });
    }

    /// Do something that replaces the open set, at once, or after YES where the set has unsaved changes.
    fn unless_unsaved(&mut self, then: impl Fn(&mut App) + 'static) {
        if !self.document.is_dirty() {
            then(self);
            return;
        }
        let messages = vec![messages::MSG_UNSAVED_CONTINUE.to_string()];
        let question = ConfirmDialog::new(
            messages::MSG_UNSAVED_TITLE,
            messages,
            OpensOn::Yes,
            Asks::ToConfirm,
        );
        let question = question.then(Box::new(move |app: &mut App, _answer: &Answer| then(app)));
        self.show_dialog(Box::new(question));
    }

    pub fn go_back(&mut self) {
        self.requests.push(Request::Back);
    }

    /// Put the cursor of the page a dialog answered on a row, by its key, such as the row the answer added.
    pub fn cursor_to(&mut self, row: &str) {
        self.requests.push(Request::CursorTo(row.to_string()));
    }

    /// Have every open page follow a rename just made, such as an editor's of its own thing.
    pub fn renamed(&mut self, section: &str, old: &str, new: &str) {
        self.requests
            .push(Request::Renamed(Renames::one(section, old, new)));
    }

    /// Hand a dialog's answer to the page that opened it, once the dialog has closed.
    pub fn answer(&mut self, answer: Answer) {
        self.requests.push(Request::Answer(answer));
    }

    pub fn say(&mut self, text: &str) {
        self.status.say(text);
    }

    pub fn refuse(&mut self, text: &str) {
        self.status.refuse(text);
    }

    /// What the pages asked of the stack since last taken, in the order asked, for the tracker to do.
    pub(crate) fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }
}
