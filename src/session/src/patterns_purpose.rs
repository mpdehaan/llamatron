// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window of the set's patterns is open for, to see them all or to choose one, and what taking one of its tiles
//! then does.

use llamatron_document::history::Renames;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::pattern_choice::{pattern_to_compare, PatternChoice};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::pattern_groups::ADD_PATTERN;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::pattern_lists::PatternFilter;

use crate::navigation::page_address::PageAddress;
use crate::open_dialog::OpenDialog;
use crate::page_opening::{PageOpener, PageOpening};
use crate::pattern_page::roll_behind::{RollSource, RollSourceChoice};
use crate::patterns_window::PatternsPlace;
use crate::prompts::Reply;
use crate::set_session::SetSession;

/// To see every pattern; to choose the one that an operation asks for; or to choose the one that a pattern is compared
/// with on its piano roll.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PatternsPurpose {
    Browse,
    Operation { operation: &'static Operation, request: Request },
    Compare { pattern: String, compared: Option<String> },
}

impl PatternsPurpose {
    /// The choice as the set is now; none to see every pattern, and where the set no longer has what it was for.
    pub(crate) fn choice(&self, scope: ReadScope<'_>) -> Option<PatternChoice> {
        match self {
            PatternsPurpose::Browse => None,
            PatternsPurpose::Operation { operation, request } => {
                operation.pattern_choice(scope, request).ok().flatten()
            }
            PatternsPurpose::Compare { pattern, compared } => {
                scope.setlist().pattern(pattern)?;
                Some(pattern_to_compare(scope, pattern, compared.clone()))
            }
        }
    }

    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        if let PatternsPurpose::Compare { pattern, compared } = self {
            let names = [pattern].into_iter().chain(compared);
            names.for_each(|name| renames.follow(name, SetSectionWords::PATTERNS));
        }
    }
}

impl SetSession {
    /// Open the window to choose the pattern that the one whose page is shown is compared with.
    pub fn choose_pattern_to_compare(&mut self) {
        let visit = self.navigation.trail().top();
        let Some(pattern) = visit.shown_pattern(self.document.scope()) else { return };
        let compared = match visit.pattern.behind().chosen(RollSource::CompareWith) {
            RollSourceChoice::Pattern(name) => Some(name),
            RollSourceChoice::Nothing | RollSourceChoice::Track(_) => None,
        };
        self.open_patterns_for(PatternsPurpose::Compare { pattern, compared });
    }

    /// Take the tile under the window's cursor: its pattern's page opened, or the pattern chosen; nothing on any other
    /// place.
    pub(crate) fn take_pattern_in_window(&mut self) -> Option<Reply> {
        let window = self.patterns_window()?;
        let place = window.shown(&self.document).place;
        match (window.purpose().clone(), place) {
            (PatternsPurpose::Browse, PatternsPlace::Pattern(name)) => {
                let page = PageAddress::pattern(&name);
                Some(Reply::Open(PageOpening::new(page, PageOpener::SidebarRow)))
            }
            (PatternsPurpose::Operation { operation, request }, PatternsPlace::Pattern(name)) => {
                self.answer_operation(operation, request, Answer::Name(name))
            }
            (PatternsPurpose::Compare { .. }, PatternsPlace::Pattern(name)) => {
                self.choose_compared(RollSourceChoice::Pattern(name));
                None
            }
            (PatternsPurpose::Compare { .. }, PatternsPlace::NoPattern) => {
                self.choose_compared(RollSourceChoice::Nothing);
                None
            }
            _ => None,
        }
    }

    /// Add a pattern, in the group whose row the window's list has chosen, else in none; a new one chosen where the
    /// window is open to choose one.
    pub fn add_pattern_from_window(&mut self) -> Option<Reply> {
        let window = self.patterns_window()?;
        let shown = window.shown(&self.document);
        let group = match &shown.rows[shown.chosen].filter {
            PatternFilter::Group(ListGroupKind::Named(group)) => Some(group.clone()),
            _ => None,
        };
        match window.purpose().clone() {
            PatternsPurpose::Browse => {
                let target = group.map_or(Target::Song, Target::Group);
                let outcome = self.run(&ADD_PATTERN, Request::new(target))?;
                Some(Reply::Applied(Box::new(outcome)))
            }
            PatternsPurpose::Operation { operation, request } => {
                self.answer_operation(operation, request, Answer::NewPattern(group))
            }
            PatternsPurpose::Compare { .. } => None,
        }
    }

    fn answer_operation(
        &mut self,
        operation: &'static Operation,
        mut request: Request,
        answer: Answer,
    ) -> Option<Reply> {
        request.answers.push(answer);
        let outcome = self.run(operation, request)?;
        Some(Reply::Applied(Box::new(outcome)))
    }

    fn choose_compared(&mut self, choice: RollSourceChoice) {
        self.choose_roll_source(RollSource::CompareWith, choice);
        self.close_dialog();
    }

    /// Close the window where it was open to choose the pattern of an operation, which is then done.
    pub(crate) fn close_patterns_of(&mut self, done: &'static Operation) {
        let is_of_it = self.patterns_window().is_some_and(|window| match window.purpose() {
            PatternsPurpose::Operation { operation, .. } => *operation == done,
            PatternsPurpose::Browse | PatternsPurpose::Compare { .. } => false,
        });
        if is_of_it {
            self.close_dialog();
        }
    }

    /// The window following a change of the set: what was renamed under its new name; closed where the set no longer has
    /// what a pattern was to be chosen for.
    pub(crate) fn follow_change_in_patterns_window(&mut self, renames: &Renames) {
        let Some(OpenDialog::Patterns(window)) = self.dialog.as_mut() else { return };
        window.follow_renames(renames);
        if window.is_to_choose() && window.purpose().choice(self.document.scope()).is_none() {
            self.close_dialog();
        }
    }
}
