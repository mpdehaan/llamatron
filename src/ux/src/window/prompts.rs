// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's side of an operation the session runs and applies: once its result is applied, the cursor where the
//! outcome puts it and what it asks of the program carried out; a pattern page's question asked as every prompt is, its
//! edit made once answered; and a failure of the window shown as a refusal.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request};
use llamatron_model::commands::outcome::{FocusAfter, Outcome};
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_session::commands::host::CommandHost as _;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::pattern_page::questions::PageQuestion;
use llamatron_session::prompts::{Answered, CursorAfter, Reply};

use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

impl UiWindow {
    /// Run an operation on a request: its prompt shown, or its result applied, the window then doing its part of it and
    /// keeping the sidebar's cursor in its list.
    pub(crate) fn run_operation(&mut self, operation: &'static Operation, request: Request) {
        let neighbours = self.sidebar_neighbours();
        if let Some(outcome) = self.session.run(operation, request) {
            self.follow_outcome(outcome);
            self.keep_sidebar_cursor(&neighbours);
        }
    }

    /// Answer the prompt shown: an operation's result applied once it asks nothing more, the sidebar's cursor kept in
    /// its list; a page opened once a page it closes was asked about; a pattern page's question's edit made; a field's edit made, the cursor moving on past the field where
    /// the reply asks it to.
    pub(crate) fn answer_prompt(&mut self, reply: Reply) {
        let neighbours = self.sidebar_neighbours();
        match self.session.answer(reply) {
            Some(Answered::Operation(outcome)) => {
                self.follow_outcome(outcome);
                self.keep_sidebar_cursor(&neighbours);
            }
            Some(Answered::Opened(by)) => self.follow_opening(by),
            Some(Answered::Page(question, answer)) => self.answer_on_page(question, &answer),
            Some(Answered::Field(field, answer, after)) => {
                self.answer_field(&field, answer);
                if after == CursorAfter::NextField {
                    self.move_past_field(&field);
                }
            }
            None => {}
        }
    }

    /// A page's question of a step answered: the row's edit made, or refused; the number typed into the kit's lane; the
    /// chord's part set to the choice made.
    fn answer_on_page(&mut self, question: PageQuestion, answer: &Answer) {
        match (question, answer) {
            (PageQuestion::Row { at, question }, answer) => match question.answered(answer) {
                Ok(edit) => self.make_row_edit(&at, edit),
                Err(refusal) => self.session.show_refusal(refusal),
            },
            (PageQuestion::Lane, Answer::Text(text)) => self.type_lane_number(text),
            (PageQuestion::Part(place), &Answer::Number(choice)) => {
                if let Ok(choice) = usize::try_from(choice) {
                    self.choose_own_part(place, choice);
                }
            }
            (PageQuestion::Lane | PageQuestion::Part(_), _) => {}
        }
    }

    /// The window's part of an operation's outcome, the session having applied its result: the cursor where the
    /// outcome puts it, and what it asks of the program carried out.
    pub(in crate::window) fn follow_outcome(&mut self, outcome: Outcome) {
        if let Some(focus_after) = outcome.focus_after {
            self.focus(focus_after);
        }
        if let Some(request) = outcome.request {
            self.carry_out(request);
        }
    }

    /// The cursor put where an operation's outcome puts it: on a step or the rows' top of the pattern shown, a header,
    /// a cell or the song's own cell on Arrange, a row of the sidebar's list, a new item's row with its page open, a
    /// group's heading in the sidebar's list, Arrange of the song turned to, a new pattern's page, a row of the
    /// page's list, or the name of an item of the tab, which is chosen. A cursor goes to a place of the page or a row of the sidebar only where the page or the sidebar shows it,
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
            FocusAfter::Track(track) => Focus::TrackHeader { track, half: self.cursor_half() },
            FocusAfter::Clip { scene, track } => Focus::Clip { track, scene },
            FocusAfter::Song => Focus::Corner,
            FocusAfter::SidebarRow(name) => {
                return self.put_sidebar_cursor(Focus::Row(ListRowId::new(&name)))
            }
            FocusAfter::NewRow(name) => return self.open_new_row(&name),
            FocusAfter::GroupHeading(group) => {
                let heading = Focus::Group(ListGroupKind::Named(group));
                return self.put_sidebar_cursor(heading);
            }
            FocusAfter::Arrange => return self.show_arrange_of_song(),
            FocusAfter::Pattern(name) => {
                self.open_with_keys(PageAddress::pattern(&name));
                return;
            }
            FocusAfter::PageRow(row) => Focus::Row(row),
            FocusAfter::TabItem(item) => {
                self.session.navigation.trail_mut().top_mut().choose_item(item.clone());
                Focus::Field(FieldId::Item(item))
            }
        };
        if self.page_targets().target(&page_cursor).is_some() {
            self.session.navigation.trail_mut().top_mut().cursor = Some(page_cursor);
        }
    }

    /// The sidebar's list's cursor put on a place, a row or a group's heading, where the list shows it.
    fn put_sidebar_cursor(&mut self, place: Focus) {
        if UiTargetTable::of(self.sidebar().list.places()).target(&place).is_some() {
            self.session.navigation.sidebar_mut().cursor = Some(place);
        }
    }

    /// Show what went wrong where the window failed, as a refusal said in a line is shown.
    pub fn show_failure(&mut self, text: String) {
        self.forget_context();
        self.session.show_refusal(Refused::said(text));
    }
}
