// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker: the set being edited, the status line every page shares, what the
//! session remembers, and the stack of pages, the top one taking the keys.

use llamatron_names::{characters, fill};
use llamatron_strings::{errors, marks, messages, named};

use crate::dialogs::about::AboutDialog;
use crate::dialogs::{Answer, ConfirmDialog, HelpDialog, OpensOn};
use crate::document::history::Renames;
use crate::document::{Document, HistoryStep};
use crate::keybindings::{Binding, Page as PageKeys};
use crate::keys::shown::KeyItem;
use crate::pages::listening::{is_previewing, stop_every_preview};
use crate::pages::main_page::MainPage;
use crate::pages::not_ported::NotPorted;
use crate::pages::pattern::rows_view::OPEN_AT_START;
use crate::pages::set::open_page::OpenPage;
use crate::playback::exporting::export;
use crate::playback::realtime::preview::PatternPreview;
use crate::playback::realtime::transport::Transport;
use crate::preferences::track_instrument::for_new_track;
use crate::preferences::Preferences;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::ui::page::{page_drawn, Dialog, Drawn, Keyed, Layer, Page};
use crate::ui::page_stack::PageStack;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::dialog::{fitted_to_height, laid_over, Asks};
use crate::widgets::panels::tree_view::OpenHeadings;

/// The smallest screen every page fits, and the large one every page is checked at too.
pub const SMALL_WIDTH: usize = 80;
pub const SMALL_HEIGHT: usize = 24;
pub const LARGE_WIDTH: usize = 160;
pub const LARGE_HEIGHT: usize = 50;

/// Which way a step of the history goes.
#[derive(Clone, Copy)]
enum HistoryDirection {
    Undo,
    Redo,
}

/// What the status line says of a step of the history: taken, with what it changed; none to take; and refused.
struct HistorySaid {
    done: &'static str,
    nothing: &'static str,
    refused: &'static str,
}

impl HistoryDirection {
    /// What the status line says of a step this way.
    fn said(self) -> HistorySaid {
        match self {
            HistoryDirection::Undo => HistorySaid {
                done: messages::MSG_UNDONE,
                nothing: messages::MSG_NOTHING_TO_UNDO,
                refused: errors::ERR_CANNOT_UNDO,
            },
            HistoryDirection::Redo => HistorySaid {
                done: messages::MSG_RESTORED,
                nothing: messages::MSG_NOTHING_TO_REDO,
                refused: errors::ERR_CANNOT_REDO,
            },
        }
    }
}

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
}

/// What an everywhere key did: answered, bound everywhere with no answer, or no everywhere key at all.
enum Everywhere {
    Answered,
    Unanswered,
    NotOne,
}

/// What an everywhere key does, by its binding. Undo and redo are answered apart, since they record no edit of their own.
struct EverywhereAnswer {
    binding: &'static Binding,
    act: fn(&mut Tracker),
}

/// The everywhere keys' answers.
static EVERYWHERE_ANSWERS: &[EverywhereAnswer] = &[
    EverywhereAnswer {
        binding: &PageKeys::SAVE,
        act: |tracker| crate::ui::everywhere::save(&mut tracker.app, None),
    },
    EverywhereAnswer {
        binding: &PageKeys::OPEN_SET,
        act: |tracker| tracker.app.open_set(),
    },
    EverywhereAnswer {
        binding: &PageKeys::EXPORT,
        act: |tracker| export(&mut tracker.app),
    },
    EverywhereAnswer {
        binding: &PageKeys::SILENCE,
        act: Tracker::silence,
    },
    EverywhereAnswer {
        binding: &PageKeys::HELP,
        act: Tracker::show_help,
    },
    EverywhereAnswer {
        binding: &PageKeys::ABOUT,
        act: |tracker| tracker.app.show_dialog(Box::new(AboutDialog::new())),
    },
    EverywhereAnswer {
        binding: &PageKeys::QUIT_NOW,
        act: |tracker| tracker.app.quitting = true,
    },
];

/// The tracker: the app and its stack of pages.
pub struct Tracker {
    pub app: App,
    pages: PageStack,
    /// How many pages were open when a listening page's preview started, the page that started it the last of them, so
    /// that leaving that page stops the preview.
    listening_from: Option<usize>,
}

impl Tracker {
    /// The tracker on a set, on the main screen.
    pub fn new(document: Document) -> Tracker {
        Tracker {
            app: App::new(document),
            pages: PageStack::new(Box::new(MainPage::new())),
            listening_from: None,
        }
    }

    /// The names of the pages and dialogs open, the main screen first, as a walk of the program tells one place from another.
    pub fn stack_names(&self) -> Vec<String> {
        self.pages.stack_names()
    }

    /// The keys the top page offers where its cursor is, each binding with the keys that press it.
    pub fn offered_keys(&self) -> Vec<KeyItem> {
        self.top().page_key_table(&self.app)
    }

    /// How many layers are open, the main screen among them.
    pub fn depth(&self) -> usize {
        self.pages.count()
    }

    /// The page or dialog on top, which takes the keys.
    pub fn top(&self) -> &dyn Keyed {
        self.pages.top()
    }

    /// The page on top, where no dialog is over it.
    pub fn top_page(&self) -> Option<&dyn Page> {
        self.pages.page_at(self.pages.count() - 1)
    }

    /// Whether the layer on top is ported: every layer is but one standing for a page not ported yet.
    pub fn top_is_ported(&self) -> bool {
        !self.pages.top_is_not_ported()
    }

    /// The dialog on top, where one is open.
    pub fn top_dialog(&self) -> Option<&dyn Dialog> {
        self.pages.top_dialog()
    }

    /// The F1 dialog of the page on top: where it is, the everywhere keys but F1 itself, and the page's own keys. F1 does
    /// nothing inside a dialog, so the page under any dialog is the one on top whenever F1 is pressed.
    fn help_of_top(&self) -> HelpDialog {
        let (_, page) = self.pages.under_dialogs();
        let place = page
            .identity()
            .crumbs(&self.app)
            .join(marks::MSG_CRUMB_SEPARATOR);
        // F1 isn't listed in its own dialog: it closes the dialog, and leaving it out puts Undo and Redo in one column.
        let everywhere: Vec<KeyItem> = self
            .everywhere_keys()
            .into_iter()
            .filter(|item| !item.is(&PageKeys::HELP))
            .collect();
        HelpDialog::new(&place, everywhere, page.page_key_table(&self.app))
    }

    fn everywhere_keys(&self) -> Vec<KeyItem> {
        PageKeys::EVERYWHERE
            .iter()
            .map(|binding| KeyItem::of(&PageKeys::CLASS, binding))
            .collect()
    }

    /// Press a key, as a person does: into the page on top, then stopping a listening page's preview once its page is left.
    pub fn press(&mut self, key: &str) {
        let depth = self.pages.count();
        let was_listening = is_previewing(&self.app);
        // Laid out before the key, so that it acts where the cursor is shown, and after, so that the next drawing
        // shows where the key left it.
        self.lay_out();
        self.press_into_top(key);
        self.follow_listening(depth, was_listening);
        self.lay_out();
    }

    /// Note the page a preview started on, and stop the preview once that page is left; a song played from Arrange plays
    /// on through every page.
    fn follow_listening(&mut self, depth: usize, was_listening: bool) {
        let listening = is_previewing(&self.app);
        if !listening {
            self.listening_from = None;
        } else if !was_listening {
            self.listening_from = Some(depth);
        } else if self
            .listening_from
            .is_some_and(|from| self.pages.count() < from)
        {
            stop_every_preview(&mut self.app);
            self.listening_from = None;
        }
    }

    /// Press a key into the page on top: an everywhere key first, then the page's own.
    fn press_into_top(&mut self, key: &str) {
        if self.type_into_top(key) {
            return;
        }
        let Some(item) = self.key_of_top(key) else {
            return;
        };
        if !self.pages.top_is_dialog() {
            self.app.status.clear();
        }
        if item.is(&PageKeys::UNDO) || item.is(&PageKeys::REDO) {
            let direction = if item.is(&PageKeys::UNDO) {
                HistoryDirection::Undo
            } else {
                HistoryDirection::Redo
            };
            self.step_history(direction);
            return;
        }
        match self.press_everywhere(&item) {
            Everywhere::Answered => {}
            // Every everywhere key is answered; one added to the table without an answer does nothing.
            Everywhere::Unanswered => return,
            Everywhere::NotOne => self.pages.top_mut().press(&mut self.app, &item, key),
        }
        self.app.document.record_edit();
        self.settle();
    }

    /// Type a character into the page on top where it takes text, and say whether the key was typed.
    fn type_into_top(&mut self, key: &str) -> bool {
        let Some(character) = typed_character(key).filter(|_| self.pages.top().takes_text()) else {
            return false;
        };
        // A key a page takes clears the status line; a dialog's keys leave it.
        if !self.pages.top_is_dialog() {
            self.app.status.clear();
        }
        self.pages.top_mut().type_text(&mut self.app, character);
        true
    }

    /// The binding of the page on top that a key presses: an everywhere key first, then the page's own. A dialog keeps
    /// to its own keys, so that F1 closes the help rather than opening it.
    fn key_of_top(&self, key: &str) -> Option<KeyItem> {
        let page = self.pages.top();
        let mut table: Vec<KeyItem> = Vec::new();
        if !self.pages.top_is_dialog() {
            let everywhere = PageKeys::EVERYWHERE.iter();
            table.extend(everywhere.map(|binding| KeyItem::of(&PageKeys::CLASS, binding)));
        }
        table.extend(page.page_key_table(&self.app));
        table.into_iter().find(|item| item.keys.contains(&key))
    }

    /// Do what an everywhere key does but undo and redo, and say whether the key was one.
    fn press_everywhere(&mut self, item: &KeyItem) -> Everywhere {
        let answer = EVERYWHERE_ANSWERS
            .iter()
            .find(|answer| item.is(answer.binding));
        if let Some(answer) = answer {
            (answer.act)(self);
            return Everywhere::Answered;
        }
        if PageKeys::EVERYWHERE.iter().any(|binding| item.is(binding)) {
            return Everywhere::Unanswered;
        }
        Everywhere::NotOne
    }

    /// F1: the keys of the page on top, in a dialog.
    fn show_help(&mut self) {
        let help = self.help_of_top();
        self.app.show_dialog(Box::new(help));
    }

    /// Every sound silenced, the status line saying so.
    fn silence(&mut self) {
        let said = self.app.transport.silence_everything(&self.app.document);
        self.app.say(&said);
    }

    /// Give a dialog's answer to the page under it, then follow what the answer asks: a page opened, names followed,
    /// or the answered page's cursor moved.
    fn settle_answer(&mut self, answer: Answer) {
        let answered = self.pages.count() - 1;
        self.pages.top_mut().answered(&mut self.app, answer);
        let more = std::mem::take(&mut self.app.requests);
        for request in more {
            match request {
                Request::Open(page) => self.pages.open(page),
                Request::Renamed(renames) => self.follow_renames(&renames),
                Request::CursorTo(row) => self.go_to_row(answered, &row),
                _ => {}
            }
        }
    }

    /// Carry out what pages and dialogs asked for since: pages opened, closed and answered, renames followed and rows
    /// gone to.
    pub fn settle(&mut self) {
        let requests = std::mem::take(&mut self.app.requests);
        for request in requests {
            match request {
                Request::Open(page) => self.pages.open(page),
                Request::Back => self.pages.close_top(),
                Request::Answer(answer) => self.settle_answer(answer),
                Request::Renamed(renames) => self.follow_renames(&renames),
                Request::CursorTo(row) => self.go_to_row(self.pages.count() - 1, &row),
            }
        }
        self.lay_out();
    }

    /// Put the cursor of the page at a place of the stack on a row, where a page stands there.
    fn go_to_row(&mut self, place: usize, row: &str) {
        if let Some(page) = self.pages.page_at_mut(place) {
            page.go_to_row(&self.app, row);
        }
    }

    /// Tell every open page what a step renamed, so that each goes on showing its thing.
    fn follow_renames(&mut self, renames: &Renames) {
        for page in self.pages.pages_mut() {
            page.identity_mut().follow_renames(renames);
        }
    }

    /// Undo or redo a step, saying on the status line what it changed, that there is none, or, in amber, that it
    /// could not be taken.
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

    /// Follow a step of the history taken, and say it. A page whose thing the step renamed goes on showing it under
    /// its other name; a page whose thing the step took away cannot be shown, so the tracker goes back to the page it
    /// was opened from, and says so.
    fn follow_step(&mut self, status: &str, renames: &Renames) {
        self.follow_renames(renames);
        let Some(gone) = self.pages.first_gone(&self.app) else {
            self.app.say(status);
            return;
        };
        let page = self.pages.page_at(gone);
        let crumbs = page.map(|page| page.identity().crumbs(&self.app));
        let left = crumbs.unwrap_or_default().join(marks::MSG_CRUMB_SEPARATOR);
        let back_from = named(
            messages::MSG_BACK_FROM,
            &[
                (fill::STATUS, status.into()),
                (fill::PAGE, left.as_str().into()),
            ],
        );
        self.pages.close_from(gone);
        self.app.say(&back_from);
    }

    /// Bring the stack of pages in line with another program's, by their names from the main screen up, where pages not
    /// ported yet made the two part: the pages both hold are kept, and each the other has past them stands as not ported.
    pub fn follow(&mut self, names: &[String]) {
        let held = self.pages.stack_names();
        let kept = held
            .iter()
            .zip(names)
            .take_while(|(mine, theirs)| mine == theirs)
            .count();
        if kept == held.len() && kept == names.len() {
            return;
        }
        self.pages.close_from(kept);
        for name in &names[self.pages.count()..] {
            let page = NotPorted { name: name.clone() };
            self.pages.open(Layer::NotPorted(page));
        }
        self.lay_out();
    }

    /// The screen as shown at its size.
    pub fn screen(&self) -> Vec<Text> {
        self.screen_drawn().lines
    }

    /// Give the screen a size, as the terminal does when it opens and whenever it is resized, and lay out what it shows
    /// at that size.
    pub fn resize(&mut self, width: usize, height: usize) {
        self.app.screen = Size { width, height };
        self.lay_out();
    }

    /// Lay out the layers the screen shows at its size, which drawing them then only reads.
    fn lay_out(&mut self) {
        self.pages.lay_out(&self.app, self.app.screen);
    }

    /// The screen as shown at its size, as last laid out, with the map of what the page's widgets drew where; under a
    /// dialog the map is empty, since the dialog holds the cursor the keys move.
    pub fn screen_drawn(&self) -> Drawn {
        let Size { width, height } = self.app.screen;
        let (under, page) = self.pages.under_dialogs();
        let Drawn { mut lines, mut map } = page_drawn(page, &self.app, width, height);
        while lines.len() < height {
            lines.push(Text::default());
        }
        lines = page.over_screen(&self.app, lines, Size { width, height });
        if under + 1 < self.pages.count() {
            map = Map::default();
            // Under a dialog the page's lines reach across the screen in the plain style, as a modal screen lays them.
            for line in lines.iter_mut() {
                let short = width.saturating_sub(line.cell_len());
                let mut padded = Text::default();
                padded.append_text(line);
                padded.append(&" ".repeat(short), Style::PLAIN);
                *line = padded;
            }
        }
        for dialog in self.pages.dialogs_over(under) {
            let boxed = fitted_to_height(dialog.box_lines(&self.app, width), height);
            laid_over(&mut lines, &boxed, width, dialog.shift());
        }
        Drawn { lines, map }
    }

    pub fn everywhere(&self) -> Vec<KeyItem> {
        self.everywhere_keys()
    }
}

/// The character a key types, where it types one: a printable letter, mark or space.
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
