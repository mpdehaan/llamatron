// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Everything a person asks for that closes pages, done through one gate: where a page it closes is of an object they
//! filled in, that object's question is asked first, nothing changed until it is answered YES, and then all that was
//! asked for is done.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::dialog::Dialog;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::Outcome;

use crate::navigation::open_pages::{PageVisit, ARRANGE_PLACE};
use crate::navigation::page_address::PageAddress;
use crate::navigation::KeyRegion;
use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;

/// What opens a page, which decides what goes with it: a link of the page shown; a key or a button, the keys going to
/// the page; a cell of the line over the page, which shows the page as a person left it, the keys going to it; a row of
/// the sidebar's list opened, the keys going to the page and a pattern's Listen going on with the pattern shown (3550 A);
/// or the sidebar's list browsed, Listen going on too, the keys staying on the list and the page replacing a row's page
/// shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageOpener {
    Link,
    Command,
    ContextCell,
    SidebarRow,
    Browsing,
}

impl PageOpener {
    /// Whether the keys go to the page opened.
    fn is_giving_keys(self) -> bool {
        matches!(self, PageOpener::Command | PageOpener::ContextCell | PageOpener::SidebarRow)
    }

    /// Whether a pattern's Listen playing goes on with the pattern shown.
    pub fn is_going_on_listening(self) -> bool {
        matches!(self, PageOpener::SidebarRow | PageOpener::Browsing)
    }
}

/// A page to open over the others: the tab it shows, none for its first, and what opens it.
#[derive(Clone)]
pub struct PageOpening {
    pub address: PageAddress,
    pub tab: Option<TabName>,
    pub by: PageOpener,
}

impl PageOpening {
    /// A page opened on its first tab.
    pub fn new(address: PageAddress, by: PageOpener) -> PageOpening {
        PageOpening { address, tab: None, by }
    }
}

/// What a person asked for that may close pages: the page at a place among those open shown, every page over it closed;
/// or an operation, with the dialog it answers, where it answers one.
#[derive(Clone)]
pub(crate) enum PageClosing {
    Return(usize),
    Operation { operation: &'static Operation, request: Box<Request>, answered: Option<OpenDialog> },
}

impl PageClosing {
    /// The dialog shown again where the closing is refused: the one the operation answers.
    pub(crate) fn into_dialog(self) -> Option<OpenDialog> {
        match self {
            PageClosing::Operation { answered, .. } => answered,
            PageClosing::Return(_) => None,
        }
    }
}

impl SetSession {
    /// Show the page at a place among those open, Arrange at the first, every page over it closed, asked first where that
    /// loses what a person filled in.
    pub fn return_to_page(&mut self, page: usize) {
        self.close_pages(PageClosing::Return(page));
    }

    /// Open a page, where the set has what it shows, or it is the stress table, the pages open staying open; whether it
    /// opened.
    pub fn open_page(&mut self, opening: PageOpening) -> bool {
        let is_shown = opening.address == PageAddress::StressTable
            || opening.address.is_live(self.document.scope());
        if is_shown {
            self.show_opened(opening);
        }
        is_shown
    }

    /// Run an operation on a request, answered so far as it is: what a page it closes asks, then its next prompt, shown
    /// and waiting, or, where nothing is asked, its change made and its result applied (`apply_result`). The outcome
    /// where it was applied, for what the front end still does of it; none while a prompt waits or where it was refused.
    pub fn run(&mut self, operation: &'static Operation, request: Request) -> Option<Outcome> {
        self.run_answering(operation, request, None)
    }

    /// The same for an operation that answers a dialog, which is shown again where closing a page is refused.
    pub(crate) fn run_answering(
        &mut self,
        operation: &'static Operation,
        request: Request,
        answered: Option<OpenDialog>,
    ) -> Option<Outcome> {
        let request = Box::new(request);
        self.close_pages(PageClosing::Operation { operation, request, answered })
    }

    /// Do what may close pages, asking first where a page it closes has a question; the outcome of an operation applied
    /// where nothing was asked.
    fn close_pages(&mut self, closing: PageClosing) -> Option<Outcome> {
        let Some(question) = self.closing_question(&closing) else {
            return self.close_now(closing);
        };
        self.ask_closing(closing, Dialog::yes_no(question.to_string(), Vec::new()));
        None
    }

    /// The question of the first page something would close; none where it closes none that has one. The page of an
    /// object the operation answers asks nothing, since it is not left unanswered.
    fn closing_question(&self, closing: &PageClosing) -> Option<&'static str> {
        let open_pages = self.navigation.trail();
        let (shown, answered) = match closing {
            PageClosing::Return(page) => (Some(*page), None),
            PageClosing::Operation { operation, request, .. } => {
                let answered = match &request.target {
                    Target::Pending(object) => Some(object),
                    _ => None,
                };
                (operation.is_closing_pages().then_some(ARRANGE_PLACE), answered)
            }
        };
        let closed = open_pages.visits().skip(shown? + 1);
        let mut unanswered =
            closed.filter(|visit| answered.is_none() || visit.address.pending() != answered);
        unanswered.find_map(PageVisit::closing_question)
    }

    /// Do what a person asked for now, whatever it closes; the outcome of an operation applied.
    pub(crate) fn close_now(&mut self, closing: PageClosing) -> Option<Outcome> {
        match closing {
            PageClosing::Return(page) => {
                self.navigation.show_page(page);
                None
            }
            PageClosing::Operation { operation, request, .. } => {
                self.go_on_with(operation, *request)
            }
        }
    }

    /// Show a page opened, on its tab, or as a person left it from a cell of the line over the page, the keys going to it
    /// where what opens it gives them.
    fn show_opened(&mut self, opening: PageOpening) {
        let PageOpening { address, tab, by } = opening;
        if by == PageOpener::Browsing && self.navigation.trail().top().is_row_opened() {
            self.navigation.close_page();
        }
        if by == PageOpener::ContextCell {
            self.navigation.show_named_page(address);
        } else {
            self.navigation.open(address);
            self.navigation.trail_mut().top_mut().show_tab(tab);
        }
        if by.is_giving_keys() {
            self.navigation.give_keys(KeyRegion::Page);
        }
    }
}
