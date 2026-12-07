// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker itself: the stack of pages, the keys that work everywhere, undo and redo, and
//! drawing the screen.

use llamatron_names::{characters, fill};
use llamatron_strings::{errors, marks, messages, named};

use crate::dialogs::about::AboutDialog;
use crate::dialogs::{Answer, HelpDialog};
use crate::document::history::Renames;
use crate::document::{Document, HistoryStep};
use crate::keybindings::{Binding, Page as PageKeys};
use crate::keys::shown::KeyItem;
use crate::main::page_stack::PageStack;
use crate::main::replacing_set::{new_set, open_set};
use crate::page_core::app::{App, Request};
use crate::page_core::everywhere::save;
use crate::page_core::page::{page_drawn, Dialog, Drawn, Keyed, Layer, ListenOwner, Page};
use crate::pages::listening::{is_previewing, stop_every_preview};
use crate::pages::main_page::MainPage;
use crate::pages::not_ported::NotPorted;
use crate::playback::exporting::export;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::panels::dialog::{box_area, fit_to_height, overlay_dialog};

#[derive(Clone, Copy)]
enum HistoryDirection {
    Undo,
    Redo,
}

struct HistoryMessages {
    done: &'static str,
    nothing: &'static str,
    refused: &'static str,
}

impl HistoryDirection {
    fn said(self) -> HistoryMessages {
        match self {
            HistoryDirection::Undo => HistoryMessages {
                done: messages::MSG_UNDONE,
                nothing: messages::MSG_NOTHING_TO_UNDO,
                refused: errors::ERR_CANNOT_UNDO,
            },
            HistoryDirection::Redo => HistoryMessages {
                done: messages::MSG_RESTORED,
                nothing: messages::MSG_NOTHING_TO_REDO,
                refused: errors::ERR_CANNOT_REDO,
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UndoRecording {
    Edit,
    HistoryStep,
}

struct EverywhereKey {
    binding: &'static Binding,
    action: fn(&mut Tracker),
    undo_recording: UndoRecording,
}

static EVERYWHERE_KEYS: &[EverywhereKey] = &[
    EverywhereKey {
        binding: &PageKeys::SAVE,
        action: |tracker| save(&mut tracker.app, None),
        undo_recording: UndoRecording::Edit,
    },
    EverywhereKey {
        binding: &PageKeys::OPEN_SET,
        action: |tracker| tracker.app.open_set(),
        undo_recording: UndoRecording::Edit,
    },
    EverywhereKey {
        binding: &PageKeys::EXPORT,
        action: |tracker| export(&mut tracker.app),
        undo_recording: UndoRecording::Edit,
    },
    EverywhereKey {
        binding: &PageKeys::SILENCE,
        action: Tracker::silence,
        undo_recording: UndoRecording::Edit,
    },
    EverywhereKey {
        binding: &PageKeys::UNDO,
        action: |tracker| tracker.step_history(HistoryDirection::Undo),
        undo_recording: UndoRecording::HistoryStep,
    },
    EverywhereKey {
        binding: &PageKeys::REDO,
        action: |tracker| tracker.step_history(HistoryDirection::Redo),
        undo_recording: UndoRecording::HistoryStep,
    },
    EverywhereKey {
        binding: &PageKeys::HELP,
        action: Tracker::show_help,
        undo_recording: UndoRecording::Edit,
    },
    EverywhereKey {
        binding: &PageKeys::ABOUT,
        action: |tracker| tracker.app.show_dialog(Box::new(AboutDialog::new())),
        undo_recording: UndoRecording::Edit,
    },
    EverywhereKey {
        binding: &PageKeys::QUIT_NOW,
        action: |tracker| tracker.app.quitting = true,
        undo_recording: UndoRecording::Edit,
    },
];

pub struct Tracker {
    pub app: App,
    pages: PageStack,
    /// The number of open pages when a preview started. Leaving the page that started it stops the
    /// preview.
    preview_depth: Option<usize>,
}

impl Tracker {
    pub fn new(document: Document) -> Tracker {
        Tracker {
            app: App::new(document),
            pages: PageStack::new(Box::new(MainPage::new())),
            preview_depth: None,
        }
    }

    pub fn stack_names(&self) -> Vec<String> {
        self.pages.stack_names()
    }

    pub fn available_keys(&self) -> Vec<KeyItem> {
        self.top().page_key_table(&self.app)
    }

    pub fn depth(&self) -> usize {
        self.pages.count()
    }

    pub fn top(&self) -> &dyn Keyed {
        self.pages.top()
    }

    pub fn top_page(&self) -> Option<&dyn Page> {
        self.pages.page_at(self.pages.count() - 1)
    }

    pub fn top_is_ported(&self) -> bool {
        !self.pages.top_is_not_ported()
    }

    pub fn top_dialog(&self) -> Option<&dyn Dialog> {
        self.pages.top_dialog()
    }

    /// F1 does not work in a dialog, so this is always about a page.
    fn make_help(&self) -> HelpDialog {
        let (_, page) = self.pages.under_dialogs();
        let place = page
            .identity()
            .crumbs(&self.app)
            .join(marks::MSG_CRUMB_SEPARATOR);
        // F1 only closes its own dialog. Leaving it out also puts Undo and Redo in one column.
        let everywhere: Vec<KeyItem> = self
            .everywhere_keys()
            .into_iter()
            .filter(|item| !item.is(&PageKeys::HELP))
            .collect();
        HelpDialog::new(&place, everywhere, page.page_key_table(&self.app))
    }

    fn everywhere_keys(&self) -> Vec<KeyItem> {
        EVERYWHERE_KEYS
            .iter()
            .map(|key| KeyItem::of(&PageKeys::CLASS, key.binding))
            .collect()
    }

    pub fn press(&mut self, key: &str) {
        let depth = self.listen_depth();
        let was_previewing = is_previewing(&self.app);
        // Lays out before the key, so that it acts where the cursor is shown, and after it, for the
        // next drawing.
        self.lay_out();
        self.press_into_top(key);
        self.stop_preview_if_left(depth, was_previewing);
        self.lay_out();
    }

    /// How many pages are open up to the one whose leaving would stop a Listen started now.
    pub fn listen_depth(&self) -> usize {
        let depth = self.pages.count();
        match self.top_page().map(Page::listen_owner) {
            Some(ListenOwner::PageUnder) => depth - 1,
            Some(ListenOwner::ThisPage) | None => depth,
        }
    }

    /// Stops a preview when its page is left. A song played from Arrange continues.
    fn stop_preview_if_left(&mut self, depth: usize, was_previewing: bool) {
        let is_previewing_now = is_previewing(&self.app);
        if !is_previewing_now {
            self.preview_depth = None;
        } else if !was_previewing {
            self.preview_depth = Some(depth);
        } else if self
            .preview_depth
            .is_some_and(|from| self.pages.count() < from)
        {
            stop_every_preview(&mut self.app);
            self.preview_depth = None;
        }
    }

    fn press_into_top(&mut self, key: &str) {
        if self.type_into_top(key) {
            return;
        }
        let Some(item) = self.find_key_on_top(key) else {
            return;
        };
        if !self.pages.top_is_dialog() {
            self.app.status.clear();
        }
        let everywhere = EVERYWHERE_KEYS
            .iter()
            .find(|everywhere| item.is(everywhere.binding));
        match everywhere {
            Some(everywhere) => (everywhere.action)(self),
            None => self.pages.top_mut().press(&mut self.app, &item, key),
        }
        if everywhere
            .is_some_and(|everywhere| everywhere.undo_recording == UndoRecording::HistoryStep)
        {
            return;
        }
        self.app.document.record_edit();
        self.process_requests();
    }

    fn type_into_top(&mut self, key: &str) -> bool {
        let Some(character) = typed_character(key).filter(|_| self.pages.top().takes_text()) else {
            return false;
        };
        if !self.pages.top_is_dialog() {
            self.app.status.clear();
        }
        self.pages.top_mut().type_text(&mut self.app, character);
        true
    }

    /// In a dialog, only its own keys work. That is why F1 closes the help and does not open it
    /// again.
    fn find_key_on_top(&self, key: &str) -> Option<KeyItem> {
        let page = self.pages.top();
        let mut table: Vec<KeyItem> = Vec::new();
        if !self.pages.top_is_dialog() {
            table = self.everywhere_keys();
        }
        table.extend(page.page_key_table(&self.app));
        table.into_iter().find(|item| item.keys.contains(&key))
    }

    fn show_help(&mut self) {
        let help = self.make_help();
        self.app.show_dialog(Box::new(help));
    }

    fn silence(&mut self) {
        let said = self.app.transport.silence_everything(&self.app.document);
        self.app.say(&said);
    }

    /// Closes the top layer, and tells the one under it that it is on top again.
    fn close_top(&mut self) {
        self.pages.close_top();
        self.pages.top_mut().returned_to(&mut self.app);
    }

    fn deliver_answer(&mut self, answer: Answer) {
        let answered = self.pages.count() - 1;
        self.pages.top_mut().answered(&mut self.app, answer);
        let requests = self.app.take_requests();
        for request in requests {
            match request {
                Request::Open(page) => self.pages.open(page),
                Request::Renamed(renames) => self.follow_renames(&renames),
                Request::CursorTo(row) => self.go_to_row(answered, &row),
                _ => {}
            }
        }
    }

    pub fn process_requests(&mut self) {
        // A request can lead to more requests.
        loop {
            let requests = self.app.take_requests();
            if requests.is_empty() {
                break;
            }
            for request in requests {
                self.process_request(request);
            }
        }
        self.lay_out();
    }

    fn process_request(&mut self, request: Request) {
        match request {
            Request::Open(page) => self.pages.open(page),
            Request::Back => self.close_top(),
            Request::Answer(answer) => self.deliver_answer(answer),
            Request::Renamed(renames) => self.follow_renames(&renames),
            Request::CursorTo(row) => self.go_to_row(self.pages.count() - 1, &row),
            Request::OpenSet => open_set(&mut self.app),
            Request::NewSet => new_set(&mut self.app),
        }
    }

    fn go_to_row(&mut self, place: usize, row: &str) {
        if let Some(page) = self.pages.page_at_mut(place) {
            page.go_to_row(&self.app, row);
        }
    }

    fn follow_renames(&mut self, renames: &Renames) {
        for page in self.pages.pages_mut() {
            page.identity_mut().follow_renames(renames);
        }
    }

    fn step_history(&mut self, direction: HistoryDirection) {
        let said = direction.said();
        let step = match direction {
            HistoryDirection::Undo => self.app.document.undo(),
            HistoryDirection::Redo => self.app.document.redo(),
        };
        match step {
            None => self.app.say(said.nothing),
            Some(HistoryStep::Refused { what }) => {
                let refusal = named(said.refused, &[(fill::WHAT, what.as_str().into())]);
                self.app.refuse(&refusal);
            }
            Some(HistoryStep::Taken { what, renames }) => {
                let status = named(said.done, &[(fill::WHAT, what.as_str().into())]);
                self.follow_step(&status, &renames);
            }
        }
    }

    fn follow_step(&mut self, status: &str, renames: &Renames) {
        self.follow_renames(renames);
        let Some(missing) = self.pages.first_missing(&self.app) else {
            self.app.say(status);
            return;
        };
        let page = self.pages.page_at(missing);
        let crumbs = page.map(|page| page.identity().crumbs(&self.app));
        let left_page = crumbs.unwrap_or_default().join(marks::MSG_CRUMB_SEPARATOR);
        let back_from = named(
            messages::MSG_BACK_FROM,
            &[
                (fill::STATUS, status.into()),
                (fill::PAGE, left_page.as_str().into()),
            ],
        );
        self.pages.close_from(missing);
        self.app.say(&back_from);
    }

    pub fn follow(&mut self, names: &[String]) {
        let stack_names = self.pages.stack_names();
        let matching_count = stack_names
            .iter()
            .zip(names)
            .take_while(|(mine, theirs)| mine == theirs)
            .count();
        if matching_count == stack_names.len() && matching_count == names.len() {
            return;
        }
        self.pages.close_from(matching_count);
        for name in &names[self.pages.count()..] {
            let page = NotPorted { name: name.clone() };
            self.pages.open(Layer::NotPorted(page));
        }
        self.lay_out();
    }

    pub fn screen(&self) -> Vec<Text> {
        self.screen_drawn().lines
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.app.screen = Size { width, height };
        self.lay_out();
    }

    fn lay_out(&mut self) {
        self.pages.lay_out(&self.app, self.app.screen);
    }

    pub fn screen_drawn(&self) -> Drawn {
        let Size { width, height } = self.app.screen;
        let (page_place, page) = self.pages.under_dialogs();
        let Drawn { mut lines, mut map } = page_drawn(page, &self.app, width, height);
        while lines.len() < height {
            lines.push(Text::default());
        }
        lines = page.over_screen(&self.app, lines, Size { width, height });
        if page_place + 1 < self.pages.count() {
            map = map.regions_only();
            for line in lines.iter_mut() {
                let missing_width = width.saturating_sub(line.cell_len());
                let mut padded = Text::default();
                padded.append_text(line);
                padded.append(&" ".repeat(missing_width), Style::PLAIN);
                *line = padded;
            }
        }
        for dialog in self.pages.dialogs_over(page_place) {
            let boxed = fit_to_height(dialog.box_lines(&self.app, width), height);
            let screen = Size { width, height };
            map.regions.dialog = Some(box_area(screen, &boxed, dialog.shift()));
            overlay_dialog(&mut lines, &boxed, width, dialog.shift());
        }
        Drawn { lines, map }
    }

    pub fn everywhere(&self) -> Vec<KeyItem> {
        self.everywhere_keys()
    }
}

fn typed_character(key: &str) -> Option<char> {
    if key == llamatron_names::keys::SPACE {
        return Some(characters::SPACE);
    }
    let mut characters = key.chars();
    match (characters.next(), characters.next()) {
        (Some(character), None) if !character.is_control() => Some(character),
        _ => None,
    }
}
