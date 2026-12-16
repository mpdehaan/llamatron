// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog of a pattern's step, the session's (`ChordPicker`), drawn on the glass as the text UI draws it: its
//! five lists side by side, the Borrow scale fly-out over them, the sentence and the keyboard, with OK and Cancel at
//! its foot (1551 A). The arrows move along a list and between lists, Tab goes to the next list, Space flips a tension
//! and opens a Borrow scale row, ENTER opens a Borrow scale row and chooses on any other list, and in the fly-out the
//! arrows move, Left and ESC close it and ENTER borrows the type under its cursor. A click on a row does what the arrows
//! would to reach it, on a tension flipping it and on a Borrow scale row opening it (1552 A). The step follows the
//! choice as it changes; OK keeps it, as one undo step, and Cancel, ESC or a click outside puts it back.

use llamatron_document::Document;
use llamatron_drawing::boxes::Weight;
use llamatron_drawing::chord_dialog::{ChordDialogDrawing, VISIBLE_ROWS};
use llamatron_drawing::frame::{Frame, FrameEdge};
use llamatron_drawing::keyboard::{chord_keys, Keyboard, KeyboardView};
use llamatron_drawing::text::Text;
use llamatron_drawing::{Styles, SPACE};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::pattern::notes::{scale_half_steps, scale_root, scales_of_pattern};
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_session::chord_dialog::step::{step_chord_dialog, step_chord_words};
use llamatron_session::chord_dialog::{ChordChoice, ChordPicker};
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;

use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::confirmation::UiAnswer;
use crate::subwindows::step_dialog::{drawing_dialog, UiDrawnCursor};
use crate::window::input::UiGridCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// How far the fly-out stands right of the lists, as the text UI places it.
const FLYOUT_SHIFT: usize = 2;
/// The fly-out's box sides, and the cells inside its box before its text.
const BOX_SIDES: usize = 2;
const BOX_INDENT: usize = 2;
/// The fly-out box's top edge, above its first line.
const BOX_TOP: usize = 1;
/// The lines the fly-out's box covers at least: the lists' heading, their rows and the blank line under them.
const FLYOUT_LINES: usize = 1 + VISIBLE_ROWS + 1;

/// The Chord dialog open on a step of a pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct UiChordDialog {
    picker: ChordPicker,
    pattern: String,
    step: usize,
}

impl UiChordDialog {
    /// The dialog on a step of a pattern, its cursor on a list; none where the set holds no such pattern.
    pub fn of(
        document: &Document,
        pattern: &str,
        step: usize,
        opens_on: ChordList,
    ) -> Option<UiChordDialog> {
        let picker = step_chord_dialog(document, pattern, step, opens_on)?;
        Some(UiChordDialog { picker, pattern: pattern.to_string(), step })
    }

    /// The dialog's lists, cursor and fly-out as the drawing reads them.
    fn drawing(&self) -> ChordDialogDrawing<'_> {
        let picker = &self.picker;
        let offer = picker.offer();
        ChordDialogDrawing {
            lists: picker.lists(),
            list: picker.list(),
            chosen_rows: ChordList::ALL.map(|list| picker.chosen_row(list)),
            row_counts: ChordList::ALL.map(|list| picker.row_count(list)),
            quality_names: &offer.quality_names,
            inversions: &offer.inversions,
            doublings: picker.doublings(),
            picked: picker.picked(),
            kind: picker.kind(),
            flyout: picker.flyout(),
        }
    }

    fn choice_lines(&self, document: &Document) -> Vec<Text> {
        let choice = self.picker.choice();
        let sentences = step_chord_words(document, &self.pattern, self.step, &choice).sentences();
        let keyboard = self.keyboard(document, &choice);
        self.drawing().lines(&sentences, keyboard)
    }

    /// The keyboard holding a choice of the step's chord, on a melodic pattern of one scale; none on any other, or
    /// where the choice names no notes.
    fn keyboard(&self, document: &Document, choice: &ChordChoice) -> Option<Vec<Text>> {
        let setlist = document.setlist();
        if setlist.pattern(&self.pattern).is_none_or(Pattern::is_drum) {
            return None;
        }
        let scales = scales_of_pattern(setlist, document.song(), &self.pattern);
        let [scale]: [_; 1] = scales.try_into().ok()?;
        let names = step_chord_words(document, &self.pattern, self.step, choice).note_names();
        if names.is_empty() {
            return None;
        }
        let inversion =
            choice.quality.as_ref().and(choice.inversion).map(|inversion| inversion as usize);
        let keyboard = Keyboard {
            root: scale_root(setlist, &scale),
            half_steps: scale_half_steps(setlist, &scale),
            chord: chord_keys(&names, inversion, choice.doubling.as_deref()),
        };
        Some(KeyboardView { rows: keyboard.rows() }.lines())
    }

    /// The dialog: its title over its drawing, with the fly-out drawn over the lists where it is open, the cursor marked
    /// on its row, and OK and Cancel.
    pub fn subwindow(&self, document: &Document) -> UiSubwindowDescription {
        let mut lines = self.choice_lines(document);
        let drawing = self.drawing();
        if let Some(flyout) = drawing.flyout_lines() {
            lay_flyout_over(&mut lines, &flyout, drawing.width());
        }
        let target = UiTargetId(UiTargetRange::ChordDrawing.first());
        drawing_dialog(self.picker.title(), &lines, target, &self.cursor())
    }

    /// Where the cursor is drawn: on the fly-out's row where it is open, else on its list's.
    fn cursor(&self) -> UiDrawnCursor {
        let drawing = self.drawing();
        match drawing.flyout_cursor() {
            Some(row) => UiDrawnCursor {
                line: BOX_TOP + row,
                column: FLYOUT_SHIFT + BOX_INDENT,
                width: drawing.width() - FLYOUT_SHIFT - BOX_SIDES - BOX_INDENT,
            },
            None => {
                let (line, column, width) = drawing.cursor_cell();
                UiDrawnCursor { line, column, width }
            }
        }
    }

    /// A key: what it does to the dialog, which the step follows; YES where it chooses the chord.
    pub fn press(&mut self, session: &mut SetSession, key: Key) -> Option<UiAnswer> {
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
            (false, _, Key::Enter) => return Some(UiAnswer::Yes),
            _ => {}
        }
        self.follow(session);
        None
    }

    /// A click on the dialog's drawing: on a row of the fly-out its cursor goes there; on a list's row the cursor goes
    /// there, a tension flipping and a Borrow scale row opening. Whether it was on the dialog's drawing.
    pub fn click(
        &mut self,
        session: &mut SetSession,
        target: UiTargetId,
        cell: Option<UiGridCell>,
    ) -> bool {
        if target != UiTargetId(UiTargetRange::ChordDrawing.first()) {
            return false;
        }
        let Some(cell) = cell else { return true };
        let (line, column) = (cell.line as usize, cell.column as usize);
        let drawing = self.drawing();
        let flyout_row = line.checked_sub(BOX_TOP).and_then(|line| drawing.flyout_row_at(line));
        let list_row = drawing.row_at(line, column);
        if self.picker.has_flyout() {
            if let Some(row) = flyout_row {
                self.picker.choose_flyout_row(row);
            }
        } else if let Some((list, row)) = list_row {
            self.picker.choose_row(list, row);
            match list {
                ChordList::Tension => self.picker.toggle_tension(),
                ChordList::Scale => self.picker.open_scale_row(),
                _ => {}
            }
        }
        self.follow(session);
        true
    }

    /// ESC with the fly-out open closes it alone; whether it was open.
    pub fn close_flyout(&mut self, session: &mut SetSession) -> bool {
        let was_open = self.picker.has_flyout();
        self.picker.close_flyout();
        self.follow(session);
        was_open
    }

    /// The step follows a change of the choice, every change after the first continuing its undo step.
    fn follow(&mut self, session: &mut SetSession) {
        let continues = self.picker.has_shown_change();
        if let Some(now) = self.picker.shown_change() {
            self.write(session, &now, continues);
        }
    }

    /// A choice written to the step's chord rows by the model's write of a step, joining the dialog's undo step where it
    /// continues one.
    fn write(&self, session: &mut SetSession, choice: &ChordChoice, continues: bool) {
        if continues {
            session.document.continue_edit();
        }
        let write =
            StepWrite { name: self.pattern.clone(), step: self.step, rows: choice.step_rows() };
        // A choice the lists offer is one the step's rows take, so nothing is refused.
        session.run(&WRITE_STEP, Request::new(Target::Step(write)));
    }

    /// The dialog answered: YES keeps the choice, written as the one undo step of its changes; NO puts the step back as
    /// it was, where it followed a change.
    pub fn answer(&self, session: &mut SetSession, answer: UiAnswer) {
        let continues = self.picker.has_shown_change();
        match answer {
            UiAnswer::Yes => self.write(session, &self.picker.choice(), continues),
            UiAnswer::No if continues => self.write(session, self.picker.first(), continues),
            UiAnswer::No => {}
        }
    }
}

/// The fly-out's lines in a box laid over the dialog's lines, from their top, shifted right as the text UI shifts it.
fn lay_flyout_over(lines: &mut Vec<Text>, flyout: &[Text], width: usize) {
    let frame = Frame::new(Weight::Heavy);
    let box_width = width - FLYOUT_SHIFT;
    let inner = box_width - BOX_SIDES - BOX_INDENT;
    let mut content: Vec<Text> = flyout.to_vec();
    let shown =
        content.iter().rposition(|line| !line.text().trim().is_empty()).map_or(0, |last| last + 1);
    content.truncate(shown.max(FLYOUT_LINES - BOX_SIDES));
    content.resize(content.len().max(FLYOUT_LINES - BOX_SIDES), Text::default());
    let mut boxed = vec![Text::plain(&frame.edge(FrameEdge::Top, box_width - BOX_SIDES))];
    for line in content {
        let mut framed = Text::plain(&format!("{}{SPACE}", frame.bar()));
        framed.append_text(&line.slice_cells(inner));
        framed.append(&SPACE.repeat(inner.saturating_sub(line.cell_len())), Styles::PLAIN);
        framed.append(&format!("{SPACE}{}", frame.bar()), Styles::PLAIN);
        boxed.push(framed);
    }
    boxed.push(Text::plain(&frame.edge(FrameEdge::Bottom, box_width - BOX_SIDES)));
    if lines.len() < boxed.len() {
        lines.resize(boxed.len(), Text::default());
    }
    for (line, framed) in lines.iter_mut().zip(boxed) {
        let mut laid = line.slice(0, FLYOUT_SHIFT);
        laid.append(&SPACE.repeat(FLYOUT_SHIFT.saturating_sub(laid.cell_len())), Styles::PLAIN);
        laid.append_text(&framed);
        *line = laid;
    }
}
