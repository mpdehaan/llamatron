// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's side of an operation the session runs: the prompt it waits on shown by one builder, a picker for a
//! choice, a box for a text or a question answered YES, and its result applied once, the cursor where the outcome puts
//! it, a notice in a dialog, what it asks of the program carried out; a pattern page's question asked the same way, its
//! edit made once answered; and the one way every refusal is shown, in a dialog under its title where it has one, else
//! in the status.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_document::history::Renames;
use llamatron_model::commands::operation::{Operation, Request};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, ProgramRequest, Status};
use llamatron_model::commands::prompt::{Answer, Choice, Prompt, Question, TextBox};
use llamatron_model::fields::picker::FieldPicker;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::pattern_page::questions::PageQuestion;
use llamatron_session::prompts::{Answered, Reply};

use crate::description::status::UiStatus;
use crate::looks::details::shown_choices;
use crate::subwindows::confirmation::{telling, UiConfirmation};
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::field_edit::typed_prompt;
use crate::window::picker::{UiPicker, UiPickerSubject};
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

impl UiWindow {
    /// Run an operation on a request: its prompt shown, or its result applied.
    pub(crate) fn run_operation(&mut self, operation: &'static Operation, request: Request) {
        let was_live = self.live_pages();
        let result = self.session.run(operation, request);
        self.go_on(result, &was_live);
    }

    /// Ask a pattern page's question by its prompt, shown as every prompt is.
    pub(crate) fn ask_on_page(&mut self, question: PageQuestion, prompt: Prompt) {
        self.session.ask_on_page(question, prompt);
        self.show_prompt();
    }

    /// Answer the prompt shown: an operation's next prompt shown, or its result applied; a pattern page's question's
    /// edit made.
    pub(crate) fn answer_prompt(&mut self, reply: Reply<'_>) {
        let was_live = self.live_pages();
        match self.session.answer(reply) {
            Some(Answered::Operation(result)) => self.apply_result(result, &was_live),
            Some(Answered::Page(question, answer)) => self.answer_on_page(question, &answer),
            None => self.show_prompt(),
        }
    }

    /// The operation's result applied where it has one, the pages open as they were before it following its change;
    /// else the prompt it waits on shown.
    pub(crate) fn go_on(&mut self, result: Option<Result<Outcome, Refused>>, was_live: &[bool]) {
        match result {
            Some(result) => self.apply_result(result, was_live),
            None => self.show_prompt(),
        }
    }

    /// The prompt the session waits on, in place of any subwindow open, each kind drawn one way: a choice in a picker
    /// over the glass, the cursor on its current row; a text in a dialog's box; a question in a dialog answered YES or
    /// NO.
    fn show_prompt(&mut self) {
        self.go_back_from_subwindow();
        let Some(state) = self.session.prompt() else { return };
        match state.prompt().clone() {
            Prompt::Choose(Choice { title, rows, current, chosen }) => {
                let rows = rows.into_iter().map(|row| row.cells).collect();
                let subject = UiPickerSubject::Prompt;
                self.open_picker(UiPicker::asking(subject, &title, rows, current).marking(chosen));
            }
            Prompt::Type(TextBox { title, first_text, .. }) => {
                self.confirm(UiConfirmation::of_prompt(&title, Vec::new(), Some(first_text)));
            }
            Prompt::Confirm(Question { title, lines }) => {
                self.confirm(UiConfirmation::of_prompt(&title, lines, None));
            }
            Prompt::Field(setting) => self.show_field_prompt(setting),
        }
    }

    /// The row of the setting a field's prompt asks, as the operation's target holds it.
    fn prompted_row(&self, setting: SettingId) -> Option<ResolvedRow> {
        let rows = self.session.prompt()?.rows()?;
        rows.row(self.session.document.scope(), setting)
    }

    /// A setting asked as its field asks it: a field of choices by its picker's choices, in a dialog over the glass
    /// titled as its prompt, the current one marked; any other by a box holding its value.
    fn show_field_prompt(&mut self, setting: SettingId) {
        let Some(row) = self.prompted_row(setting) else { return };
        let (title, text) = typed_prompt(&row, self.session.document.setlist());
        if row.choices.is_some() {
            self.open_picker(UiPicker::asking_field(&title, &shown_choices(FieldPicker::of(&row))));
        } else {
            self.confirm(UiConfirmation::of_prompt(&title, Vec::new(), Some(text)));
        }
    }

    /// A row of the prompt's picker chosen: a field's choice by the key it stores, else the row of a choice.
    pub(crate) fn choose_in_prompt(&mut self, row: usize) {
        let asked = self.session.prompt().map(|state| state.prompt().clone());
        let Some(Prompt::Field(setting)) = asked else {
            return self.answer_prompt(Reply::Row(row));
        };
        let key = self
            .prompted_row(setting)
            .and_then(|facts| FieldPicker::of(&facts).keys.get(row).cloned());
        if let Some(key) = key {
            self.answer_prompt(Reply::Choice(key.as_deref()));
        }
    }

    /// A pattern page's question answered: the row's edit made, or refused; the number typed into the kit's lane.
    fn answer_on_page(&mut self, question: PageQuestion, answer: &Answer) {
        match (question, answer) {
            (PageQuestion::Row { at, question }, answer) => match question.answered(answer) {
                Ok(edit) => self.make_row_edit(&at, edit),
                Err(refusal) => self.show_refusal(refusal),
            },
            (PageQuestion::Lane, Answer::Text(text)) => self.type_lane_number(text),
            (PageQuestion::Lane, _) => {}
        }
    }

    /// An operation's result, the session having made its undo step: a refusal said in the status, or in a dialog under
    /// its title where it has one; else every page open following what it renamed or took away, the cursor where the
    /// outcome puts it, its line in the status and its notice in a dialog.
    fn apply_result(&mut self, result: Result<Outcome, Refused>, was_live: &[bool]) {
        let outcome = match result {
            Ok(outcome) => outcome,
            Err(refusal) => return self.show_refusal(refusal),
        };
        let renames = outcome.renamed.map_or_else(Renames::default, |renamed| {
            Renames::one(renamed.section, &renamed.old, &renamed.new)
        });
        self.follow_set_change(was_live, &renames);
        if let Some(focus_after) = outcome.focus_after {
            self.focus(focus_after);
        }
        match outcome.status {
            Some(Status::Told(text)) => self.tell(text),
            Some(Status::Refusal(refusal)) => self.show_refusal(refusal),
            None => {}
        }
        if let Some(notice) = outcome.notice {
            self.tell_in_dialog(notice.title, &notice.lines);
        }
        if let Some(request) = outcome.request {
            self.carry_out(request);
        }
    }

    /// Carry out what an operation asks of the program: the system's chooser asked where to save a copy; the set
    /// written to its file, or marked saved where its file holds it; quitting, at once or once the set is saved; a new
    /// set started; a set file opened; the system's chooser asked for the folder an export goes to.
    fn carry_out(&mut self, request: ProgramRequest) {
        match request {
            ProgramRequest::ChooseSavePath => self.ask_save_as(),
            ProgramRequest::Write => self.write_in_place(),
            ProgramRequest::MarkSaved => {
                self.session.document.mark_saved_if_file_matches();
            }
            ProgramRequest::Quit => self.asked.push(UiEngineRequest::Quit),
            ProgramRequest::SaveThenQuit => self.save_then_quit(),
            ProgramRequest::NewSet => self.start_new_set(),
            ProgramRequest::Open(path) => self.open_set_now(&path),
            ProgramRequest::Export(_) => self.choose_file(UiFileChoice::ExportFolder),
        }
    }

    /// The cursor put where an operation's outcome puts it: on a step or the rows' top of the pattern shown, a header
    /// or the song's own cell on Arrange, a row of the sidebar's list, a new item's row with its page open, the patterns
    /// of a group, Arrange of the song turned to, a new pattern's page, a row of the page's list, or the name of a kit's
    /// voice. A cursor goes to a place of the page or a row of the sidebar only where the page or the sidebar shows it,
    /// so that an item renamed on its own page leaves the cursor where it is.
    fn focus(&mut self, focus_after: FocusAfter) {
        let page_cursor = match focus_after {
            FocusAfter::Step(step) => {
                return self.session.navigation.trail_mut().top_mut().pattern.go_to_step(step)
            }
            FocusAfter::Top => {
                return self.session.navigation.trail_mut().top_mut().pattern.go_to_top()
            }
            FocusAfter::Scene(scene) => Focus::SceneHeader(scene),
            FocusAfter::Track(track) => Focus::TrackHeader(track),
            FocusAfter::Song => Focus::Corner,
            FocusAfter::SidebarRow(name) => {
                let row = Focus::Row(name);
                if UiTargetTable::of(self.sidebar().list.places()).target(&row).is_some() {
                    self.session.navigation.sidebar_mut().cursor = Some(row);
                }
                return;
            }
            FocusAfter::NewRow(name) => return self.open_new_row(&name),
            FocusAfter::PatternGroup { group, pattern } => {
                return self.show_patterns_of(group.as_deref(), pattern);
            }
            FocusAfter::Arrange => return self.show_arrange_of_song(),
            FocusAfter::Pattern(name) => {
                self.open_with_keys(PageAddress::pattern(&name));
                return;
            }
            FocusAfter::PageRow(name) => Focus::Row(name),
            FocusAfter::Voice(number) => Focus::Field(FieldId::KitVoice(number)),
        };
        if UiTargetTable::of(self.describe_page().places()).target(&page_cursor).is_some() {
            self.session.navigation.trail_mut().top_mut().cursor = Some(page_cursor);
        }
    }

    /// Show a refusal, wherever it comes from: in a dialog under its title where it has one, else lit in the status.
    pub fn show_refusal(&mut self, refusal: Refused) {
        let Refused { title, lines } = refusal;
        match title {
            Some(title) => self.tell_in_dialog(title, &lines),
            None => self.notice = UiStatus::from_refusal(lines.into_iter().collect()),
        }
    }

    /// Show what went wrong where the window failed, as a refusal said in a line is shown.
    pub fn show_failure(&mut self, text: String) {
        self.show_refusal(Refused::said(text));
    }

    /// A dialog telling something under its title, in place of any subwindow open, which ESC closes.
    pub(in crate::window) fn tell_in_dialog(&mut self, title: &str, lines: &[String]) {
        self.go_back_from_subwindow();
        self.open_subwindow(telling(title, lines));
    }
}
