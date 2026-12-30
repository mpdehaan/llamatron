// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing by keys, on its Roll and Kit tabs. Down from the lowest of the pattern's fields over the drawing
//! puts the cursor in the drawing; there the arrows move it (Up from its top going back to those fields, Down from its
//! lowest row to the buttons of the boxes under the notes, Left from its first step on to the sidebar; Left and Right
//! where following the play head left the cursor off screen as `play_head` says), Home and End go to the first and last
//! step, and PgUp and PgDn go to a kit's voices and lanes and an octave up and down on the roll, the view moving with the
//! cursor. On a row of a box each key does what the row's kind does with it: `[` and `]` step its value, `Bksp` clears
//! it, digits type a number (all of a number's digits one undo step), Space and ENTER flip a switch or step a choice, and
//! ENTER asks a number in a box. Each change is one step of the set's history, but `[` and `]` on a kit's hit and on a
//! note of the roll, which are one step until the cursor leaves the cell or the note.

use llamatron_drawing::pattern::scroll::RollTop;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::objects::pattern::hit_edits::PUT_OR_TAKE_HIT;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::pattern_rows::box_lines::ClipSetting;
use llamatron_model::pages::pattern_rows::edits::{RowEdit, RowQuestion};
use llamatron_model::pages::undo_grouping::UndoGrouping;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::grid::GridMove;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::pattern_page::grids::CellAct;
use llamatron_session::pattern_page::questions::{PageQuestion, StepRowPlace};
use llamatron_session::prompts::Dropdown;
use llamatron_strings::utils::pairs::lookup;

use crate::description::details::UiFieldSubject;
use crate::description::page::UiPageDescription;
use crate::looks::bespoke::pattern::{lay_out_roll, shown_pattern, UiShownPattern};
use crate::window::field_arrows::{field_toward, lowest_field};
use crate::window::UiWindow;

/// The move a key makes of a grid's cursor.
pub(crate) fn move_of(key: Key) -> Option<GridMove> {
    Some(match key {
        Key::Up => GridMove::Up,
        Key::Down => GridMove::Down,
        Key::Left => GridMove::Left,
        Key::Right => GridMove::Right,
        Key::Home => GridMove::FirstStep,
        Key::End => GridMove::LastStep,
        Key::PageUp => GridMove::SectionBefore,
        Key::PageDown => GridMove::SectionAfter,
        _ => return None,
    })
}

fn clip_field(of_clip: ClipSetting) -> UiFieldSubject {
    UiFieldSubject::setting(&of_clip.clip.shared(), of_clip.setting)
}

impl UiWindow {
    /// How far the drawing of the pattern's page on top is scrolled: as the window last laid it out, else not at all.
    pub(crate) fn pattern_scroll(&self) -> PatternScroll {
        let shown = self.session.navigation.trail().top().id;
        lookup(&self.pattern_scrolls, &shown).copied().unwrap_or_default()
    }

    /// Store how far the drawing of the pattern's page on top is scrolled.
    pub(crate) fn store_pattern_scroll(&mut self, scroll: PatternScroll) {
        let shown = self.session.navigation.trail().top().id;
        self.pattern_scrolls.retain(|(visit, _)| *visit != shown);
        self.pattern_scrolls.push((shown, scroll));
    }

    /// The piano roll laid out in the room the glass has, where the page on top shows it, over what is behind its notes
    /// as the set is now, its scroll stored; only once the set, the page's visit, the room or the scroll differ from
    /// what the last laying out left, as laying out again from that gives the same.
    pub(crate) fn lay_out_roll(&mut self) {
        self.session.refresh_roll_behind();
        let revision = self.session.document.revision();
        let shown = self.shown_visit();
        if self.roll_laid_from.as_ref() == Some(&(revision, shown)) {
            return;
        }
        let scroll = self.pattern_scroll();
        let top = self.session.navigation.trail_mut().top_mut();
        if let Some(laid) = lay_out_roll(&self.session.document, (self.room, scroll), top) {
            self.store_pattern_scroll(laid);
        }
        self.roll_laid_from = Some((revision, self.shown_visit()));
    }

    /// The cursor put into a pattern's drawing as the page opens on its Roll or Kit tab or the tab is clicked, so that the
    /// keys go on from there, never from the tab's word: on the Roll onto the pattern's first note, else onto its
    /// scale's root in the default octave on the first step, the roll scrolled to where it opens; on the Kit onto the
    /// first step. Nothing on a tab of the pattern's settings or another page.
    pub(crate) fn land_in_drawing(&mut self) {
        let document = &self.session.document;
        let shown = shown_pattern(document, self.session.navigation.trail().top());
        let Some(shown) = shown.filter(|shown| is_pattern_drawing(shown.tab)) else {
            return;
        };
        let view = shown.page(document).landed();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern = view;
        visit.cursor = Some(Focus::GridCell);
        let scroll = PatternScroll { roll_top: RollTop::Opening, ..self.pattern_scroll() };
        self.store_pattern_scroll(scroll);
    }

    /// The cursor put on the first step of the pattern's drawing shown, wherever on the page it was, the keys going to
    /// the page, as a double click on Stop puts it (3549 A): on the Roll on the note there, the roll scrolled to center
    /// its row, where the first step has one. Nothing on a tab of the pattern's settings or another page (7301).
    pub(crate) fn go_to_first_step(&mut self) {
        let document = &self.session.document;
        let shown = shown_pattern(document, self.session.navigation.trail().top());
        let Some(shown) = shown.filter(|shown| is_pattern_drawing(shown.tab)) else {
            return;
        };
        let page = shown.page(document);
        let view = page.first_step();
        let is_centered = page.first_step_pitch().is_some();
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.pattern = view;
        visit.cursor = Some(Focus::GridCell);
        self.session.navigation.give_keys(KeyRegion::Page);
        if is_centered {
            let scroll = PatternScroll { roll_top: RollTop::Centered, ..self.pattern_scroll() };
            self.store_pattern_scroll(scroll);
        }
    }

    /// What a key does on a pattern's drawing; false where the keys are not on one, or where the key does nothing there
    /// and goes on to the page.
    pub(crate) fn press_on_pattern(&mut self, key: Key) -> bool {
        let Some(shown) = self.shown_pattern() else {
            return false;
        };
        if !is_pattern_drawing(shown.tab) {
            return false;
        }
        match self.session.navigation.trail().top().cursor.clone() {
            Some(Focus::Field(field)) if key == Key::Down && self.is_lowest(&field) => {
                self.session.navigation.trail_mut().top_mut().cursor = Some(Focus::GridCell);
                true
            }
            Some(Focus::BoxButton(_)) if key == Key::Up => {
                let lowest = shown.page(&self.session.document).at_lowest_row();
                let visit = self.session.navigation.trail_mut().top_mut();
                visit.pattern = lowest;
                visit.cursor = Some(Focus::GridCell);
                true
            }
            Some(Focus::GridCell) => match move_of(key) {
                Some(way) => self.press_off_screen(way) || self.move_on_pattern(&shown, way),
                None => self.press_on_cell(&shown, key),
            },
            _ => false,
        }
    }

    /// Whether a field of the page has no field under it, so that Down from it goes into the drawing.
    fn is_lowest(&self, field: &FieldId) -> bool {
        let UiPageDescription::Details(details) = &*self.describe_page() else { return false };
        field_toward(details, &Focus::Field(field.clone()), Key::Down).is_none()
    }

    /// The lowest field over the drawing, the leftmost of them, where Up from the drawing's top goes; none on a page
    /// of no fields.
    fn lowest_field(&self) -> Option<FieldId> {
        let UiPageDescription::Details(details) = &*self.describe_page() else { return None };
        lowest_field(details)
    }

    /// The first of the buttons that open the boxes under the notes, where Down from the drawing's lowest row goes; none
    /// on a page of none.
    fn first_box_button(&self) -> Option<Focus> {
        let UiPageDescription::Details(details) = &*self.describe_page() else { return None };
        details.box_buttons.iter().find_map(|button| button.section).map(Focus::BoxButton)
    }

    /// Move the drawing's cursor; Up from its top puts the cursor on the lowest field over it, else on the tab shown,
    /// Down from its lowest row on the first button under it, and Left from its first step goes on to the sidebar.
    fn move_on_pattern(&mut self, shown: &UiShownPattern, way: GridMove) -> bool {
        self.session.navigation.trail_mut().top_mut().typed = None;
        let Some(moved) = shown.page(&self.session.document).moved(way) else {
            return self.leave_drawing(shown, way);
        };
        let climbed = moved.pitch().zip(shown.view.pitch()).map(|(to, from)| to - from);
        self.session.navigation.trail_mut().top_mut().pattern = moved;
        if matches!(way, GridMove::SectionBefore | GridMove::SectionAfter) {
            self.scroll_with_cursor(climbed.unwrap_or_default());
        }
        true
    }

    /// Move the cursor past the edge of the drawing that a move is toward; false where the move goes on to the sidebar.
    fn leave_drawing(&mut self, shown: &UiShownPattern, way: GridMove) -> bool {
        let reached = match way {
            GridMove::Up => Some(self.lowest_field().map_or(Focus::Tab(shown.tab), Focus::Field)),
            GridMove::Down => self.first_box_button(),
            _ => None,
        };
        if reached.is_some() {
            self.session.navigation.trail_mut().top_mut().cursor = reached;
        }
        way != GridMove::Left
    }

    /// The roll scrolled with a cursor that PgUp or PgDn moved, by as many pitches as the cursor climbed, so that the
    /// cursor's row stays where it was on screen.
    fn scroll_with_cursor(&mut self, climbed: i64) {
        let scroll = self.pattern_scroll();
        let roll_top = scroll.roll_top.moved_by(climbed);
        self.store_pattern_scroll(PatternScroll { roll_top, ..scroll });
    }

    /// Whether the cell under the cursor of the pattern's drawing takes a key.
    pub(crate) fn is_taken_by_cell(&self, key: Key) -> bool {
        let shown = self.shown_pattern();
        shown.is_some_and(|shown| shown.page(&self.session.document).cell_act(key, "").is_some())
    }

    /// A key on the cell under the grid's cursor: what the session says the cell does with it, made as one undo step;
    /// false for a key the cell takes nothing from.
    pub(crate) fn press_on_cell(&mut self, shown: &UiShownPattern, key: Key) -> bool {
        let visit = self.session.navigation.trail().top();
        let typed = visit.typed.as_ref().and_then(|typed| typed.text_on(&Focus::GridCell));
        let typed = typed.unwrap_or_default().to_string();
        let Some(act) = shown.page(&self.session.document).cell_act(key, &typed) else {
            return false;
        };
        self.perform_cell_act(shown, act);
        true
    }

    /// What a key or a click does on the cell under the grid's cursor, as the session says, in the undo step it belongs to.
    pub(crate) fn perform_cell_act(&mut self, shown: &UiShownPattern, act: CellAct) {
        match act {
            CellAct::Row(at, edit) => self.make_row_edit(&at, *edit),
            CellAct::EditClip(of_clip, edit) => self.change_field(&clip_field(of_clip), edit),
            CellAct::ChooseForClip(of_clip) => self.ask_for_clip(of_clip),
            CellAct::PlaceNote => self.place_note(),
            CellAct::EditNote => self.edit_note(),
            CellAct::EditTakenHit => {
                self.session.step_history(HistoryDirection::Undo);
                self.edit_note();
            }
            CellAct::Edit(operation, target) => {
                self.run_on_cell(operation, target);
            }
            CellAct::StepNoteLength(operation, target) => {
                self.change_cell(UndoGrouping::Steps, |window| {
                    window.run_on_cell(operation, target);
                });
            }
            CellAct::PutOrTakeHit(target) => {
                self.run_on_cell(&PUT_OR_TAKE_HIT, target);
                self.note_put_voice();
            }
            CellAct::StepHit(place, direction) => {
                self.session.step_hit(self.steps_owner(Focus::GridCell), &place, direction);
            }
            CellAct::AskLaneNumber => self.ask_lane_number(shown),
        }
    }

    /// Make a row's edit of a step: a question asked first, else the change made, in the undo step it belongs to.
    pub(crate) fn make_row_edit(&mut self, at: &StepRowPlace, edit: RowEdit) {
        let RowEdit { rows, grouping, question } = edit;
        self.change_cell(grouping, |window| {
            if let Some(question) = question {
                window.ask_on_row(at, question);
            } else if rows.changes() {
                let write = StepWrite { name: at.name.clone(), step: at.step, rows };
                window.run_on_cell(&WRITE_STEP, Target::Step(write));
            }
        });
    }

    fn ask_for_clip(&mut self, of_clip: ClipSetting) {
        let field = clip_field(of_clip);
        if let Some(row) = self.field_row(&field) {
            let dropdown = Dropdown::Cell(PageQuestion::Clip(of_clip));
            self.session.ask_in_dropdown(dropdown, field.rows, &FieldPicker::of(&row));
        }
    }

    /// Choose the choice at a place in the list that a setting of the clip asked.
    pub(crate) fn choose_for_clip(&mut self, of_clip: ClipSetting, place: usize) {
        let field = clip_field(of_clip);
        let choices = self.field_row(&field).map(|row| FieldPicker::of(&row));
        if let Some(key) = choices.as_ref().and_then(|choices| choices.keys.get(place)) {
            self.change_field(&field, FieldEdit::Choose(key.as_deref()));
        }
    }

    /// Ask what a row asks before it changes, by the prompt it asks.
    fn ask_on_row(&mut self, at: &StepRowPlace, question: RowQuestion) {
        let prompt = question.prompt();
        let asked = PageQuestion::Row { at: at.clone(), question: Box::new(question) };
        self.session.ask_on_page(asked, prompt);
    }

    /// Whether Remove step acts: on a setting's own editor, where its row has more than its fewest steps; on a
    /// pattern's drawing, where the pattern has more than one step.
    pub(crate) fn can_remove_step(&self) -> bool {
        let shown = self.shown_pattern().filter(|shown| is_pattern_drawing(shown.tab));
        self.can_remove_own_step()
            || shown.is_some_and(|shown| shown.page(&self.session.document).can_remove_step())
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
}
