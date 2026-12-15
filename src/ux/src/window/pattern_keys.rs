// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing by keys, on its Roll, Grid and Kit tabs, as the tracker's pattern editor takes them. Down from
//! the tab shown puts the cursor in the drawing; there the arrows move it (Up from its top going back to the tab, Left
//! from its first step on to the sidebar), Home and End go to the first and last step, and on the steps PgUp and PgDn
//! go to the section before and after. On a row of the steps each key does what the row's kind does with it: `[` and
//! `]` step its value, `Bksp` clears it, digits type a number (all of a number's digits one undo step), Space and ENTER
//! flip a switch, step a choice or put a note, ENTER asks a number or a length in a box or a statement's part in a
//! picker, and a drum's letters put its note. Each change is one step of the set's history; a refusal is lit in the
//! status.

use llamatron_session::music::patterns::note_steps;
use llamatron_session::pattern_page::moves::PatternMove;
use llamatron_session::pattern_page::rows::edits::{
    RowAct, RowCell, RowEdit, RowInput, RowKeys, RowKind, RowQuestion,
};
use llamatron_session::pattern_page::rows::sections::RowSection;
use llamatron_session::pattern_page::rows::RowName;
use llamatron_session::pattern_page::{PatternPage, PatternShown, StepsLine};
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{taking_keys, UiActionOwner};
use crate::description::details::UiLegendKey;
use crate::description::page::UiPageDescription;
use crate::keys::constants::{
    BACKSPACE, DOWN, END, ENTER, HOME, LEFT, LEFT_BRACKET, PAGEDOWN, PAGEUP, RIGHT, RIGHT_BRACKET,
    SPACE, UP,
};
use crate::looks::bespoke::pattern::{drawing_room, shown_pattern, UiPatternTab, UiShownPattern};
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::constants::NOTE_LETTERS;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::field_edit::UiTypedDigits;
use crate::window::input::UiPointerPress;
use crate::window::picker::{UiPicker, UiPickerSubject};
use crate::window::questions::{UiQuestion, UiReply, UiStepRow};
use crate::window::roll_keys::roll_act_of;
use crate::window::UiWindow;

/// The move a key makes of a pattern's cursor.
fn move_of(key: &str) -> Option<PatternMove> {
    Some(match key {
        UP => PatternMove::Up,
        DOWN => PatternMove::Down,
        LEFT => PatternMove::Left,
        RIGHT => PatternMove::Right,
        HOME => PatternMove::FirstStep,
        END => PatternMove::LastStep,
        PAGEUP => PatternMove::SectionBefore,
        PAGEDOWN => PatternMove::SectionAfter,
        _ => return None,
    })
}

/// The act a key makes on a row of a kind, as the tracker's keys of that kind make it.
fn act_of(kind: RowKind, is_drum: bool, key: &str) -> Option<RowAct> {
    let is_one = key.chars().count() == 1;
    let is_digit = is_one && key.chars().all(|character| character.is_ascii_digit());
    let is_letter = is_one && NOTE_LETTERS.contains(key);
    Some(match (kind, key) {
        (_, LEFT_BRACKET) => RowAct::Less,
        (_, RIGHT_BRACKET) => RowAct::More,
        (_, BACKSPACE) => RowAct::Clear,
        (RowKind::Degree | RowKind::Octave | RowKind::Number, _) if is_digit => RowAct::Digit,
        (RowKind::Degree, _) if is_letter => RowAct::Note,
        (RowKind::Degree, SPACE | ENTER) if is_drum => RowAct::PlaceNote,
        (RowKind::Degree, SPACE) => RowAct::ToggleNote,
        (RowKind::Toggle | RowKind::KeyswitchSlot, SPACE | ENTER) => RowAct::Toggle,
        (RowKind::Cycle, SPACE | ENTER) | (RowKind::Chord | RowKind::Statement, SPACE) => {
            RowAct::More
        }
        (RowKind::Chord | RowKind::Statement, ENTER) => RowAct::Choose,
        (RowKind::Gate | RowKind::Number, ENTER) => RowAct::Ask,
        _ => return None,
    })
}

/// Where the window's cursor stands for a pattern's drawing: on the steps' section heading its own cursor is on, else
/// in the drawing.
fn drawing_place(page: &PatternPage<'_>) -> UiCursorPlace {
    match page.view.row_cursor(&page.rows()) {
        (_, RowName::Section(word)) if page.shown() == PatternShown::Steps => {
            let title = RowSection::named(word).map_or(word, RowSection::shown_name);
            UiCursorPlace::Section(title.to_string())
        }
        _ => UiCursorPlace::Drawing,
    }
}

impl UiWindow {
    /// The cursor put into a pattern's drawing as the page opens on its Roll, Grid or Kit tab or the tab is clicked, so
    /// that the keys go on from there, never from the tab's word: on the Roll onto the pattern's first note, else onto
    /// its scale's root in the default octave on the first step; on the Grid and the Kit onto the first step. Nothing on
    /// Details or another page.
    pub(crate) fn land_in_drawing(&mut self) {
        let document = &self.session.document;
        let shown = shown_pattern(document, self.trail.top());
        let Some(shown) = shown.filter(|shown| shown.tab != UiPatternTab::Details) else {
            return;
        };
        let page = shown.page(document);
        let first_note = note_steps(page.pattern()).first().copied();
        let step = first_note.filter(|_| shown.tab == UiPatternTab::Roll).unwrap_or_default();
        let visit = self.trail.top_mut();
        visit.pattern.go_to_step(step);
        visit.pattern.go_to_pitch(None);
        let view = shown.tab.view(visit);
        visit.cursor = Some(drawing_place(&PatternPage { view: &view, ..page }));
    }

    /// What a key does on a pattern's drawing; false where the keys are not on one, or where the key does nothing there
    /// and goes on to the page.
    pub(crate) fn press_on_pattern(&mut self, key: &str) -> bool {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else {
            return false;
        };
        if shown.tab == UiPatternTab::Details {
            return false;
        }
        match self.trail.top().cursor.clone() {
            Some(UiCursorPlace::Tab(title)) if key == DOWN && title == shown.tab.title() => {
                let place = drawing_place(&shown.page(&self.session.document));
                self.trail.top_mut().cursor = Some(place);
                true
            }
            Some(UiCursorPlace::Drawing | UiCursorPlace::Section(_)) => match move_of(key) {
                Some(way) => self.move_on_pattern(&shown, way),
                None if shown.tab == UiPatternTab::Kit => self.press_on_kit(&shown, key),
                None if shown.tab == UiPatternTab::Roll => match roll_act_of(key) {
                    Some(act) => {
                        self.act_on_roll(act);
                        true
                    }
                    None => false,
                },
                None => self.press_on_row(&shown, key),
            },
            _ => false,
        }
    }

    /// Move the drawing's cursor; Up from its top puts the cursor on the tab shown, and Left from its first step goes on
    /// to the sidebar.
    fn move_on_pattern(&mut self, shown: &UiShownPattern, way: PatternMove) -> bool {
        let page = shown.page(&self.session.document);
        let moved = page.moved(way);
        let place = drawing_place(&PatternPage { view: &moved, ..page });
        let visit = self.trail.top_mut();
        visit.typed = None;
        if moved == shown.view {
            return match way {
                PatternMove::Up => {
                    visit.cursor = Some(UiCursorPlace::Tab(shown.tab.title().to_string()));
                    true
                }
                PatternMove::Left => false,
                _ => true,
            };
        }
        visit.cursor = Some(place);
        visit.pattern = moved;
        true
    }

    /// A key on the steps' row the cursor is on: what its kind does with it, made as one undo step; nothing on a section's
    /// heading, where the page's own action opens or closes it.
    fn press_on_row(&mut self, shown: &UiShownPattern, key: &str) -> bool {
        let page = shown.page(&self.session.document);
        if page.shown() != PatternShown::Steps {
            return false;
        }
        let rows = page.rows();
        let (_, RowName::Row(row)) = shown.view.row_cursor(&rows) else {
            return false;
        };
        let Some(act) = act_of(RowKind::of(row), rows.is_drum(), key) else {
            return false;
        };
        let visit = self.trail.top();
        let typed = visit.typed.as_ref().and_then(|typed| typed.text_on(&UiCursorPlace::Drawing));
        let typed = typed.unwrap_or_default().to_string();
        let place = RowCell { row, step: page.cursor_step() };
        let edit = RowKeys { rows }.edit(place, &RowInput { act, key, typed: &typed });
        let at = UiStepRow { name: shown.name.clone(), step: place.step, row: row.to_string() };
        self.make_row_edit(&at, edit);
        true
    }

    /// Make a row's edit of a step: the digits typed so far noted, a question asked first, else the change made as one
    /// undo step (a number's later digits joining its first's), and then a refusal lit in the status.
    pub(crate) fn make_row_edit(&mut self, at: &UiStepRow, edit: RowEdit) {
        let steps = self.session.document.undo_step_count();
        if edit.continues {
            self.session.document.continue_edit();
        }
        let typed =
            edit.typed.clone().map(|text| UiTypedDigits::on(UiCursorPlace::Drawing, text, steps));
        self.trail.top_mut().typed = typed;
        if let Some(question) = edit.question {
            return self.ask_on_row(at, question);
        }
        if edit.changes() {
            let made = self.session.document.make_row_edit(&at.name, at.step, &edit);
            self.finish_pattern_edit(made);
        }
        if let Some(refusal) = edit.refusal {
            self.refuse(refusal);
        }
    }

    /// Ask what a row asks before it changes: a number or a length in a box holding its value, or a statement's part in
    /// a picker on its choice or in a box; the Chord dialog is not built yet.
    fn ask_on_row(&mut self, at: &UiStepRow, question: RowQuestion) {
        let (title, text) = match &question {
            RowQuestion::Number { title, value, .. } => (title.clone(), value.to_string()),
            RowQuestion::Length { title, value, .. } => (title.clone(), value.clone()),
            RowQuestion::Statement(statement) if statement.choices.is_some() => {
                let rows = statement.shown_choices().into_iter().map(|choice| vec![choice]);
                let (title, cursor) = (statement.title.clone(), statement.current_place());
                let asked =
                    UiQuestion::Row { at: at.clone(), question: Box::new(question.clone()) };
                let subject = UiPickerSubject::Question(asked);
                return self.open_picker(UiPicker::asking(subject, &title, rows.collect(), cursor));
            }
            RowQuestion::Statement(statement) => {
                (statement.title.clone(), statement.current_text())
            }
            RowQuestion::Chord { .. } => return self.say_not_built(ActionTitle::CHORD),
        };
        let asked = UiQuestion::Row { at: at.clone(), question: Box::new(question) };
        self.confirm(UiConfirmation::of_question(asked, &title, Vec::new()).with_text(text));
    }

    /// The answer to a row's question, written to the step's row: the statement's part chosen in its picker, or the
    /// number, length or part typed in its box.
    pub(crate) fn answer_row(
        &mut self,
        at: &UiStepRow,
        question: &RowQuestion,
        reply: &UiReply<'_>,
    ) {
        let answered = match (question, reply) {
            (RowQuestion::Statement(statement), UiReply::Row(row)) => Ok(statement.chosen(*row)),
            (_, UiReply::Yes(text)) => question.answer(text),
            (_, UiReply::Row(_)) => return,
        };
        match answered {
            Ok(edit) => self.make_row_edit(at, edit),
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Whether Remove step acts: on the Grid tab, where the steps' cursor is not on a drum's notes and the pattern has
    /// more than one step.
    pub(crate) fn can_remove_step(&self) -> bool {
        let shown = shown_pattern(&self.session.document, self.trail.top());
        shown.is_some_and(|shown| {
            shown.tab == UiPatternTab::Grid && shown.page(&self.session.document).can_remove_step()
        })
    }

    /// I: a blank step put before the cursor's step, one undo step.
    pub(crate) fn insert_step(&mut self) {
        if let Some((name, step)) = self.cursor_step() {
            let made = self.session.document.insert_pattern_step(&name, step);
            self.finish_pattern_edit(made);
        }
    }

    /// D: the cursor's step taken out, one undo step.
    pub(crate) fn remove_step(&mut self) {
        if let Some((name, step)) = self.cursor_step() {
            let made = self.session.document.remove_pattern_step(&name, step);
            self.finish_pattern_edit(made);
        }
    }

    /// The pattern the page shows, and the step its cursor is on.
    fn cursor_step(&self) -> Option<(String, usize)> {
        let shown = shown_pattern(&self.session.document, self.trail.top())?;
        let step = shown.page(&self.session.document).cursor_step();
        Some((shown.name, step))
    }

    /// The short legend at the foot of a pattern's drawing, on its Roll, Grid and Kit tabs alone (the user,
    /// 2026-12-14): the pattern page's own keys that act there, each its keys and title; none on any other page or tab.
    pub(crate) fn pattern_legend(&self) -> Vec<UiLegendKey> {
        let is_drawn = self.pattern_tab().is_some_and(|tab| tab != UiPatternTab::Details);
        let own = UiActionOwner::Pattern.actions();
        let keys = taking_keys(self).filter(|action| own.iter().any(|each| each.id == action.id));
        let keys = keys.filter(|_| is_drawn).filter_map(|action| {
            Some(UiLegendKey { keys: action.shown_keys()?, title: action.title.to_string() })
        });
        keys.collect()
    }

    /// A click on a cell of a pattern's steps, above their sections or in an open one: the steps' cursor goes to that
    /// row and step, where the keys then edit it, as the arrows would bring it; false for a click anywhere else.
    pub(crate) fn click_on_steps(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else {
            return false;
        };
        let Some(cell) = press.cell.filter(|_| shown.tab == UiPatternTab::Grid) else {
            return false;
        };
        let page = self.describe_page();
        let UiPageDescription::Details(details) = page.as_ref() else { return false };
        let (line, column) = (cell.line as usize, cell.column as usize);
        let at = if details.grid.as_ref().is_some_and(|grid| grid.target == Some(press.target)) {
            StepsLine::Above(line)
        } else {
            let Some(section) =
                details.sections.iter().find(|each| each.grid.target == Some(press.target))
            else {
                return false;
            };
            StepsLine::Section(&section.title, line)
        };
        let width = drawing_room(self.trail.top()).width;
        let Some(view) = shown.page(&self.session.document).view_on_cell(width, at, column) else {
            return false;
        };
        let place =
            drawing_place(&PatternPage { view: &view, ..shown.page(&self.session.document) });
        let visit = self.trail.top_mut();
        visit.pattern = view;
        visit.cursor = Some(place);
        true
    }
}
