// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord window, a window of settings, open on its chord: its picker, the keys and clicks that change its choice, and
//! the chord following each change. The arrows move along a list and between lists, Tab goes to the next list, Space
//! flips a tension and opens a Borrow scale row, ENTER opens a Borrow scale row and closes the window on any other list,
//! and in the fly-out the arrows move, Left closes it and ENTER borrows the type under its cursor. Every change until the
//! window closes is one undo step, and none is made where the chord is then the one it opened on.

use llamatron_document::Document;
use llamatron_model::pages::chord_lists::ChordList;

use crate::chord_dialog::step::ChordStep;
use crate::chord_dialog::{ChordChoice, ChordPicker};
use crate::input::key::Key;
use crate::navigation::gesture::GestureOwner;
use crate::open_dialog::WindowAfterKey;
use crate::set_session::SetSession;

/// The Chord window open on a step of a pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct ChordDialog {
    picker: ChordPicker,
    step: ChordStep,
}

impl ChordDialog {
    /// The window on a step's chord, its cursor on a list; none where the set has no such pattern.
    pub fn of(document: &Document, step: ChordStep, opens_on: ChordList) -> Option<ChordDialog> {
        let picker = step.picker(document, opens_on)?;
        Some(ChordDialog { picker, step })
    }

    /// The window read again from the set, its cursor on the list it is on; none where its pattern is no longer in the
    /// set.
    pub(crate) fn reread(&self, document: &Document) -> Option<ChordDialog> {
        ChordDialog::of(document, self.step.clone(), self.picker.list())
    }

    /// The window's lists, cursor and choice.
    pub fn picker(&self) -> &ChordPicker {
        &self.picker
    }

    /// The step whose chord the window picks.
    pub fn step(&self) -> &ChordStep {
        &self.step
    }

    /// A key: what it does to the window, which the chord follows.
    pub fn press(&mut self, session: &mut SetSession, key: Key) -> WindowAfterKey {
        let by = |key: Key| if key == Key::Up || key == Key::Left { -1 } else { 1 };
        let picker = &mut self.picker;
        match (picker.has_flyout(), picker.list(), key) {
            (true, _, Key::Left) => picker.close_flyout(),
            (true, _, Key::Up | Key::Down) => picker.move_in_flyout(by(key)),
            (true, _, Key::Enter) => picker.choose_in_flyout(),
            (true, ..) => {}
            (false, _, Key::Up | Key::Down) => picker.move_row(by(key)),
            (false, _, Key::Left | Key::Right) => picker.move_list(by(key)),
            (false, _, Key::Tab) => picker.next_list(),
            (false, ChordList::Scale, Key::Enter | Key::Space) => picker.open_scale_row(),
            (false, ChordList::Tension, Key::Space) => picker.toggle_tension(),
            (false, _, Key::Enter) => return WindowAfterKey::Closes,
            _ => {}
        }
        self.follow(session);
        WindowAfterKey::StaysOpen
    }

    /// A click on a row of a list: the cursor goes there, a tension flipping and a Borrow scale row opening; nothing
    /// while the fly-out is open.
    pub fn click_row(&mut self, session: &mut SetSession, list: ChordList, row: usize) {
        if self.picker.has_flyout() {
            return;
        }
        self.picker.choose_row(list, row);
        match list {
            ChordList::Tension => self.picker.toggle_tension(),
            ChordList::Scale => self.picker.open_scale_row(),
            _ => {}
        }
        self.follow(session);
    }

    /// A click on a row of the fly-out borrows that row's scale type, as ENTER there does (2554); nothing while the
    /// fly-out is closed.
    pub fn click_flyout_row(&mut self, session: &mut SetSession, row: usize) {
        if !self.picker.has_flyout() {
            return;
        }
        self.picker.choose_flyout_row(row);
        self.picker.choose_in_flyout();
        self.follow(session);
    }

    /// Close the fly-out alone, where it is open; whether it was open.
    pub fn close_flyout(&mut self, session: &mut SetSession) -> bool {
        let was_open = self.picker.has_flyout();
        self.picker.close_flyout();
        self.follow(session);
        was_open
    }

    /// The chord follows a change of the choice, every change joining the window's one undo step.
    fn follow(&mut self, session: &mut SetSession) {
        if let Some(now) = self.picker.shown_change() {
            self.write(session, &now);
        }
    }

    /// Write a choice to the chord, as part of the window's one undo step.
    fn write(&self, session: &mut SetSession, choice: &ChordChoice) {
        session.resume_gesture(GestureOwner::ChordDialog);
        self.step.write(session, choice);
        session.pause_gesture();
    }

    /// The window closed, which ends its undo step; a fly-out open closes, nothing borrowed from it. A choice changed back
    /// to the one the window opened on makes no undo step.
    pub fn close(mut self, session: &mut SetSession) {
        self.close_flyout(session);
        if self.picker.has_shown_change() && self.picker.is_on_first() {
            self.put_back(session);
        }
        session.end_gesture_of(&GestureOwner::ChordDialog);
    }

    /// Put the chord back as the window opened on it: written, so that it is heard as every note written is, then the
    /// window's undo step taken back, which leaves the set as it was before it. Where an edit that is not the window's,
    /// such as a plugin's load, ended a step of the window's, the chord is written back as a step after that edit.
    fn put_back(&self, session: &mut SetSession) {
        self.write(session, self.picker.first());
        session.cancel_gesture_of(&GestureOwner::ChordDialog);
        if !self.is_put_back(&session.document) {
            self.write(session, self.picker.first());
        }
    }

    /// Whether the set has the chord as the window opened on it; so too where the chord is no longer in the set.
    fn is_put_back(&self, document: &Document) -> bool {
        let now = self.step.picker(document, self.picker.list());
        now.is_none_or(|now| now.first() == self.picker.first())
    }
}
