// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own, as every front end holds it while it is open: the step its cursor is on
//! along the row it edits and the line of the step where a step has several, what a key or a press of the pointer does
//! there, and each edit made as one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::generators::progression::ChordPart;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_model::pages::own_editors::{
    EditedSetting, HeldSteps, OwnEditor, StepPlace, StepRowEdit,
};

use crate::chord_dialog::home::ChordHome;
use crate::input::key::Key;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::grids::{row_act, row_click_act};
use crate::pattern_page::rows::edits::{RowAct, RowKind};
use crate::set_session::SetSession;

/// Whether an editor's row is a drum's, whose keys put its notes: never, so that its keys are a switch row's or a
/// number row's.
const IS_DRUM: bool = false;
/// The base a typed digit is read in.
const DECIMAL: u32 = 10;

/// A setting's own editor as it stands: the set, the setting edited, and the place its cursor is on.
#[derive(Clone, Copy)]
pub struct EditorPage<'a> {
    pub document: &'a Document,
    pub edited: &'a EditedSetting,
    pub place: StepPlace,
}

/// What a key or a press does on an editor's place: an edit, with the digits typed on the step so far where it types
/// one; or a progression's chord asked in the Chord dialog, opened on the list of the cursor's part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorAct {
    Edit { edit: StepRowEdit, typed: Option<String> },
    Choose { home: ChordHome, opens_on: ChordList },
}

/// An editor's row with its cursor on a place, its lines taking the keys and clicks a pattern's row of their kind
/// takes: a switch row's; a number row's with Space and ENTER switching a step between blank and none; a number row's
/// never blank, whose `Bksp` puts its cells' length back; a guitar's bar, a switch row's whose Space and ENTER accent a
/// cell and whose `[` and `]` step its stroke; or a progression, each line its chord part's row of a pattern's.
struct EditorCells<'a> {
    edited: &'a EditedSetting,
    editor: &'a OwnEditor,
    held: HeldSteps,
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
        let plain = |edit: StepRowEdit| Some(EditorAct::Edit { edit, typed: None });
        match (&self.held, act) {
            (HeldSteps::Progression(_), Some(RowAct::Choose)) => {
                let home =
                    ChordHome::Progression { edited: self.edited.clone(), chord: place.step };
                let part = ChordPart::on_line(place.line)?;
                Some(EditorAct::Choose { home, opens_on: part_list(part) })
            }
            (HeldSteps::Progression(_), Some(RowAct::Digit)) => {
                let digit = key.character()?.to_digit(DECIMAL)?;
                plain(StepRowEdit::Set(place, Some(i64::from(digit))))
            }
            (HeldSteps::Switches(_) | HeldSteps::Bar(_), Some(RowAct::Toggle)) => {
                plain(StepRowEdit::Flip(place))
            }
            (HeldSteps::Numbers(_), _) if matches!(key, Key::Space | Key::Enter) => {
                plain(StepRowEdit::Flip(place))
            }
            (_, Some(RowAct::Less)) => plain(StepRowEdit::Step(place, -1)),
            (_, Some(RowAct::More)) => plain(StepRowEdit::Step(place, 1)),
            (HeldSteps::Numbers(_) | HeldSteps::Progression(_), Some(RowAct::Clear)) => {
                plain(StepRowEdit::Set(place, None))
            }
            (HeldSteps::Amounts(_), Some(RowAct::Clear)) => plain(StepRowEdit::ClearCellLength),
            (HeldSteps::Numbers(_) | HeldSteps::Amounts(_), Some(RowAct::Digit)) => {
                let digit = key.character()?;
                let number = self.held.number(place.step)?;
                let (text, number) = self.editor.typed(number, typed, digit)?;
                let edit = StepRowEdit::Set(place, Some(number));
                Some(EditorAct::Edit { edit, typed: Some(text) })
            }
            _ => None,
        }
    }

    /// The kind of a pattern's row whose keys the cursor's line takes: a progression's line its chord part's row's.
    fn kind(&self) -> RowKind {
        match self.held {
            HeldSteps::Switches(_) | HeldSteps::Bar(_) => RowKind::Toggle,
            HeldSteps::Numbers(_) | HeldSteps::Amounts(_) => RowKind::Number,
            HeldSteps::Progression(_) => {
                ChordPart::on_line(self.cursor().line).map_or(RowKind::Number, part_kind)
            }
        }
    }
}

/// The kind of a pattern's row holding the same part of a chord, whose keys a progression's line of the part takes:
/// the degree types its digit, the accidental and the inversion step round, and the quality, the tensions and the scale
/// open the Chord dialog.
fn part_kind(part: ChordPart) -> RowKind {
    let row = match part {
        ChordPart::Degree => return RowKind::Number,
        ChordPart::Accidental => PatternRowWords::ACCIDENTAL,
        ChordPart::Quality => PatternRowWords::CHORD,
        ChordPart::Tensions => PatternRowWords::TENSION,
        ChordPart::Scale => PatternRowWords::CHORD_SCALE,
        ChordPart::Inversion => PatternRowWords::INVERSION,
    };
    RowKind::of(row)
}

/// The list of the Chord dialog a progression's line opens it on: the tensions' or the scale's on their lines, the
/// qualities' on any other.
fn part_list(part: ChordPart) -> ChordList {
    match part {
        ChordPart::Tensions => ChordList::Tension,
        ChordPart::Scale => ChordList::Scale,
        _ => ChordList::Quality,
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

    /// Space and ENTER flip a switch or a cell's accent, or switch a number between blank and none; `[` and `]` step a
    /// number, a cell's stroke or a chord's part, a digit types a number and `Bksp` blanks it; ENTER on a chord's
    /// quality, tensions or scale asks them in the Chord dialog.
    fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.edit_of(row_act(self.kind(), IS_DRUM, key), key, typed)
    }

    /// A click on the place the cursor stands on flips a switch or a cell's accent, as on a pattern's switch row.
    fn click(&self, click: CellClick) -> Option<EditorAct> {
        self.edit_of(row_click_act(self.kind(), IS_DRUM, click), Key::Escape, "")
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
        Some(EditorCells { edited: self.edited, editor, held, place: self.place })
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

    /// What a key does on the cursor's place, with the digits typed on it so far; none for a key the place takes
    /// nothing from.
    pub fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.cells()?.act(key, typed)
    }

    /// A press of the pointer on a place: the cursor put there, and what the press does there. On a gauge's level, a
    /// click sets the step's number to the level (2572 A); elsewhere, what it does depends on whether the cursor
    /// already stood on the place, the secondary button doing what `Bksp` does.
    pub fn press(&self, place: StepPlace, level: Option<i64>, press: PointerPress) -> EditorPress {
        let is_on_cursor = place == self.cursor();
        let pressed = EditorPage { place, ..*self };
        let set_at = level.filter(|_| press != PointerPress::SecondaryClick);
        let act = match set_at {
            Some(level) => {
                pressed.level_edit(level).map(|edit| EditorAct::Edit { edit, typed: None })
            }
            None => pressed.cells().and_then(|cells| cells.press(press, is_on_cursor)),
        };
        EditorPress { place, act }
    }

    /// A drag along a gauge on the cursor's step: its number set to the level the pointer stands at.
    pub fn drag_to(&self, level: i64) -> Option<StepRowEdit> {
        self.level_edit(level)
    }

    /// The cursor's step's number set to a level of its gauge; none on a row of switches.
    fn level_edit(&self, level: i64) -> Option<StepRowEdit> {
        let cells = self.cells()?;
        let HeldSteps::Numbers(_) = cells.held else { return None };
        Some(StepRowEdit::Set(cells.cursor(), Some(level)))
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
