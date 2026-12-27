// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one kind of case that tests a rule the session decides, a row of the rule's table: what a person does from a
//! start, and what the person then reads.

pub mod constants;
pub mod places;
pub mod reads;
pub mod starts;

use llamatron_model::commands::action::DialogAnswer;

use crate::dragging::{DragPlace, LandingKind};
use crate::history::HistoryDirection;
use crate::input::key::Key;
use crate::open_dialog::DialogSpot;
use crate::set_session::SetSession;
use crate::testing::places::Place;
use crate::testing::reads::{Found, Read};
use crate::testing::starts::{add_scene, CaseStart};

/// The key that picks up a row of a list.
const MOVE_KEY: Key = Key::Character('m');

/// How a drag lands on a place once it is let go: before it, after it or onto it; or nothing is dropped, because the
/// place refuses it, because it is over no place that could take it, or because nothing is dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropResult {
    Before,
    After,
    Onto,
    Refused,
    Nowhere,
    NotDragged,
}

impl DropResult {
    /// Whether something is dropped.
    fn is_drop(self) -> bool {
        matches!(self, DropResult::Before | DropResult::After | DropResult::Onto)
    }
}

/// One thing a person does: what the page shows listened to, a thing dragged from its place over another, let go there,
/// a key pressed, a text typed in the open box, a place of the open dialog clicked, the dialog answered, or an edit
/// undone made again; and an edit of the set that an open dialog does not make, as a plugin's load does: a scene added.
#[derive(Clone, Copy, Debug)]
pub enum Act {
    Listen,
    Drag(Place, Place),
    LetGo,
    Press(Key),
    Type(&'static str),
    Click(DialogSpot),
    Answer(DialogAnswer),
    Redo,
    AddScene,
}

/// One case of a rule: what a person does, and what the person then reads.
pub type Case = (&'static [Act], &'static [Read]);

/// A case as it runs: the session, and of a drag let go, the place it was over, how it lands, and whether something was
/// dropped.
struct CaseRun {
    session: SetSession,
    let_go: Option<(Option<DragPlace>, DropResult, bool)>,
}

impl CaseRun {
    fn act(&mut self, act: Act) {
        let session = &mut self.session;
        match act {
            Act::Listen => drop(session.listen()),
            Act::Drag(from, onto) => {
                if let Some(carried) = from.carried(session) {
                    session.start_drag(carried);
                }
                session.drag_over(onto.focus(session));
            }
            Act::LetGo => {
                let (place, result) = landing(session);
                self.let_go = Some((place, result, session.drop_dragged().is_some()));
            }
            Act::Press(key) => press(session, key),
            Act::Type(text) => session.type_in_dialog(text),
            Act::Click(spot) => drop(session.click_in_dialog(Some(spot))),
            Act::Answer(answer) => drop(session.answer_dialog(answer)),
            Act::Redo => session.step_history(HistoryDirection::Redo),
            Act::AddScene => drop(add_scene(session)),
        }
    }

    fn read(&self, reads: &[Read]) -> Vec<Found> {
        let found = |read: &Read| match read {
            Read::LandsOn(place, result) => {
                let has_place = !matches!(result, DropResult::Nowhere | DropResult::NotDragged);
                let place = place.focus(&self.session).filter(|_| has_place);
                Found::new(&self.let_go, &Some((place, *result, result.is_drop())))
            }
            _ => read.found(&self.session),
        };
        reads.iter().map(found).collect()
    }
}

/// Where the drag under way would land, and how.
fn landing(session: &SetSession) -> (Option<DragPlace>, DropResult) {
    let Some(drag) = session.drag() else { return (None, DropResult::NotDragged) };
    let Some(landing) = drag.landing() else { return (None, DropResult::Nowhere) };
    let result = match landing.kind() {
        _ if !landing.can_land() => DropResult::Refused,
        LandingKind::Before => DropResult::Before,
        LandingKind::After => DropResult::After,
        LandingKind::Onto => DropResult::Onto,
    };
    (Some(landing.place().clone()), result)
}

/// A key: ESC, one of the open dialog, or one of a row picked up on the page.
fn press(session: &mut SetSession, key: Key) {
    match key {
        Key::Escape => drop(session.go_back()),
        _ if session.dialog().is_some() => drop(session.press_in_dialog(key)),
        MOVE_KEY => session.pick_up_row(),
        Key::Up => session.carry_row(-1),
        Key::Down => session.carry_row(1),
        Key::Enter => drop(session.drop_row()),
        _ => {}
    }
}

/// What is wrong with a case; none where everything reads as its row says. A case is wrong too where everything it reads
/// was already so before its last act, since it would test nothing.
fn failure(start: CaseStart, (acts, reads): &Case) -> Option<String> {
    let mut run = CaseRun { session: start.session()?, let_go: None };
    let (last, first_acts) = acts.split_last()?;
    for act in first_acts {
        run.act(*act);
    }
    let before = run.read(reads);
    run.act(*last);
    let after = run.read(reads);
    let is_right = after.iter().all(|found| found.is_expected) && before != after;
    (!is_right).then(|| format!("{acts:?}\n  {reads:?}\n  {after:?}\n  {before:?}"))
}

/// Every case of a rule run from a start, each that fails listed with its row and what was read.
pub fn run(start: CaseStart, cases: &[Case]) {
    assert!(start.session().is_some(), "the tests' set has {start:?}");
    let failures: Vec<String> = cases.iter().filter_map(|case| failure(start, case)).collect();
    let failures = failures.join("\n");
    assert!(failures.is_empty(), "from {start:?}, found, and before the last act:\n{failures}");
}
