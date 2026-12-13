// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The state that every page shares.

use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::generators::constants::generators;
use llamatron_session::document::history::Renames;
use llamatron_session::document::Document;
use llamatron_session::playback::realtime::preview::PatternPreview;
use llamatron_session::playback::realtime::transport::Transport;

use crate::constants::pages;
use crate::dialogs::DialogAnswer;
use crate::page_core::page::{Dialog, Layer, Page};
use crate::widgets::geometry::Size;
use crate::widgets::panels::tree_view::OpenHeadings;

pub(crate) const SMALL_WIDTH: usize = 80;
pub(crate) const SMALL_HEIGHT: usize = 24;

#[derive(Default)]
pub(crate) struct StatusMessage {
    text: String,
    is_refusal: bool,
}

impl StatusMessage {
    pub(crate) fn say(&mut self, text: &str) {
        self.text = text.to_string();
        self.is_refusal = false;
    }

    pub(crate) fn refuse(&mut self, text: &str) {
        self.text = text.to_string();
        self.is_refusal = true;
    }

    pub(crate) fn clear(&mut self) {
        self.text.clear();
        self.is_refusal = false;
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn is_refusal(&self) -> bool {
        self.is_refusal
    }
}

pub(crate) const OPEN_AT_START: [&str; 2] = [pages::BASICS, generators::TIMING];

pub(crate) struct RememberedView {
    pub(crate) recording: bool,
    /// A take's visualizer fills the whole window, so Arrange's clip area keeps its clips (take_screen).
    pub(crate) visualizer_fills_screen: bool,
    pub(crate) open_field_sections: OpenHeadings,
    pub(crate) chosen_tabs: std::collections::HashMap<String, String>,
    pub(crate) on_roll: bool,
    pub(crate) open_munge_groups: OpenHeadings,
    pub(crate) open_sections: OpenHeadings,
    pub(crate) shows_arrange_details: bool,
    pub(crate) last_set_folder: Option<std::path::PathBuf>,
    pub(crate) last_midi_folder: Option<std::path::PathBuf>,
    pub(crate) confirmed_overwrites: Vec<std::path::PathBuf>,
    pub(crate) track_side: TrackSide,
    /// The voice of a kit whose settings its page shows, counted from 0.
    pub(crate) kit_voice: usize,
}

/// The side of a track's page that was open last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TrackSide {
    #[default]
    Track,
    Instrument,
}

impl Default for RememberedView {
    fn default() -> RememberedView {
        RememberedView {
            open_field_sections: Default::default(),
            chosen_tabs: Default::default(),
            on_roll: true,
            open_sections: OpenHeadings::of(&OPEN_AT_START),
            shows_arrange_details: false,
            recording: false,
            visualizer_fills_screen: false,
            last_set_folder: None,
            last_midi_folder: None,
            open_munge_groups: OpenHeadings::default(),
            confirmed_overwrites: Vec::new(),
            track_side: TrackSide::default(),
            kit_voice: 0,
        }
    }
}

pub(crate) enum PageRequest {
    Open(Layer),
    Back,
    Renamed(Renames),
    CursorTo(String),
    Answer(DialogAnswer),
    OpenSet,
    NewSet,
}

pub struct App {
    pub(crate) document: Document,
    pub(crate) status: StatusMessage,
    pub(crate) session: RememberedView,
    pub fluidsynth_installed: bool,
    pub screen: Size,
    pub(crate) is_key_held: bool,
    requests: Vec<PageRequest>,
    pub quitting: bool,
    pub(crate) transport: Transport,
    pub(crate) preview: PatternPreview,
    /// The set being edited, kept behind a draft that every page edits and plays meanwhile, as the pattern editor does
    /// on a tune the song wizard has made and not yet put in a song.
    behind_draft: Option<Document>,
}

impl App {
    pub(crate) fn new(document: Document) -> App {
        App {
            document,
            status: StatusMessage::default(),
            session: RememberedView::default(),
            fluidsynth_installed: false,
            screen: Size { width: SMALL_WIDTH, height: SMALL_HEIGHT },
            is_key_held: false,
            requests: Vec::new(),
            quitting: false,
            transport: Transport::default(),
            preview: PatternPreview::default(),
            behind_draft: None,
        }
    }

    /// Hold a draft of a set over the set being edited: every page opened meanwhile edits and plays the draft, and the
    /// set cannot be saved, opened over or exported until the draft is closed. Nothing of either set plays on.
    pub(crate) fn open_draft(&mut self, draft: Document) {
        self.preview.stop();
        self.transport.stop_all();
        self.behind_draft = Some(std::mem::replace(&mut self.document, draft));
    }

    /// Put the set being edited back, and hand back the draft that was held over it; None where none was.
    pub(crate) fn close_draft(&mut self) -> Option<Document> {
        let behind = self.behind_draft.take()?;
        self.preview.stop();
        self.transport.stop_all();
        Some(std::mem::replace(&mut self.document, behind))
    }

    /// Whether a draft is held over the set being edited.
    pub(crate) fn is_drafting(&self) -> bool {
        self.behind_draft.is_some()
    }

    pub(crate) fn show_page(&mut self, page: Box<dyn Page>) {
        self.requests.push(PageRequest::Open(Layer::Page(page)));
    }

    pub(crate) fn show_dialog(&mut self, dialog: Box<dyn Dialog>) {
        self.requests.push(PageRequest::Open(Layer::Dialog(dialog)));
    }

    pub(crate) fn open_set(&mut self) {
        self.requests.push(PageRequest::OpenSet);
    }

    pub(crate) fn new_set(&mut self) {
        self.requests.push(PageRequest::NewSet);
    }

    pub(crate) fn go_back(&mut self) {
        self.requests.push(PageRequest::Back);
    }

    pub(crate) fn replace_page(&mut self, page: Box<dyn Page>) {
        self.go_back();
        self.show_page(page);
    }

    pub(crate) fn cursor_to(&mut self, row: &str) {
        self.requests.push(PageRequest::CursorTo(row.to_string()));
    }

    pub(crate) fn renamed(&mut self, section: &str, old: &str, new: &str) {
        self.requests.push(PageRequest::Renamed(Renames::one(section, old, new)));
    }

    pub(crate) fn answer(&mut self, answer: DialogAnswer) {
        self.requests.push(PageRequest::Answer(answer));
    }

    pub(crate) fn say(&mut self, text: &str) {
        self.status.say(text);
    }

    pub(crate) fn refuse(&mut self, text: &str) {
        self.status.refuse(text);
    }

    /// A value the program took, or None where it was refused, the refusal said on the status line.
    pub(crate) fn taken<V>(&mut self, value: Result<V, ValueError>) -> Option<V> {
        value.map_err(|refusal| self.refuse(&refusal.into_message())).ok()
    }

    pub(crate) fn take_requests(&mut self) -> Vec<PageRequest> {
        std::mem::take(&mut self.requests)
    }
}
