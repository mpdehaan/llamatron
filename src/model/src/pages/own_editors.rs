// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages a setting is edited on of its own, which ENTER or a double click on its field opens, each declared once by
//! its setting: the row of steps it edits the setting's value as, and what a person's edit of that row stores.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::kinds::whole_list::WholeListKind;
use llamatron_core::editing::plain::{AsPlain as _, PlainValue};
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_core::editing::typed::WholeRange;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, messages, named, synths};
use llamatron_synthesis::synth::oscillators::sid;

use crate::addresses::addressed::SharedRows;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::command::Command;
use crate::commands::dialog::{Answer, Check, Dialog};
use crate::commands::operation::Operation;
use crate::fields::shown_rows::shown_row;
use crate::kinds::checked::CheckedDataKind;
use crate::objects::choices::guitar_stroke::GuitarStroke;
use crate::objects::generators::accompaniment::{
    self, accents_of, bar_of, ACCENTS, BAR, CELL, MOST_BAR_CELLS,
};
use crate::objects::generators::arp::{self, MOST_OFFSET_STEPS, OFFSETS};
use crate::objects::generators::chords::{
    MAX_PROGRESSION_CHORDS, MIN_PROGRESSION_CHORDS, PROGRESSION,
};
use crate::objects::generators::progression::{
    self, progression_of, ChordPart, HeldProgression, ProgressionChord, NEW_CHORD,
};
use crate::objects::generators::ready_bars::READY_BAR;
use crate::objects::generators::ready_progressions::READY_PROGRESSION;
use crate::objects::generators::timing::{
    self, DRAG_STEPS, GLIDE_STEPS, MAX_STEP_ROW, MIN_STEP_ROW, RUSH_STEPS, SHORTEN_STEPS,
};
use crate::objects::groove::{self, CELLS, CELL_LENGTH, MAX_GROOVE_CELLS, MIN_GROOVE_CELLS};
use crate::objects::song::draw_settings::{
    slot_values_setting, HIGHEST, LOWEST, MAX_DRAW_SLOTS, MIN_DRAW_SLOTS, SLOTS,
};
use crate::pages::pattern_rows::edits::{choice_prompt, number_title};
use crate::pages::pattern_rows::PatternRows;
use crate::pages::undo_grouping::UndoGrouping;

/// How many steps a row of switches has where its setting holds none, every one off.
const NEW_SWITCH_STEPS: usize = 4;
/// A step put into a row of switches: off.
const NEW_SWITCH: bool = false;
/// A step put into a row of numbers, and the number a blank step is stepped from: none.
const NEW_NUMBER: i64 = 0;
/// The sign typed before a number below zero.
pub const MINUS: char = '-';
/// A cell put into a guitar's bar: nothing played, unaccented.
const NEW_STROKE: HeldStroke = HeldStroke { stroke: GuitarStroke::Nothing, is_accented: false };

/// The fewest and the most steps a Timing part's row holds.
const TIMING_STEP_COUNTS: StepCounts =
    StepCounts { fewest: MIN_STEP_ROW as usize, most: MAX_STEP_ROW as usize };
/// The fewest and the most steps an Arp's offsets hold: none, which leaves them out.
const OFFSET_STEP_COUNTS: StepCounts = StepCounts { fewest: 0, most: MOST_OFFSET_STEPS };
/// The fewest and the most steps the SID's arpeggio holds: none, which leaves it out.
const ARPEGGIO_STEP_COUNTS: StepCounts = StepCounts { fewest: 0, most: sid::MOST_ARPEGGIO_STEPS };
/// The fewest and the most cells a guitar's bar holds.
const BAR_CELL_COUNTS: StepCounts = StepCounts { fewest: 1, most: MOST_BAR_CELLS };
/// The fewest and the most cells a groove holds.
const GROOVE_CELL_COUNTS: StepCounts =
    StepCounts { fewest: MIN_GROOVE_CELLS as usize, most: MAX_GROOVE_CELLS as usize };
/// The fewest and the most slots a draw has.
const SLOT_COUNTS: StepCounts =
    StepCounts { fewest: MIN_DRAW_SLOTS as usize, most: MAX_DRAW_SLOTS as usize };
/// The fewest and the most chords a progression holds.
const PROGRESSION_CHORD_COUNTS: StepCounts =
    StepCounts { fewest: MIN_PROGRESSION_CHORDS as usize, most: MAX_PROGRESSION_CHORDS as usize };

/// A setting's own editor: the row its value is edited as, the row's label and the label of the steps' numbers over
/// it, the remarks above it saying what a step does, the fewest and most steps it holds, the setting saying how long its
/// cells last where they last a length of their own, and the choice of ready-made rows written over it where it offers
/// one.
pub struct OwnEditor {
    pub row: EditedRow,
    pub label: &'static str,
    pub numbers_label: &'static str,
    pub remarks: &'static [&'static str],
    pub counts: StepCounts,
    pub cell: Option<CellLengths>,
    pub ready_made: Option<ReadyMade>,
}

/// A choice of ready-made rows an editor offers: the command that asks it, and the operation writing the one chosen
/// over the row.
#[derive(Clone, Copy)]
pub struct ReadyMade {
    pub command: Command,
    pub operation: &'static Operation,
}

/// The setting saying how long a row's cells last, and the lengths Cell length steps it through, in order, each as the
/// setting's plain value.
#[derive(Clone, Copy)]
pub struct CellLengths {
    pub setting: SettingId,
    pub lengths: fn() -> Vec<PlainValue>,
}

/// What an editor edits a setting's value as: a row of switches, one a step, kept as its data, such as a Timing part's
/// steps; a row of numbers, each blank or between its kind's limits, drawn as a vertical gauge, such as an Arp's
/// offsets; a row of numbers never blank, each between its kind's limits, drawn as a line of them, such as a groove's
/// cells; a draw's slots, each blank or between the draw's own lowest and highest values, drawn as a line of them; an
/// Accompaniment's bar, a cell a stroke each accented or not, its Bar and its Accents; or a Chords generator's
/// progression, a chord a step with a line for each of its parts.
#[derive(Clone, Copy)]
pub enum EditedRow {
    Switches(&'static Setting<CheckedDataKind>),
    Gauge(&'static Setting<OptionalListKind<WholeKind>>),
    Amounts(&'static Setting<WholeListKind>),
    Slots,
    Bar,
    Progression,
}

/// The steps of an editor's row as its setting holds them: switches, each on or off; numbers, each blank or a number;
/// numbers never blank, with how long each cell is; a draw's slots; a guitar's bar; or a progression's chords.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeldSteps {
    Switches(Vec<bool>),
    Numbers(Vec<Option<i64>>),
    Amounts(HeldAmounts),
    Slots(HeldSlots),
    Bar(HeldBar),
    Progression(HeldProgression),
}

/// How long each cell of a row lasts: the value its setting stores, and the text its field shows for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellLength {
    pub value: PlainValue,
    pub shown: String,
}

/// A row of numbers never blank, such as a groove's cells: the numbers, and the length each cell lasts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldAmounts {
    pub amounts: Vec<i64>,
    pub cell: CellLength,
}

/// A draw's slots, each a number or blank, and the lowest and the highest number the draw takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldSlots {
    pub values: Vec<Option<i64>>,
    pub limits: (i64, i64),
}

/// A guitar's bar as an Accompaniment plays it: its cells' strokes, and the length each cell lasts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldBar {
    pub strokes: Vec<HeldStroke>,
    pub cell: CellLength,
}

/// A cell of a guitar's bar: the stroke played on it, and whether it is accented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldStroke {
    pub stroke: GuitarStroke,
    pub is_accented: bool,
}

/// The fewest and the most steps a row holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepCounts {
    pub fewest: usize,
    pub most: usize,
}

/// A person's edit of a row of steps, each on a step's line: a switch or a cell's accent flipped; a number set, blank by
/// none; a number stepped by an amount; a chord's part set to its choice at a place among its choices, none first; a
/// step put in before a step, or a step taken out; and of the length its cells last, made the next it may be, after the
/// last the first, or put back to what it plays left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepRowEdit {
    Flip(StepPlace),
    Set(StepPlace, Option<i64>),
    Step(StepPlace, i64),
    Choose(StepPlace, usize),
    Insert(usize),
    Remove(usize),
    NextCellLength,
    ClearCellLength,
}

/// A place on a row: its step, and the line of the step edited, from 0, where a step has several, such as a
/// progression's chord's parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepPlace {
    pub step: usize,
    pub line: usize,
}

impl StepPlace {
    /// A step's first line, the only line of a row whose steps have one.
    pub const fn from_step(step: usize) -> StepPlace {
        StepPlace { step, line: 0 }
    }
}

/// Every setting edited on a page of its own, a line each.
pub static OWN_EDITORS: [OwnEditor; 10] = [
    timing_part(
        &RUSH_STEPS,
        timing::MSG_RUSH_ROW_NAME,
        &timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_EARLY_NOTE,
    ),
    timing_part(
        &DRAG_STEPS,
        timing::MSG_DRAG_ROW_NAME,
        &timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_LATE_NOTE,
    ),
    timing_part(
        &SHORTEN_STEPS,
        timing::MSG_SHORTEN_ROW_NAME,
        &timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_SHORT_NOTE,
    ),
    timing_part(
        &GLIDE_STEPS,
        timing::MSG_GLIDE_ROW_NAME,
        &timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_GLIDES_INTO_THE_NEXT_NOTE_NOTE,
    ),
    OwnEditor {
        row: EditedRow::Gauge(&OFFSETS),
        label: arp::MSG_OFFSET_ROW_NAME,
        numbers_label: labels::MSG_STEP_NUMBER_ROW_LABEL,
        remarks: &[arp::MSG_STEPS_START_AGAIN_WITH_EACH_CHORD_AND_A_BLANK_STEP_IS_SILENT_NOTE],
        counts: OFFSET_STEP_COUNTS,
        cell: None,
        ready_made: None,
    },
    OwnEditor {
        row: EditedRow::Gauge(&sid::ARPEGGIO),
        label: synths::MSG_ARPEGGIO_LABEL,
        numbers_label: labels::MSG_STEP_NUMBER_ROW_LABEL,
        remarks: &[],
        counts: ARPEGGIO_STEP_COUNTS,
        cell: None,
        ready_made: None,
    },
    OwnEditor {
        row: EditedRow::Bar,
        label: accompaniment::MSG_STROKE_ROW_LABEL,
        numbers_label: labels::MSG_STEP_NUMBER_ROW_LABEL,
        remarks: &[accompaniment::MSG_GUITAR_BAR_NOTE],
        counts: BAR_CELL_COUNTS,
        cell: Some(CellLengths { setting: CELL.id(), lengths: accompaniment::cell_lengths }),
        ready_made: Some(ReadyMade { command: Command::ReadyMade, operation: &READY_BAR }),
    },
    OwnEditor {
        row: EditedRow::Progression,
        label: progression::MSG_DEGREE_ROW_LABEL,
        numbers_label: progression::MSG_CHORD_ROW_LABEL,
        remarks: &[progression::MSG_CHORDS_NOTE],
        counts: PROGRESSION_CHORD_COUNTS,
        cell: None,
        ready_made: Some(ReadyMade {
            command: Command::PickProgression,
            operation: &READY_PROGRESSION,
        }),
    },
    OwnEditor {
        row: EditedRow::Amounts(&CELLS),
        label: labels::MSG_AMOUNT_ROW_LABEL,
        numbers_label: labels::MSG_CELL_ROW_LABEL,
        remarks: &[messages::MSG_GROOVE_NOTE, messages::MSG_GROOVE_REPEATS_NOTE],
        counts: GROOVE_CELL_COUNTS,
        cell: Some(CellLengths { setting: CELL_LENGTH.id(), lengths: groove::cell_lengths }),
        ready_made: None,
    },
    OwnEditor {
        row: EditedRow::Slots,
        label: labels::MSG_DRAW_STRIP_VALUE_ROW,
        numbers_label: labels::MSG_DRAW_STRIP_SLOT_ROW,
        remarks: &[],
        counts: SLOT_COUNTS,
        cell: None,
        ready_made: None,
    },
];

/// A Timing part's row of steps, switched on where a note starting on the step is changed.
const fn timing_part(
    setting: &'static Setting<CheckedDataKind>,
    label: &'static str,
    remark: &'static &'static str,
) -> OwnEditor {
    OwnEditor {
        row: EditedRow::Switches(setting),
        label,
        numbers_label: labels::MSG_STEP_NUMBER_ROW_LABEL,
        remarks: std::slice::from_ref(remark),
        counts: TIMING_STEP_COUNTS,
        cell: None,
        ready_made: None,
    }
}

/// A setting edited on a page of its own, by the rows it is read and changed through, the same as another where its
/// rows' address and its setting are.
#[derive(Clone, Debug)]
pub struct EditedSetting {
    pub rows: SharedRows,
    pub setting: SettingId,
}

impl PartialEq for EditedSetting {
    fn eq(&self, other: &EditedSetting) -> bool {
        self.setting == other.setting && self.rows.address() == other.rows.address()
    }
}

impl Eq for EditedSetting {}

impl EditedSetting {
    /// The setting's editor.
    pub fn editor(&self) -> Option<&'static OwnEditor> {
        OwnEditor::of(self.setting)
    }
}

impl OwnEditor {
    /// The editor of a setting; none for a setting not edited on a page of its own.
    pub fn of(setting: SettingId) -> Option<&'static OwnEditor> {
        OWN_EDITORS.iter().find(|editor| editor.setting() == setting)
    }

    /// The setting the editor edits.
    pub fn setting(&self) -> SettingId {
        match self.row {
            EditedRow::Switches(setting) => setting.id(),
            EditedRow::Gauge(setting) => setting.id(),
            EditedRow::Amounts(setting) => setting.id(),
            EditedRow::Slots => slot_values_setting(),
            EditedRow::Bar => BAR.id(),
            EditedRow::Progression => PROGRESSION.id(),
        }
    }

    /// The row's steps as the setting of the rows holds them: switches as their data holds them, a new row's where it
    /// holds none; numbers as the setting's row holds them, none where it holds none; numbers never blank as they
    /// play, with their cells' length; a bar as its strokes, accents and cell play, the folk strum where it writes none.
    /// None where there are no such rows.
    pub fn held(&self, rows: &SharedRows, scope: ReadScope<'_>) -> Option<HeldSteps> {
        let row = rows.row(scope, self.setting())?;
        Some(match self.row {
            EditedRow::Switches(setting) => {
                HeldSteps::Switches(switches(rows.data(scope, setting).as_ref()))
            }
            EditedRow::Gauge(setting) => {
                HeldSteps::Numbers(setting.kind().value_of(&row.own).unwrap_or_default())
            }
            EditedRow::Amounts(setting) => HeldSteps::Amounts(HeldAmounts {
                amounts: setting.kind().value_of(&row.effective).unwrap_or_default(),
                cell: self.held_cell(rows, scope)?,
            }),
            EditedRow::Slots => HeldSteps::Slots(HeldSlots {
                values: SLOTS.kind().value_of(&row.effective)?,
                limits: (number_of(rows, scope, &LOWEST)?, number_of(rows, scope, &HIGHEST)?),
            }),
            EditedRow::Bar => HeldSteps::Bar(held_bar(rows, scope, self.held_cell(rows, scope)?)),
            EditedRow::Progression => {
                let chords = progression_of(|setting| rows.data(scope, setting));
                HeldSteps::Progression(HeldProgression::new(chords, scope))
            }
        })
    }

    /// The length a row's cells last after a person's edit of it: the next of its lengths after the one they last,
    /// after the last the first, the first where they last none of them; none, which the setting leaves out, where it
    /// is put back; none where the edit is no such edit or the cells last no length of their own.
    fn edited_cell(&self, held: &HeldSteps, edit: StepRowEdit) -> Option<Option<PlainValue>> {
        let (lengths, played) = ((self.cell?.lengths)(), held.cell()?);
        Some(match edit {
            StepRowEdit::NextCellLength => {
                let at = lengths.iter().position(|length| *length == played.value);
                let next = at.map_or(0, |at| (at + 1) % lengths.len());
                Some(lengths.get(next)?.clone())
            }
            StepRowEdit::ClearCellLength => None,
            _ => return None,
        })
    }

    /// How long the row's cells last as the setting saying it shows it; nothing for a row of steps, none where there
    /// are no such rows.
    fn held_cell(&self, rows: &SharedRows, scope: ReadScope<'_>) -> Option<CellLength> {
        let Some(cell) = self.cell else { return Some(CellLength::default()) };
        let row = rows.row(scope, cell.setting)?;
        Some(CellLength { shown: shown_row(&row).text.whole(), value: row.effective })
    }

    /// Why the row cannot be changed where the rows lock it, such as a factory groove's cells; none where it can.
    pub fn lock(&self, rows: &SharedRows, scope: ReadScope<'_>) -> Option<&'static str> {
        rows.row(scope, self.setting())?.locked
    }

    /// The remarks above the row saying what a step does, each naming the length the cells last where they have one.
    pub fn remarks(&self, held: &HeldSteps) -> Vec<String> {
        let cell = held.cell().map(|cell| cell.shown.clone()).unwrap_or_default();
        self.remarks
            .iter()
            .map(|remark| named(remark, &[(fill::CELL, cell.as_str().into())]))
            .collect()
    }

    /// The line under the remark saying what the cursor's step plays: a bar's cell's stroke and whether it is
    /// accented; a progression's chord in the song's scale; none for any other row.
    pub fn step_note(&self, held: &HeldSteps, step: usize) -> Option<String> {
        if let HeldSteps::Progression(held) = held {
            return Some(held.summary(step));
        }
        let HeldSteps::Bar(bar) = held else { return None };
        let held = bar.strokes.get(step)?;
        let note = if held.is_accented {
            accompaniment::MSG_GUITAR_CELL_ACCENTED_NOTE
        } else {
            accompaniment::MSG_GUITAR_CELL_NOTE
        };
        let number = step + 1;
        Some(named(
            note,
            &[(fill::NUMBER, number.into()), (fill::STROKE, held.stroke.shown_name().into())],
        ))
    }

    /// The lowest and highest number a step of a row of numbers takes; none for a row of switches, a bar or a
    /// progression.
    fn limits(&self, held: &HeldSteps) -> Option<(i64, i64)> {
        let offered = match (self.row, held) {
            (EditedRow::Gauge(setting), _) => setting.kind().offered(),
            (EditedRow::Amounts(setting), _) => setting.kind().offered(),
            (EditedRow::Slots, HeldSteps::Slots(slots)) => return Some(slots.limits),
            _ => return None,
        };
        match offered {
            KindValues::Between(lowest, highest) => Some((lowest, highest)),
            _ => None,
        }
    }

    /// The steps an edit of the row leaves; none where the row's counts or its steps do not allow it, or where the
    /// edit leaves the steps as they are.
    pub fn edited(&self, held: &HeldSteps, edit: StepRowEdit) -> Option<HeldSteps> {
        match held {
            HeldSteps::Switches(steps) => {
                let changed = |is_on: &bool| matches!(edit, StepRowEdit::Flip(_)).then_some(!is_on);
                edited_steps(steps, (self.counts, edit), NEW_SWITCH, changed)
                    .map(HeldSteps::Switches)
            }
            HeldSteps::Numbers(steps) => {
                let limits = self.limits(held)?;
                let changed = |number: &_| edited_number(*number, limits, edit);
                edited_steps(steps, (self.counts, edit), Some(NEW_NUMBER), changed)
                    .map(HeldSteps::Numbers)
            }
            HeldSteps::Slots(HeldSlots { values, limits }) => {
                // A slot put in is blank, which a draw skips, as those the count of its slots adds.
                let changed = |value: &_| edited_number(*value, *limits, edit);
                let values = edited_steps(values, (self.counts, edit), None, changed)?;
                Some(HeldSteps::Slots(HeldSlots { values, limits: *limits }))
            }
            HeldSteps::Amounts(HeldAmounts { amounts, cell }) => {
                let limits = self.limits(held)?;
                let changed = |amount: &_| edited_amount(*amount, limits, edit);
                let amounts = edited_steps(amounts, (self.counts, edit), NEW_NUMBER, changed)?;
                Some(HeldSteps::Amounts(HeldAmounts { amounts, cell: cell.clone() }))
            }
            HeldSteps::Bar(bar) => {
                let strokes = edited_strokes(&bar.strokes, self.counts, edit)?;
                Some(HeldSteps::Bar(HeldBar { strokes, cell: bar.cell.clone() }))
            }
            HeldSteps::Progression(held) => {
                let chords = edited_chords(&held.chords, self.counts, edit)?;
                Some(HeldSteps::Progression(HeldProgression { chords, scale: held.scale.clone() }))
            }
        }
    }

    /// What a digit or a minus typed on a step of a row of numbers makes, after the characters typed there before: the
    /// characters that the next one joins, and the step's number, none where it stays blank. On a row that takes
    /// numbers below zero a minus typed first makes the number, and the digits typed after it, negative; one typed
    /// after other characters turns the sign. A digit joins those before it where they still make a number the row
    /// takes, else it starts a new one, above zero whatever the step's number is, or below it after a minus.
    pub fn typed(
        &self,
        held: &HeldSteps,
        step: usize,
        (before, character): (&str, char),
    ) -> Option<(String, Option<i64>)> {
        let (lowest, highest) = self.limits(held)?;
        let number = held.number(step)?;
        let digits = before.trim_start_matches(MINUS);
        let is_below_zero = before.starts_with(MINUS);
        if character == MINUS {
            let size = number.map(i64::saturating_abs);
            let made = match is_below_zero {
                true => (digits.to_string(), size),
                false => (format!("{MINUS}{digits}"), size.map(i64::saturating_neg)),
            };
            return (lowest < NEW_NUMBER).then_some(made);
        }
        let furthest = if is_below_zero { lowest.saturating_neg() } else { highest };
        let readings = [format!("{digits}{character}"), character.to_string()];
        let (digits, typed) = readings.into_iter().find_map(|digits| {
            let typed = i64::typed(&digits).ok().filter(|typed| *typed <= furthest)?;
            Some((digits, typed))
        })?;
        Some(match is_below_zero {
            true => (format!("{MINUS}{digits}"), Some(-typed)),
            false => (digits, Some(typed)),
        })
    }

    /// The box a step's number is asked in, as a pattern's row of numbers asks its own: titled with the row's label and
    /// limits, the step's number in it, nothing where the step is blank; none for a step of a row of no numbers or past
    /// the row's end.
    pub fn number_dialog(&self, held: &HeldSteps, step: usize) -> Option<Dialog> {
        let number = held.number(step)?.map_or_else(String::new, |number| number.to_string());
        let title = number_title(self.label.trim(), self.limits(held)?);
        Some(Dialog::text_input(title, number, Check::Text(TextLimit::ONE_LINE)))
    }

    /// The edit that an answer to what a step asked makes: a part's choice by its place, or a number typed, one past
    /// the row's limits taking the nearer; none where the box is answered as it opened, and refused where the text is
    /// no number.
    pub fn answered(
        &self,
        held: &HeldSteps,
        place: StepPlace,
        answer: &Answer,
    ) -> Result<Option<StepRowEdit>, Refused> {
        match answer {
            Answer::Number(choice) => {
                let choice = usize::try_from(*choice).ok();
                Ok(choice.map(|choice| StepRowEdit::Choose(place, choice)))
            }
            Answer::Text(text) => {
                let asked = self.number_dialog(held, place.step).zip(self.limits(held));
                let Some((dialog, (lowest, highest))) = asked else { return Ok(None) };
                if dialog.is_opening_answer(answer) {
                    return Ok(None);
                }
                let number = WholeRange { lowest, highest }.whole(text)?;
                Ok(Some(StepRowEdit::Set(place, Some(number))))
            }
            _ => Ok(None),
        }
    }

    /// A person's edit of the row stored in the setting of the rows, an edit of its cells' length in the setting that
    /// says it: nothing where the edit leaves the row as it is or the rows lock it; refused, nothing changed, where the
    /// setting's check refuses the value.
    pub fn edit(
        &self,
        rows: &SharedRows,
        edited: &mut EditScope<'_>,
        edit: StepRowEdit,
    ) -> Result<(), Refused> {
        let Some(scope) = edited.read_scope() else { return Ok(()) };
        if self.lock(rows, scope).is_some() {
            return Ok(());
        }
        let Some(held) = self.held(rows, scope) else { return Ok(()) };
        if let (Some(cell), Some(length)) = (self.cell, self.edited_cell(&held, edit)) {
            return rows.write(edited, cell.setting, length.and_then(PlainValue::into_data));
        }
        match self.edited(&held, edit) {
            Some(steps) => self.write(rows, edited, steps),
            None => Ok(()),
        }
    }

    /// A row's steps stored in the setting of the rows: switches as their data; a gauge's numbers through its row,
    /// none leaving it out; numbers never blank through their row; a bar's strokes and accents as their data; a
    /// progression's chords as its six settings.
    pub fn write(
        &self,
        rows: &SharedRows,
        edited: &mut EditScope<'_>,
        steps: HeldSteps,
    ) -> Result<(), Refused> {
        match (self.row, steps) {
            (EditedRow::Switches(setting), HeldSteps::Switches(steps)) => {
                let written = Data::List(steps.into_iter().map(Data::Bool).collect());
                rows.write_data(edited, setting, Some(written))
            }
            (EditedRow::Gauge(setting), HeldSteps::Numbers(steps)) => {
                let written = (!steps.is_empty())
                    .then(|| setting.kind().to_plain(&steps).into_data())
                    .flatten();
                rows.write(edited, setting.id(), written)
            }
            (EditedRow::Amounts(setting), HeldSteps::Amounts(held)) => {
                rows.write(edited, setting.id(), Some(setting.kind().written(&held.amounts)))
            }
            (EditedRow::Slots, HeldSteps::Slots(slots)) => {
                let written = SLOTS.kind().to_plain(&slots.values).into_data();
                rows.write(edited, slot_values_setting(), written)
            }
            (EditedRow::Bar, HeldSteps::Bar(bar)) => {
                let strokes = bar.strokes.iter().map(|held| Data::text(held.stroke.word()));
                let accents = bar.strokes.iter().map(|held| Data::Bool(held.is_accented));
                rows.write_data(edited, &BAR, Some(Data::List(strokes.collect())))?;
                rows.write_data(edited, &ACCENTS, Some(Data::List(accents.collect())))
            }
            (EditedRow::Progression, HeldSteps::Progression(held)) => {
                for (setting, value) in progression::written(&held.chords) {
                    rows.write_data(edited, setting, value)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// A number that can be blank with an edit made: set or stepped within the row's limits; none for any other edit.
fn edited_number(
    number: Option<i64>,
    (lowest, highest): (i64, i64),
    edit: StepRowEdit,
) -> Option<Option<i64>> {
    let limited = |number: i64| number.clamp(lowest, highest);
    match edit {
        StepRowEdit::Set(_, set) => Some(set.map(limited)),
        StepRowEdit::Step(_, by) => {
            Some(Some(limited(number.unwrap_or(NEW_NUMBER).saturating_add(by))))
        }
        _ => None,
    }
}

/// A number never blank with an edit made: set or stepped within the row's limits; none for any other edit.
fn edited_amount(amount: i64, (lowest, highest): (i64, i64), edit: StepRowEdit) -> Option<i64> {
    let edited = match edit {
        StepRowEdit::Set(_, Some(set)) => set,
        StepRowEdit::Step(_, by) => amount.saturating_add(by),
        _ => return None,
    };
    Some(edited.clamp(lowest, highest))
}

/// The number a setting of the rows plays; none where there is no such row.
fn number_of(rows: &SharedRows, scope: ReadScope<'_>, setting: &Setting<WholeKind>) -> Option<i64> {
    setting.kind().value_of(&rows.row(scope, setting.id())?.effective)
}

/// A progression's chords with an edit made: a part of a chord, the one on the edit's line, stepped, typed, cleared
/// or set to one of its choices, a chord put in naming nothing.
fn edited_chords(
    chords: &[ProgressionChord],
    counts: StepCounts,
    edit: StepRowEdit,
) -> Option<Vec<ProgressionChord>> {
    let changed = |chord: &ProgressionChord| match edit {
        StepRowEdit::Step(place, by) => Some(chord.stepped(ChordPart::on_line(place.line)?, by)),
        StepRowEdit::Set(place, number) => Some(chord.set(ChordPart::on_line(place.line)?, number)),
        StepRowEdit::Choose(place, at) => Some(chord.chosen(ChordPart::on_line(place.line)?, at)),
        _ => None,
    };
    edited_steps(chords, (counts, edit), NEW_CHORD, changed)
}

/// A bar's strokes with an edit made: a cell's accent flipped, its stroke stepped round the strokes, a cell put in
/// playing nothing.
fn edited_strokes(
    strokes: &[HeldStroke],
    counts: StepCounts,
    edit: StepRowEdit,
) -> Option<Vec<HeldStroke>> {
    let changed = |cell: &HeldStroke| match edit {
        StepRowEdit::Flip(_) => Some(HeldStroke { is_accented: !cell.is_accented, ..*cell }),
        StepRowEdit::Step(_, by) => Some(HeldStroke { stroke: cell.stroke.cycle(by), ..*cell }),
        _ => None,
    };
    edited_steps(strokes, (counts, edit), NEW_STROKE, changed)
}

/// How long a row's cells last as the setting saying it plays; none where there is no such row.
/// An Accompaniment's bar as the rows hold it: its strokes and accents as their data writes them, the folk strum's
/// where neither is written, with how long its cells last.
fn held_bar(rows: &SharedRows, scope: ReadScope<'_>, cell: CellLength) -> HeldBar {
    let (bar, accents) = (rows.data(scope, &BAR), rows.data(scope, &ACCENTS));
    let strokes = bar_of(bar.as_ref())
        .into_iter()
        .zip(accents_of(bar.as_ref(), accents.as_ref()))
        .map(|(stroke, is_accented)| HeldStroke { stroke, is_accented })
        .collect();
    HeldBar { strokes, cell }
}

impl HeldSteps {
    /// How many steps the row holds.
    pub fn count(&self) -> usize {
        match self {
            HeldSteps::Switches(steps) => steps.len(),
            HeldSteps::Numbers(steps) => steps.len(),
            HeldSteps::Slots(slots) => slots.values.len(),
            HeldSteps::Amounts(held) => held.amounts.len(),
            HeldSteps::Bar(bar) => bar.strokes.len(),
            HeldSteps::Progression(held) => held.chords.len(),
        }
    }

    /// How many lines of each step the row edits: a progression's a line for each part of a chord, any other row's
    /// one.
    pub fn line_count(&self) -> usize {
        match self {
            HeldSteps::Progression(_) => ChordPart::ALL.len(),
            _ => 1,
        }
    }

    /// The undo step that a step of `[` or `]` on a line of the row belongs to: on a line of amounts, a row's numbers or
    /// a progression's degrees, the one of the steps made on the cell; else one of its own.
    pub fn step_grouping(&self, line: usize) -> UndoGrouping {
        match self {
            HeldSteps::Numbers(_) | HeldSteps::Slots(_) | HeldSteps::Amounts(_) => {
                UndoGrouping::Steps
            }
            HeldSteps::Progression(_) if ChordPart::on_line(line) == Some(ChordPart::Degree) => {
                UndoGrouping::Steps
            }
            HeldSteps::Progression(_) | HeldSteps::Switches(_) | HeldSteps::Bar(_) => {
                UndoGrouping::Single
            }
        }
    }

    /// How long the row's cells last; none for a row of steps.
    pub fn cell(&self) -> Option<&CellLength> {
        match self {
            HeldSteps::Bar(HeldBar { cell, .. }) | HeldSteps::Amounts(HeldAmounts { cell, .. }) => {
                Some(cell)
            }
            HeldSteps::Switches(_)
            | HeldSteps::Numbers(_)
            | HeldSteps::Slots(_)
            | HeldSteps::Progression(_) => None,
        }
    }

    /// The number of a step of a row of numbers, none for a blank step; none past the row's end, or on a row of
    /// switches or a bar.
    fn number(&self, step: usize) -> Option<Option<i64>> {
        match self {
            HeldSteps::Numbers(numbers) => numbers.get(step).copied(),
            HeldSteps::Slots(slots) => slots.values.get(step).copied(),
            HeldSteps::Amounts(held) => held.amounts.get(step).copied().map(Some),
            HeldSteps::Switches(_) | HeldSteps::Bar(_) | HeldSteps::Progression(_) => None,
        }
    }

    /// The list a chord's part on a place offers under its cell, as a pattern's row of the part offers its own: titled
    /// by the part, none first, then each of the part's choices, each as the pattern's row shows it, answered by its
    /// place and opening on the chord's own; none for a part with no such choices, a step past the chords, or another
    /// row.
    pub fn choice_dialog(&self, place: StepPlace) -> Option<Dialog> {
        let HeldSteps::Progression(held) = self else { return None };
        let (part, chord) = (ChordPart::on_line(place.line)?, held.chords.get(place.step)?);
        let choices = part.choices();
        if choices.is_empty() {
            return None;
        }
        let row = part.pattern_row();
        let values = std::iter::once(None).chain(choices.iter().map(Some));
        let shown = values.map(|value| PatternRows::value_shown(row, value)).collect();
        Some(choice_prompt(part.label(), shown, chord.choice_place(part)))
    }
}

impl StepCounts {
    /// Whether an edit changes a row of a count of steps: a step within it, a count within the row's fewest and most;
    /// an edit of its cells' length, whatever its count.
    pub fn allows(&self, count: usize, edit: StepRowEdit) -> bool {
        match edit {
            StepRowEdit::Flip(place)
            | StepRowEdit::Set(place, _)
            | StepRowEdit::Step(place, _)
            | StepRowEdit::Choose(place, _) => place.step < count,
            StepRowEdit::Insert(step) => count < self.most && step <= count,
            StepRowEdit::Remove(step) => count > self.fewest && step < count,
            StepRowEdit::NextCellLength | StepRowEdit::ClearCellLength => true,
        }
    }
}

/// A row's switches as its data holds them, each on or off; where it holds none, a new row's, every one off.
fn switches(held: Option<&Data>) -> Vec<bool> {
    let steps = held.and_then(Data::as_list).map(|steps| steps.iter().map(Data::is_true));
    steps.map_or_else(|| vec![NEW_SWITCH; NEW_SWITCH_STEPS], Iterator::collect)
}

/// A row's steps with an edit made: the kind's new step put in, a step taken out, or a step changed as the row's kind
/// changes it; none where the counts do not allow the edit, the kind makes no such change, or the steps stay as they
/// are.
fn edited_steps<T: Clone + PartialEq>(
    steps: &[T],
    (counts, edit): (StepCounts, StepRowEdit),
    new: T,
    changed: impl FnOnce(&T) -> Option<T>,
) -> Option<Vec<T>> {
    if !counts.allows(steps.len(), edit) {
        return None;
    }
    let mut edited = steps.to_vec();
    match edit {
        StepRowEdit::Insert(step) => edited.insert(step, new),
        StepRowEdit::Remove(step) => {
            edited.remove(step);
        }
        StepRowEdit::Flip(place)
        | StepRowEdit::Set(place, _)
        | StepRowEdit::Step(place, _)
        | StepRowEdit::Choose(place, _) => {
            edited[place.step] = changed(&edited[place.step])?;
        }
        StepRowEdit::NextCellLength | StepRowEdit::ClearCellLength => return None,
    }
    (edited != steps).then_some(edited)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor(setting: SettingId) -> &'static OwnEditor {
        OwnEditor::of(setting).expect("the setting has an editor")
    }

    fn switch_row(switches: &[bool]) -> HeldSteps {
        HeldSteps::Switches(switches.to_vec())
    }

    /// The steps of `[` and `]` through an amount are one undo step until the cursor leaves it; each through a choice is
    /// one of its own.
    #[test]
    fn the_steps_through_an_amount_are_one_undo_step_and_through_a_choice_one_each() {
        let cell = CellLength::default;
        let only_line = 0;
        let rows = [
            (HeldSteps::Numbers(Vec::new()), UndoGrouping::Steps),
            (
                HeldSteps::Slots(HeldSlots { values: Vec::new(), limits: (0, 0) }),
                UndoGrouping::Steps,
            ),
            (
                HeldSteps::Amounts(HeldAmounts { amounts: Vec::new(), cell: cell() }),
                UndoGrouping::Steps,
            ),
            (HeldSteps::Bar(HeldBar { strokes: Vec::new(), cell: cell() }), UndoGrouping::Single),
        ];
        for (row, grouping) in rows {
            assert_eq!(row.step_grouping(only_line), grouping, "{row:?}");
        }
        let progression =
            HeldSteps::Progression(HeldProgression { chords: Vec::new(), scale: None });
        for (line, part) in ChordPart::ALL.into_iter().enumerate() {
            let is_amount = part == ChordPart::Degree;
            let grouping = if is_amount { UndoGrouping::Steps } else { UndoGrouping::Single };
            assert_eq!(progression.step_grouping(line), grouping, "{part:?}");
        }
    }

    #[test]
    fn a_row_left_out_shows_a_new_rows_steps_every_one_off() {
        assert_eq!(switches(None), vec![false; NEW_SWITCH_STEPS]);
    }

    #[test]
    fn flipping_a_step_switches_it_alone() {
        let rush = editor(RUSH_STEPS.id());
        let new = switch_row(&[false; NEW_SWITCH_STEPS]);
        let step = 1;
        let flipped = rush.edited(&new, StepRowEdit::Flip(StepPlace::from_step(step)));
        assert_eq!(flipped, Some(switch_row(&[false, true, false, false])));
        let past_the_end = StepRowEdit::Flip(StepPlace::from_step(NEW_SWITCH_STEPS));
        assert_eq!(rush.edited(&new, past_the_end), None, "no step past the end");
        assert_eq!(
            rush.edited(&new, StepRowEdit::Set(StepPlace::from_step(step), None)),
            None,
            "a switch takes no number"
        );
    }

    #[test]
    fn a_step_put_in_is_off_and_moves_the_rest_on() {
        let rush = editor(RUSH_STEPS.id());
        let step = 0;
        let before = switch_row(&[true, false]);
        let inserted = rush.edited(&before, StepRowEdit::Insert(step));
        assert_eq!(inserted, Some(switch_row(&[false, true, false])));
        let full = switch_row(&[true; TIMING_STEP_COUNTS.most]);
        assert_eq!(rush.edited(&full, StepRowEdit::Insert(step)), None, "no more than the most");
    }

    #[test]
    fn a_step_taken_out_moves_the_rest_back_but_never_the_last() {
        let rush = editor(RUSH_STEPS.id());
        let step = 0;
        let before = switch_row(&[true, false]);
        assert_eq!(rush.edited(&before, StepRowEdit::Remove(step)), Some(switch_row(&[false])));
        let fewest = switch_row(&[true; TIMING_STEP_COUNTS.fewest]);
        let removed = rush.edited(&fewest, StepRowEdit::Remove(step));
        assert_eq!(removed, None, "never fewer than the fewest");
    }

    #[test]
    fn an_offset_is_set_and_stepped_within_its_limits() {
        let offsets = editor(OFFSETS.id());
        let (step, set, by) = (0, 3, 2);
        let before = HeldSteps::Numbers(vec![None]);
        let numbers = |steps: &[Option<i64>]| Some(HeldSteps::Numbers(steps.to_vec()));
        assert_eq!(
            offsets.edited(&before, StepRowEdit::Set(StepPlace::from_step(step), Some(set))),
            numbers(&[Some(set)])
        );
        assert_eq!(
            offsets.edited(&before, StepRowEdit::Step(StepPlace::from_step(step), by)),
            numbers(&[Some(by)])
        );
        let past = StepRowEdit::Set(StepPlace::from_step(step), Some(arp::MOST_OFFSET + 1));
        assert_eq!(offsets.edited(&before, past), numbers(&[Some(arp::MOST_OFFSET)]), "held");
    }

    #[test]
    fn offsets_take_their_last_step_out_and_put_a_first_in() {
        let offsets = editor(OFFSETS.id());
        let step = 0;
        let one = HeldSteps::Numbers(vec![Some(1)]);
        let none = Some(HeldSteps::Numbers(Vec::new()));
        assert_eq!(offsets.edited(&one, StepRowEdit::Remove(step)), none);
        let new = Some(HeldSteps::Numbers(vec![Some(NEW_NUMBER)]));
        assert_eq!(offsets.edited(&HeldSteps::Numbers(Vec::new()), StepRowEdit::Insert(step)), new);
    }

    fn bar(strokes: &[(GuitarStroke, bool)]) -> HeldSteps {
        let strokes = strokes
            .iter()
            .map(|(stroke, is_accented)| HeldStroke { stroke: *stroke, is_accented: *is_accented });
        HeldSteps::Bar(HeldBar { strokes: strokes.collect(), cell: CellLength::default() })
    }

    #[test]
    fn a_bars_stroke_steps_round_the_strokes_and_its_accent_flips() {
        let editor = editor(BAR.id());
        let step = 0;
        let before = bar(&[(GuitarStroke::Down, false)]);
        let stepped = editor.edited(&before, StepRowEdit::Step(StepPlace::from_step(step), 1));
        assert_eq!(stepped, Some(bar(&[(GuitarStroke::Up, false)])));
        let first = bar(&[(GuitarStroke::Nothing, false)]);
        let last = *GuitarStroke::ALL.last().expect("a stroke");
        assert_eq!(
            editor.edited(&first, StepRowEdit::Step(StepPlace::from_step(step), -1)),
            Some(bar(&[(last, false)]))
        );
        let flipped = editor.edited(&before, StepRowEdit::Flip(StepPlace::from_step(step)));
        assert_eq!(flipped, Some(bar(&[(GuitarStroke::Down, true)])));
        assert_eq!(
            editor.edited(&before, StepRowEdit::Set(StepPlace::from_step(step), None)),
            None,
            "no number"
        );
    }

    #[test]
    fn a_cell_put_into_a_bar_plays_nothing_and_its_last_cell_is_never_taken_out() {
        let editor = editor(BAR.id());
        let step = 0;
        let one = bar(&[(GuitarStroke::Down, true)]);
        let inserted = editor.edited(&one, StepRowEdit::Insert(step));
        assert_eq!(
            inserted,
            Some(bar(&[(GuitarStroke::Nothing, false), (GuitarStroke::Down, true)]))
        );
        assert_eq!(
            editor.edited(&one, StepRowEdit::Remove(step)),
            None,
            "a bar has a cell at least"
        );
        let full = bar(&[(GuitarStroke::Down, false); MOST_BAR_CELLS]);
        assert_eq!(editor.edited(&full, StepRowEdit::Insert(step)), None, "no more than the most");
    }

    #[test]
    fn a_bars_remark_names_its_cell_and_its_note_the_cursors_stroke() {
        let editor = editor(BAR.id());
        let cell = "1/16";
        let strokes = vec![HeldStroke { stroke: GuitarStroke::Up, is_accented: true }];
        let shown = CellLength { shown: cell.to_string(), ..CellLength::default() };
        let held = HeldSteps::Bar(HeldBar { strokes, cell: shown });
        assert!(editor.remarks(&held).concat().contains(cell));
        let note = editor.step_note(&held, 0).expect("a note");
        assert!(note.contains(GuitarStroke::Up.shown_name()), "{note}");
        assert_eq!(editor.step_note(&held, 1), None, "past the bar");
    }

    #[test]
    fn digits_typed_on_an_offset_make_one_number_while_it_fits_above_zero_without_a_minus() {
        let offsets = editor(OFFSETS.id());
        let on = |number: Option<i64>, before: &str, character: char| {
            offsets.typed(&HeldSteps::Numbers(vec![number]), 0, (before, character))
        };
        let made = |number: i64| Some((number.to_string(), Some(number)));
        let [one, two, three, nine] = ['1', '2', '3', '9'];
        let (twelve, nine_alone, three_alone) = (12, 9, 3);
        assert_eq!(on(None, "", one), made(1));
        assert_eq!(on(None, &1.to_string(), two), made(twelve));
        assert_eq!(
            on(None, &nine_alone.to_string(), nine),
            made(nine_alone),
            "99 is past the most"
        );
        assert_eq!(on(Some(-1), "", three), made(three_alone), "the number typed, not -3");
    }

    /// A draw's row of slots between the limits given, and what a character typed on a slot makes.
    fn slot_row(values: &[Option<i64>], limits: (i64, i64)) -> HeldSteps {
        HeldSteps::Slots(HeldSlots { values: values.to_vec(), limits })
    }

    #[test]
    fn a_minus_typed_first_makes_a_number_negative_and_one_typed_after_turns_its_sign() {
        let slots = editor(slot_values_setting());
        let most = 20;
        let on = |number: Option<i64>, before: &str, character: char| {
            slots.typed(&slot_row(&[number], (-most, most)), 0, (before, character))
        };
        let made = |text: &str, number: Option<i64>| Some((text.to_string(), number));
        let made_number = |number: i64| made(&number.to_string(), Some(number));
        let typed = |number: i64| number.to_string();
        let [one, two, three] = ['1', '2', '3'];
        let (seven, twelve, last_digit) = (7, 12, 3);
        assert_eq!(on(None, "", MINUS), made("-", None), "a blank slot stays blank");
        assert_eq!(on(None, "-", one), made_number(-1));
        assert_eq!(on(Some(-1), &typed(-1), two), made_number(-twelve));
        let begun_again = made_number(-last_digit);
        assert_eq!(
            on(Some(-twelve), &typed(-twelve), three),
            begun_again,
            "-123 is past the least"
        );
        assert_eq!(on(Some(seven), &typed(seven), MINUS), made_number(-seven));
        assert_eq!(on(Some(-seven), &typed(-seven), MINUS), made_number(seven));
        let typed_over = made("-", Some(-seven));
        assert_eq!(on(Some(-seven), "", MINUS), typed_over, "-12 typed over -7 makes -12");
        let turned_back = made("", Some(seven));
        assert_eq!(on(Some(-seven), "-", MINUS), turned_back, "a second minus turns it back");
        let never_below = slot_row(&[Some(seven)], (0, most));
        assert_eq!(slots.typed(&never_below, 0, ("", MINUS)), None, "no number below zero");
    }

    #[test]
    fn a_slot_put_in_is_blank_and_a_number_stays_within_the_draws_values() {
        let slots = editor(slot_values_setting());
        let (least, most, between, past) = (2, 5, 3, 9);
        let row = |values: &[Option<i64>]| slot_row(values, (least, most));
        let (one, blank, first) = (row(&[Some(between)]), row(&[None]), StepPlace::from_step(0));
        let edited = |held: &HeldSteps, edit: StepRowEdit| slots.edited(held, edit);
        assert_eq!(edited(&one, StepRowEdit::Insert(0)), Some(row(&[None, Some(between)])));
        assert_eq!(edited(&one, StepRowEdit::Remove(0)), None, "a draw has a slot at least");
        assert_eq!(edited(&one, StepRowEdit::Set(first, Some(past))), Some(row(&[Some(most)])));
        assert_eq!(edited(&one, StepRowEdit::Set(first, None)), Some(row(&[None])));
        let nearest_none = Some(row(&[Some(least)]));
        assert_eq!(edited(&blank, StepRowEdit::Step(first, 1)), nearest_none);
    }
}
