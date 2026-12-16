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

use llamatron_drawing::pattern::steps::StepsLine;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::commands::availability::CommandScope;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::TypedDigits;
use llamatron_session::pattern_page::moves::PatternMove;
use llamatron_session::pattern_page::questions::{PageQuestion, StepRowPlace};
use llamatron_session::pattern_page::rows::edits::{
    RowAct, RowCell, RowEdit, RowInput, RowKeys, RowKind, RowQuestion,
};
use llamatron_session::pattern_page::{PatternPage, PatternShown};

use crate::actions::{shown_keys, title};
use crate::description::details::{UiLegendKey, UiPageSection};
use crate::description::page::UiPageDescription;
use crate::looks::bespoke::pattern::{
    drawing_room, lay_out_roll, shown_pattern, view_on, UiShownPattern,
};
use crate::window::constants::NOTE_LETTERS;
use crate::window::input::UiPointerPress;
use crate::window::UiWindow;

/// The move a key makes of a pattern's cursor.
fn move_of(key: Key) -> Option<PatternMove> {
    Some(match key {
        Key::Up => PatternMove::Up,
        Key::Down => PatternMove::Down,
        Key::Left => PatternMove::Left,
        Key::Right => PatternMove::Right,
        Key::Home => PatternMove::FirstStep,
        Key::End => PatternMove::LastStep,
        Key::PageUp => PatternMove::SectionBefore,
        Key::PageDown => PatternMove::SectionAfter,
        _ => return None,
    })
}

/// The act a key makes on a row of a kind, as the tracker's keys of that kind make it.
fn act_of(kind: RowKind, is_drum: bool, key: Key) -> Option<RowAct> {
    let typed = key.character();
    let is_digit = typed.is_some_and(|character| character.is_ascii_digit());
    let is_letter = typed.is_some_and(|character| NOTE_LETTERS.contains(character));
    Some(match (kind, key) {
        (_, Key::Character('[')) => RowAct::Less,
        (_, Key::Character(']')) => RowAct::More,
        (_, Key::Backspace) => RowAct::Clear,
        (RowKind::Degree | RowKind::Octave | RowKind::Number, _) if is_digit => RowAct::Digit,
        (RowKind::Degree, _) if is_letter => RowAct::Note,
        (RowKind::Degree, Key::Space | Key::Enter) if is_drum => RowAct::PlaceNote,
        (RowKind::Degree, Key::Space) => RowAct::ToggleNote,
        (RowKind::Toggle | RowKind::KeyswitchSlot, Key::Space | Key::Enter) => RowAct::Toggle,
        (RowKind::Cycle, Key::Space | Key::Enter)
        | (RowKind::Chord | RowKind::Statement, Key::Space) => RowAct::More,
        (RowKind::Chord | RowKind::Statement, Key::Enter) => RowAct::Choose,
        (RowKind::Gate | RowKind::Number, Key::Enter) => RowAct::Ask,
        _ => return None,
    })
}

/// Where the window's cursor stands for a pattern's drawing: on the steps' section heading its own cursor is on, else
/// in the drawing.
fn drawing_place(page: &PatternPage<'_>) -> Focus {
    match page.rows().reachable_row(page.view.row()) {
        (_, RowName::Section(word)) if page.shown() == PatternShown::Steps => {
            RowSection::named(word).map_or(Focus::Drawing, Focus::Section)
        }
        _ => Focus::Drawing,
    }
}

impl UiWindow {
    /// How far the drawing of the pattern's page on top is scrolled: as the window last laid it out, else not at all.
    pub(crate) fn pattern_scroll(&self) -> PatternScroll {
        let page = &self.session.navigation.trail().top().address;
        let stored = self.pattern_scrolls.iter().find(|(address, _)| address == page);
        stored.map(|(_, scroll)| *scroll).unwrap_or_default()
    }

    /// Store how far the drawing of the pattern's page on top is scrolled.
    pub(crate) fn store_pattern_scroll(&mut self, scroll: PatternScroll) {
        let page = self.session.navigation.trail().top().address.clone();
        self.pattern_scrolls.retain(|(address, _)| *address != page);
        self.pattern_scrolls.push((page, scroll));
    }

    /// The piano roll laid out in the room the glass has, where the page on top shows it, its scroll stored.
    pub(crate) fn lay_out_roll(&mut self) {
        let scroll = self.pattern_scroll();
        let top = self.session.navigation.trail_mut().top_mut();
        if let Some(laid) = lay_out_roll(&self.session.document, (self.room, scroll), top) {
            self.store_pattern_scroll(laid);
        }
    }

    /// The cursor put into a pattern's drawing as the page opens on its Roll, Grid or Kit tab or the tab is clicked, so
    /// that the keys go on from there, never from the tab's word: on the Roll onto the pattern's first note, else onto
    /// its scale's root in the default octave on the first step; on the Grid and the Kit onto the first step. Nothing on
    /// Details or another page.
    pub(crate) fn land_in_drawing(&mut self) {
        let document = &self.session.document;
        let shown = shown_pattern(document, self.session.navigation.trail().top());
        let Some(shown) = shown.filter(|shown| shown.tab != tabs::DETAILS) else {
            return;
        };
        let page = shown.page(document);
        let first_note = note_steps(page.pattern()).first().copied();
        let step = first_note.filter(|_| shown.tab == tabs::ROLL).unwrap_or_default();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern.go_to_step(step);
        visit.pattern.go_to_pitch(None);
        let view = view_on(shown.tab, visit);
        visit.cursor = Some(drawing_place(&PatternPage { view: &view, ..page }));
    }

    /// What a key does on a pattern's drawing; false where the keys are not on one, or where the key does nothing there
    /// and goes on to the page.
    pub(crate) fn press_on_pattern(&mut self, key: Key) -> bool {
        let Some(shown) = self.shown_pattern() else {
            return false;
        };
        if shown.tab == tabs::DETAILS {
            return false;
        }
        match self.session.navigation.trail().top().cursor.clone() {
            Some(Focus::Tab(name)) if key == Key::Down && name == shown.tab => {
                let place = drawing_place(&shown.page(&self.session.document));
                self.session.navigation.trail_mut().top_mut().cursor = Some(place);
                true
            }
            Some(Focus::Drawing | Focus::Section(_)) => match move_of(key) {
                Some(way) => self.move_on_pattern(&shown, way),
                None if shown.tab == tabs::KIT => self.press_on_kit(&shown, key),
                None if shown.tab == tabs::ROLL => self.press_on_roll(key),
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
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.typed = None;
        if moved == shown.view {
            return match way {
                PatternMove::Up => {
                    visit.cursor = Some(Focus::Tab(shown.tab));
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
    fn press_on_row(&mut self, shown: &UiShownPattern, key: Key) -> bool {
        let page = shown.page(&self.session.document);
        if page.shown() != PatternShown::Steps {
            return false;
        }
        let rows = page.rows();
        let (_, RowName::Row(row)) = rows.reachable_row(shown.view.row()) else {
            return false;
        };
        let Some(act) = act_of(RowKind::of(row), rows.is_drum(), key) else {
            return false;
        };
        let visit = self.session.navigation.trail().top();
        let typed = visit.typed.as_ref().and_then(|typed| typed.text_on(&Focus::Drawing));
        let typed = typed.unwrap_or_default().to_string();
        let place = RowCell { row, step: page.cursor_step() };
        let edit = RowKeys { rows }.edit(place, &RowInput { act, key, typed: &typed });
        let at = StepRowPlace { name: shown.name.clone(), step: place.step, row: row.to_string() };
        self.make_row_edit(&at, edit);
        true
    }

    /// Make a row's edit of a step: the digits typed so far noted, a question asked first, else the change made as one
    /// undo step (a number's later digits joining its first's), and then a refusal lit in the status.
    pub(crate) fn make_row_edit(&mut self, at: &StepRowPlace, edit: RowEdit) {
        let gesture = self.session.document.gesture_start();
        if edit.continues {
            self.session.document.continue_edit();
        }
        let typed = edit.typed.clone().map(|text| TypedDigits::on(Focus::Drawing, text, gesture));
        self.session.navigation.trail_mut().top_mut().typed = typed;
        if let Some(question) = edit.question {
            return self.ask_on_row(at, question);
        }
        if edit.rows.changes() {
            let write = StepWrite { name: at.name.clone(), step: at.step, rows: edit.rows };
            self.run_on_cell(&WRITE_STEP, Target::Step(write));
        }
        if let Some(refusal) = edit.refusal {
            self.show_refusal(refusal);
        }
    }

    /// Ask what a row asks before it changes, by the prompt it asks; a chord in the Chord dialog.
    fn ask_on_row(&mut self, at: &StepRowPlace, question: RowQuestion) {
        if let RowQuestion::Chord { opens_on } = question {
            return self.pick_chord(&at.name, at.step, opens_on);
        }
        if let Some(prompt) = question.prompt() {
            self.ask_on_page(PageQuestion::Row { at: at.clone(), question }, prompt);
        }
    }

    /// Whether Remove step acts: on the Grid tab, where the steps' cursor is not on a drum's notes and the pattern has
    /// more than one step.
    pub(crate) fn can_remove_step(&self) -> bool {
        let shown = self.shown_pattern();
        shown.is_some_and(|shown| {
            shown.tab == tabs::GRID && shown.page(&self.session.document).can_remove_step()
        })
    }

    /// I or D: the model's Insert step or Remove step run on the cursor's step.
    pub(crate) fn run_on_step(&mut self, operation: &'static Operation) {
        let Some((name, step)) = self.cursor_step() else { return };
        if let Some(target) = WholePattern::new(self.session.document.scope(), &name, step) {
            self.run_operation(operation, Request::new(Target::Pattern(target)));
        }
    }

    /// The pattern the page shows, and the step its cursor is on.
    fn cursor_step(&self) -> Option<(String, usize)> {
        let shown = self.shown_pattern()?;
        let step = shown.page(&self.session.document).cursor_step();
        Some((shown.name, step))
    }

    /// The short legend at the foot of a pattern's drawing, on its Roll, Grid and Kit tabs alone (the user,
    /// 2026-12-14): the pattern page's own keys that act there, each its keys and title; none on any other page or tab.
    pub(crate) fn pattern_legend(&self) -> Vec<UiLegendKey> {
        if !self.pattern_tab().is_some_and(|tab| tab != tabs::DETAILS) {
            return Vec::new();
        }
        self.dispatcher()
            .taking_keys()
            .into_iter()
            .filter(|command| command.scope() == Some(CommandScope::Pattern))
            .filter_map(|command| {
                Some(UiLegendKey { keys: shown_keys(command)?, title: title(command).to_string() })
            })
            .collect()
    }

    /// A click on a cell of a pattern's steps, above their sections or in an open one: the steps' cursor goes to that
    /// row and step, where the keys then edit it, as the arrows would bring it; false for a click anywhere else.
    pub(crate) fn click_on_steps(&mut self, press: &UiPointerPress) -> bool {
        let Some(shown) = self.shown_pattern() else {
            return false;
        };
        let Some(cell) = press.cell.filter(|_| shown.tab == tabs::GRID) else {
            return false;
        };
        let page = self.describe_page();
        let UiPageDescription::Details(details) = page.as_ref() else { return false };
        let (line, column) = (cell.line as usize, cell.column as usize);
        let at = if details.grid.as_ref().is_some_and(|grid| grid.target == Some(press.target)) {
            StepsLine::Above(line)
        } else {
            let is_clicked = |each: &&UiPageSection| each.grid.target == Some(press.target);
            let Some(section) =
                details.sections.iter().find(is_clicked).and_then(|each| each.section)
            else {
                return false;
            };
            StepsLine::Section(section, line)
        };
        let width = drawing_room(self.room).width;
        let drawing = shown.drawing(&self.session.document, self.pattern_scroll());
        let Some((row, step)) = drawing.view_on_cell(width, at, column) else {
            return false;
        };
        let mut view = shown.view.clone();
        view.go_to_row(row);
        view.go_to_step(step);
        let place =
            drawing_place(&PatternPage { view: &view, ..shown.page(&self.session.document) });
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern = view;
        visit.cursor = Some(place);
        true
    }
}
