// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own, as every front end holds it while it is open: the step its cursor is on
//! along the row it edits and the line of the step where a step has several, what a key or a press of the pointer does
//! there, and each edit made as one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::commands::dialog::{Answer, Dialog};
use llamatron_model::objects::generators::progression::ChordPart;
use llamatron_model::objects::pattern::rows::RowKind;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_model::pages::own_editors::{
    EditedSetting, HeldSteps, OwnEditor, StepPlace, StepRowEdit, MINUS,
};
use llamatron_model::pages::pattern_rows::edits::RowAct;
use llamatron_model::pages::undo_grouping::UndoGrouping;

use crate::chord_dialog::home::ChordHome;
use crate::input::key::Key;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::grids::{row_act, row_click_act};
use crate::set_session::SetSession;

/// Whether an editor's row is a drum's, whose keys put its notes: never, so that its keys are a switch row's or a
/// number row's.
const IS_DRUM: bool = false;
/// The key that types the sign of a number below zero.
const MINUS_KEY: Key = Key::Character(MINUS);
/// The base a typed digit is read in.
const DECIMAL: u32 = 10;

/// A setting's own editor as it stands: the set, the setting edited, and the place its cursor is on.
#[derive(Clone, Copy)]
pub struct EditorPage<'a> {
    pub document: &'a Document,
    pub edited: &'a EditedSetting,
    pub place: StepPlace,
}

/// What a key or a press does on an editor's place: an edit, with the undo step it belongs to; a progression's chord
/// asked in the Chord dialog, opened on the list of the cursor's part; or a step asked by its place, a chord's part
/// among its choices in the list under its cell, or a number in a box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorAct {
    Edit { edit: StepRowEdit, grouping: UndoGrouping },
    Choose { home: ChordHome, opens_on: ChordList },
    Ask { place: StepPlace, dialog: Dialog },
}

/// An editor's row with its cursor on a place, its lines taking the keys and clicks a pattern's row of their kind
/// takes: a switch row's; a number row's, such as a draw's slots; a number row's never blank, whose `Bksp` puts its
/// cells' length back; a guitar's bar, a switch row's whose Space and ENTER accent a cell and whose `[` and `]` step its
/// stroke; or a progression, each line its chord part's row of a pattern's. A locked row asks no number.
struct EditorCells<'a> {
    edited: &'a EditedSetting,
    editor: &'a OwnEditor,
    held: HeldSteps,
    lock: Option<&'static str>,
    place: StepPlace,
}

impl EditorCells<'_> {
    /// The place under the cursor, held to the row.
    fn cursor(&self) -> StepPlace {
        let GridPlace { line, step } = self.place();
        StepPlace { step, line }
    }

    /// What a key's act on the row makes on the cursor's place, with the digits typed so far.
    fn edit_of(&self, act: Option<RowAct>, key: Key, typed: &str) -> Option<EditorAct> {
        let place = self.cursor();
        let plain =
            |edit: StepRowEdit| Some(EditorAct::Edit { edit, grouping: UndoGrouping::Single });
        let stepped = |by: i64| {
            let grouping = self.held.step_grouping(place.line);
            Some(EditorAct::Edit { edit: StepRowEdit::Step(place, by), grouping })
        };
        match (&self.held, act) {
            (HeldSteps::Progression(_), Some(RowAct::Choose)) => {
                let home =
                    ChordHome::Progression { edited: self.edited.clone(), chord: place.step };
                match part_kind(ChordPart::on_line(place.line)?) {
                    RowKind::Chord(opens_on) => Some(EditorAct::Choose { home, opens_on }),
                    _ => Some(EditorAct::Ask { place, dialog: self.held.choice_dialog(place)? }),
                }
            }
            (HeldSteps::Progression(_), Some(RowAct::Digit)) => {
                let digit = key.character()?.to_digit(DECIMAL)?;
                plain(StepRowEdit::Set(place, Some(i64::from(digit))))
            }
            (HeldSteps::Switches(_) | HeldSteps::Bar(_), Some(RowAct::Toggle)) => {
                plain(StepRowEdit::Flip(place))
            }
            (_, Some(RowAct::Ask)) if self.lock.is_none() => {
                let dialog = self.editor.number_dialog(&self.held, place.step)?;
                Some(EditorAct::Ask { place, dialog })
            }
            (_, Some(RowAct::Less)) => stepped(-1),
            (_, Some(RowAct::More)) => stepped(1),
            (
                HeldSteps::Numbers(_) | HeldSteps::Slots(_) | HeldSteps::Progression(_),
                Some(RowAct::Clear),
            ) => plain(StepRowEdit::Set(place, None)),
            (HeldSteps::Amounts(_), Some(RowAct::Clear)) => plain(StepRowEdit::ClearCellLength),
            _ if act == Some(RowAct::Digit) || key == MINUS_KEY => {
                let typing = (typed, key.character()?);
                let (text, number) = self.editor.typed(&self.held, place.step, typing)?;
                let edit = StepRowEdit::Set(place, number);
                Some(EditorAct::Edit { edit, grouping: UndoGrouping::Digits(text) })
            }
            _ => None,
        }
    }

    /// The kind of a pattern's row whose keys the cursor's line takes: a progression's line its chord part's row's.
    fn kind(&self) -> RowKind {
        match self.held {
            HeldSteps::Switches(_) | HeldSteps::Bar(_) => RowKind::Toggle,
            HeldSteps::Numbers(_) | HeldSteps::Slots(_) | HeldSteps::Amounts(_) => RowKind::Number,
            HeldSteps::Progression(_) => {
                ChordPart::on_line(self.cursor().line).map_or(RowKind::Number, part_kind)
            }
        }
    }
}

/// The kind of a pattern's row holding the same part of a chord, whose keys a progression's line of the part takes:
/// the degree types its digit, the accidental and the inversion step round and open their list under the cell on a
/// click, the inversion typing its digit too, and the quality, the tensions and the scale open the Chord dialog.
fn part_kind(part: ChordPart) -> RowKind {
    match part {
        ChordPart::Degree => RowKind::Number,
        _ => RowKind::of(part.pattern_row()),
    }
}

impl Grid for EditorCells<'_> {
    type Cursor = StepPlace;
    type Act = EditorAct;

    fn step_count(&self) -> usize {
        self.held.count()
    }

    fn line_count(&self) -> usize {
        self.held.line_count()
    }

    fn place(&self) -> GridPlace {
        GridPlace {
            line: self.place.line.min(self.line_count().saturating_sub(1)),
            step: self.place.step.min(self.step_count().saturating_sub(1)),
        }
    }

    fn cursor_at(&self, place: GridPlace) -> StepPlace {
        StepPlace { step: place.step, line: place.line }
    }

    /// Space and ENTER flip a switch or a cell's accent; ENTER asks a number in a box; `[` and `]` step a number, a
    /// cell's stroke or a chord's part, a digit types a number and `Bksp` blanks it; ENTER on a chord's quality,
    /// tensions or scale asks them in the Chord dialog.
    fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.edit_of(row_act(self.kind(), IS_DRUM, key), key, typed)
    }

    /// A click on a place, wherever the cursor stood, does what it does on a pattern's row of the same kind: it flips a
    /// switch or a cell's accent, and opens a chord's accidental's or inversion's choices in the list under the cell; two
    /// clicks ask a number in a box.
    fn click(&self, click: CellClick) -> Option<EditorAct> {
        self.edit_of(row_click_act(self.kind(), IS_DRUM, click), Key::Escape, "")
    }

    /// A press or a drag at a level of a gauge sets the step's number to the level (2572 A).
    fn level_act(&self, level: i64) -> Option<EditorAct> {
        Some(EditorAct::Edit { edit: self.level_edit(level)?, grouping: UndoGrouping::Single })
    }
}

impl EditorCells<'_> {
    /// The cursor's step's number set to a level of its gauge; none on a row of switches.
    fn level_edit(&self, level: i64) -> Option<StepRowEdit> {
        let HeldSteps::Numbers(_) = self.held else { return None };
        Some(StepRowEdit::Set(self.cursor(), Some(level)))
    }
}

/// A press of the pointer on a place of an editor's row: the place the cursor goes to, and what the press does there.
pub struct EditorPress {
    pub place: StepPlace,
    pub act: Option<EditorAct>,
}

impl EditorPage<'_> {
    /// The row the page edits, with the steps the setting holds; none where the set holds no such setting.
    fn cells(&self) -> Option<EditorCells<'_>> {
        let editor = self.edited.editor()?;
        let held = editor.held(&self.edited.rows, self.document.scope())?;
        Some(EditorCells {
            edited: self.edited,
            editor,
            held,
            lock: self.lock(),
            place: self.place,
        })
    }

    /// The row's steps as the setting holds them; none where the set holds no such setting.
    pub fn held(&self) -> Option<HeldSteps> {
        Some(self.cells()?.held)
    }

    /// Why the row cannot be changed, where its rows lock it; none where it can.
    pub fn lock(&self) -> Option<&'static str> {
        self.edited.editor()?.lock(&self.edited.rows, self.document.scope())
    }

    /// The place the cursor is on, held to the row.
    pub fn cursor(&self) -> StepPlace {
        self.cells().map_or(StepPlace::from_step(0), |cells| cells.cursor())
    }

    /// The place the cursor moves to; none where it stands at the row's edge that way.
    pub fn moved(&self, way: GridMove) -> Option<StepPlace> {
        self.cells()?.moved(way)
    }

    /// The cursor on each line of the row, from the top, at the step it is on.
    pub fn on_each_line(&self) -> Vec<StepPlace> {
        self.cells().map(|cells| cells.on_each_line()).unwrap_or_default()
    }

    /// What a key does on the cursor's place, with the digits typed on it so far; none for a key the place takes
    /// nothing from.
    pub fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.cells()?.act(key, typed)
    }

    /// A press of the pointer on a place, at the level of its gauge where it stands on one: the cursor put there, and
    /// what the press does there as the row's grid says. The first of two clicks on a gauge sets its level; the second
    /// asks the number, as on a row with no gauge.
    pub fn press(&self, place: StepPlace, level: Option<i64>, press: PointerPress) -> EditorPress {
        let pressed = EditorPage { place, ..*self };
        let level = level.filter(|_| press != PointerPress::DoubleClick);
        let act = pressed.cells().and_then(|cells| cells.press(press, level));
        EditorPress { place, act }
    }

    /// A drag along a gauge on the cursor's step: its number set to the level the pointer stands at.
    pub fn drag_to(&self, level: i64) -> Option<StepRowEdit> {
        self.cells()?.level_edit(level)
    }

    /// The edit that an answer to what the cursor's step asked makes; none where the answer changes nothing, and refused
    /// where it is no number.
    pub fn answered(&self, answer: &Answer) -> Result<Option<StepRowEdit>, Refused> {
        let Some(cells) = self.cells() else { return Ok(None) };
        cells.editor.answered(&cells.held, self.place, answer)
    }

    /// Insert step and Remove step on the cursor's step, where the row's count lets them; none where it does not.
    pub fn step_edit(&self, edit: fn(usize) -> StepRowEdit) -> Option<StepRowEdit> {
        let cells = self.cells()?;
        let made = edit(cells.cursor().step);
        cells.editor.counts.allows(cells.step_count(), made).then_some(made)
    }
}

impl SetSession {
    /// An edit of a setting's own editor made as one step of the set's history; refused, nothing changed, where the
    /// setting's rows refuse it.
    pub fn edit_own(&mut self, edited: &EditedSetting, edit: StepRowEdit) -> Result<(), Refused> {
        let Some(editor) = edited.editor() else { return Ok(()) };
        self.edit(|scope, _| editor.edit(&edited.rows, scope, edit))
    }
}
