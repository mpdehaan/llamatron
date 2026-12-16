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
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};

use crate::addresses::addressed::SharedRows;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::arp::{self, MOST_OFFSET_STEPS, OFFSETS};
use crate::objects::generators::timing::{
    self, DRAG_STEPS, GLIDE_STEPS, MAX_STEP_ROW, MIN_STEP_ROW, RUSH_STEPS, SHORTEN_STEPS,
};

/// How many steps a row of switches has where its setting holds none, every one off.
const NEW_SWITCH_STEPS: usize = 4;
/// A step put into a row of switches: off.
const NEW_SWITCH: bool = false;
/// A step put into a row of numbers, and the number a blank step plays from where it is switched on or stepped: none.
const NEW_NUMBER: i64 = 0;

/// The fewest and the most steps a Timing part's row holds.
const TIMING_STEP_COUNTS: StepCounts =
    StepCounts { fewest: MIN_STEP_ROW as usize, most: MAX_STEP_ROW as usize };
/// The fewest and the most steps an Arp's offsets hold: none, which leaves them out.
const OFFSET_STEP_COUNTS: StepCounts = StepCounts { fewest: 0, most: MOST_OFFSET_STEPS };

/// A setting's own editor: the row its value is edited as, the row's label, the remark above it saying what a step
/// does, and the fewest and most steps it holds.
pub struct OwnEditor {
    pub row: EditedRow,
    pub label: &'static str,
    pub remark: &'static str,
    pub counts: StepCounts,
}

/// What an editor edits a setting's value as: a row of switches, one a step, kept as its data, such as a Timing part's
/// steps; or a row of numbers, each blank or between its kind's limits, drawn as a vertical gauge, such as an Arp's
/// offsets.
#[derive(Clone, Copy)]
pub enum EditedRow {
    Switches(&'static Setting<CheckedDataKind>),
    Gauge(&'static Setting<OptionalListKind<WholeKind>>),
}

/// The steps of an editor's row as its setting holds them: switches, each on or off; or numbers, each blank or a number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeldSteps {
    Switches(Vec<bool>),
    Numbers(Vec<Option<i64>>),
}

/// The fewest and the most steps a row holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepCounts {
    pub fewest: usize,
    pub most: usize,
}

/// A person's edit of a row of steps, each on a step: a switch flipped, or a number switched between blank and none; a
/// number set, blank by none; a number stepped by an amount; a step put in before a step, or a step taken out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepRowEdit {
    Flip(usize),
    Set(usize, Option<i64>),
    Step(usize, i64),
    Insert(usize),
    Remove(usize),
}

/// Every setting edited on a page of its own, a line each.
static OWN_EDITORS: [OwnEditor; 5] = [
    timing_part(
        &RUSH_STEPS,
        timing::MSG_RUSH_ROW_NAME,
        timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_EARLY_NOTE,
    ),
    timing_part(
        &DRAG_STEPS,
        timing::MSG_DRAG_ROW_NAME,
        timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_LATE_NOTE,
    ),
    timing_part(
        &SHORTEN_STEPS,
        timing::MSG_SHORTEN_ROW_NAME,
        timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_SHORT_NOTE,
    ),
    timing_part(
        &GLIDE_STEPS,
        timing::MSG_GLIDE_ROW_NAME,
        timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_GLIDES_INTO_THE_NEXT_NOTE_NOTE,
    ),
    OwnEditor {
        row: EditedRow::Gauge(&OFFSETS),
        label: arp::MSG_OFFSET_ROW_NAME,
        remark: arp::MSG_STEPS_START_AGAIN_WITH_EACH_CHORD_AND_A_BLANK_STEP_IS_SILENT_NOTE,
        counts: OFFSET_STEP_COUNTS,
    },
];

/// A Timing part's row of steps, switched on where a note starting on the step is changed.
const fn timing_part(
    setting: &'static Setting<CheckedDataKind>,
    label: &'static str,
    remark: &'static str,
) -> OwnEditor {
    OwnEditor { row: EditedRow::Switches(setting), label, remark, counts: TIMING_STEP_COUNTS }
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
        }
    }

    /// The row's steps as the setting of the rows holds them: switches as their data holds them, a new row's where it
    /// holds none; numbers as the setting's row holds them, none where it holds none. None where there are no such
    /// rows.
    pub fn held(&self, rows: &SharedRows, scope: ReadScope<'_>) -> Option<HeldSteps> {
        let row = rows.row(scope, self.setting())?;
        Some(match self.row {
            EditedRow::Switches(setting) => {
                HeldSteps::Switches(switches(rows.data(scope, setting).as_ref()))
            }
            EditedRow::Gauge(setting) => {
                HeldSteps::Numbers(setting.kind().value_of(&row.own).unwrap_or_default())
            }
        })
    }

    /// The lowest and highest number a step of a gauge's row takes; none for a row of switches.
    pub fn limits(&self) -> Option<(i64, i64)> {
        let EditedRow::Gauge(setting) = self.row else { return None };
        match setting.kind().offered() {
            KindValues::Between(lowest, highest) => Some((lowest, highest)),
            _ => None,
        }
    }

    /// The steps an edit of the row leaves; none where the row's counts or its steps do not allow it, or where the
    /// edit leaves the steps as they are.
    pub fn edited(&self, held: &HeldSteps, edit: StepRowEdit) -> Option<HeldSteps> {
        match held {
            HeldSteps::Switches(steps) => {
                let changed = |is_on: Option<&bool>| match (is_on, edit) {
                    (None, _) => Some(NEW_SWITCH),
                    (Some(is_on), StepRowEdit::Flip(_)) => Some(!is_on),
                    _ => None,
                };
                edited_steps(steps, self.counts, edit, changed).map(HeldSteps::Switches)
            }
            HeldSteps::Numbers(steps) => {
                let (lowest, highest) = self.limits()?;
                let held_to = |number: i64| number.clamp(lowest, highest);
                let changed = |number: Option<&Option<i64>>| match (number, edit) {
                    (None, _) => Some(Some(NEW_NUMBER)),
                    (Some(number), StepRowEdit::Flip(_)) => Some(number.xor(Some(NEW_NUMBER))),
                    (Some(_), StepRowEdit::Set(_, set)) => Some(set.map(held_to)),
                    (Some(number), StepRowEdit::Step(_, by)) => {
                        Some(Some(held_to(number.unwrap_or(NEW_NUMBER).saturating_add(by))))
                    }
                    (Some(_), StepRowEdit::Insert(_) | StepRowEdit::Remove(_)) => None,
                };
                edited_steps(steps, self.counts, edit, changed).map(HeldSteps::Numbers)
            }
        }
    }

    /// The number digits typed on a step of a gauge's row stand for, and the digits that make it: the digits typed
    /// before with one more where they still make a number the row takes, else the one digit, its sign the step's;
    /// none where neither makes one.
    pub fn typed(&self, number: Option<i64>, before: &str, digit: char) -> Option<(String, i64)> {
        let (_, highest) = self.limits()?;
        let readings = [format!("{before}{digit}"), digit.to_string()];
        let taken = |text: String| {
            let typed = text.parse::<i64>().ok().filter(|typed| (0..=highest).contains(typed))?;
            Some((text, typed))
        };
        let (text, typed) = readings.into_iter().find_map(taken)?;
        let is_below_zero = number.is_some_and(i64::is_negative);
        Some((text, if is_below_zero { -typed } else { typed }))
    }

    /// A person's edit of the row stored in the setting of the rows: nothing where the edit leaves the row as it is;
    /// refused, nothing changed, where the setting's check refuses the value.
    pub fn edit(
        &self,
        rows: &SharedRows,
        edited: &mut EditScope<'_>,
        edit: StepRowEdit,
    ) -> Result<(), Refused> {
        let Some(scope) = edited.read_scope() else { return Ok(()) };
        let Some(held) = self.held(rows, scope) else { return Ok(()) };
        match (self.row, self.edited(&held, edit)) {
            (EditedRow::Switches(setting), Some(HeldSteps::Switches(steps))) => {
                let written = Data::List(steps.into_iter().map(Data::Bool).collect());
                rows.write_data(edited, setting, Some(written))
            }
            (EditedRow::Gauge(setting), Some(HeldSteps::Numbers(steps))) => {
                let written = (!steps.is_empty())
                    .then(|| setting.kind().to_plain(&steps).into_data())
                    .flatten();
                rows.write(edited, setting.id(), written)
            }
            _ => Ok(()),
        }
    }
}

impl HeldSteps {
    /// How many steps the row holds.
    pub fn count(&self) -> usize {
        match self {
            HeldSteps::Switches(steps) => steps.len(),
            HeldSteps::Numbers(steps) => steps.len(),
        }
    }
}

impl StepCounts {
    /// Whether an edit changes a row of a count of steps: a step within it, a count within the row's fewest and most.
    pub fn allows(&self, count: usize, edit: StepRowEdit) -> bool {
        match edit {
            StepRowEdit::Flip(step) | StepRowEdit::Set(step, _) | StepRowEdit::Step(step, _) => {
                step < count
            }
            StepRowEdit::Insert(step) => count < self.most && step <= count,
            StepRowEdit::Remove(step) => count > self.fewest && step < count,
        }
    }
}

/// A row's switches as its data holds them, each on or off; where it holds none, a new row's, every one off.
fn switches(held: Option<&Data>) -> Vec<bool> {
    let steps = held.and_then(Data::as_list).map(|steps| steps.iter().map(Data::is_true));
    steps.map_or_else(|| vec![NEW_SWITCH; NEW_SWITCH_STEPS], Iterator::collect)
}

/// A row's steps with an edit made: a new step put in, a step taken out, or a step changed as the row's kind changes
/// it, the kind giving a new step for none; none where the counts do not allow the edit, the kind makes no such change,
/// or the steps stay as they are.
fn edited_steps<T: Clone + PartialEq>(
    steps: &[T],
    counts: StepCounts,
    edit: StepRowEdit,
    changed: impl FnOnce(Option<&T>) -> Option<T>,
) -> Option<Vec<T>> {
    if !counts.allows(steps.len(), edit) {
        return None;
    }
    let mut edited = steps.to_vec();
    match edit {
        StepRowEdit::Insert(step) => edited.insert(step, changed(None)?),
        StepRowEdit::Remove(step) => {
            edited.remove(step);
        }
        StepRowEdit::Flip(step) | StepRowEdit::Set(step, _) | StepRowEdit::Step(step, _) => {
            edited[step] = changed(Some(&edited[step]))?;
        }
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

    #[test]
    fn a_row_left_out_shows_a_new_rows_steps_every_one_off() {
        assert_eq!(switches(None), vec![false; NEW_SWITCH_STEPS]);
    }

    #[test]
    fn flipping_a_step_switches_it_alone() {
        let rush = editor(RUSH_STEPS.id());
        let new = switch_row(&[false; NEW_SWITCH_STEPS]);
        let step = 1;
        let flipped = rush.edited(&new, StepRowEdit::Flip(step));
        assert_eq!(flipped, Some(switch_row(&[false, true, false, false])));
        let past_the_end = StepRowEdit::Flip(NEW_SWITCH_STEPS);
        assert_eq!(rush.edited(&new, past_the_end), None, "no step past the end");
        assert_eq!(
            rush.edited(&new, StepRowEdit::Set(step, None)),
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
    fn an_offset_is_set_stepped_and_switched_silent_within_its_limits() {
        let offsets = editor(OFFSETS.id());
        let (step, set, by) = (0, 3, 2);
        let before = HeldSteps::Numbers(vec![None]);
        let numbers = |steps: &[Option<i64>]| Some(HeldSteps::Numbers(steps.to_vec()));
        assert_eq!(
            offsets.edited(&before, StepRowEdit::Set(step, Some(set))),
            numbers(&[Some(set)])
        );
        assert_eq!(offsets.edited(&before, StepRowEdit::Step(step, by)), numbers(&[Some(by)]));
        assert_eq!(offsets.edited(&before, StepRowEdit::Flip(step)), numbers(&[Some(NEW_NUMBER)]));
        let past = StepRowEdit::Set(step, Some(arp::MOST_OFFSET + 1));
        assert_eq!(offsets.edited(&before, past), numbers(&[Some(arp::MOST_OFFSET)]), "held");
        let silent = HeldSteps::Numbers(vec![Some(set)]);
        assert_eq!(offsets.edited(&silent, StepRowEdit::Flip(step)), numbers(&[None]));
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

    #[test]
    fn digits_typed_on_an_offset_make_one_number_while_it_fits_keeping_its_sign() {
        let offsets = editor(OFFSETS.id());
        let typed = |text: &str| Some((text.to_string(), text.parse::<i64>().expect("a number")));
        let (one, twelve, nine, three) = ("1", "12", "9", "3");
        let last = |text: &str| text.chars().last().expect("a digit");
        let below_zero = Some(-1);
        assert_eq!(offsets.typed(None, "", last(one)), typed(one));
        assert_eq!(offsets.typed(None, one, last(twelve)), typed(twelve));
        assert_eq!(offsets.typed(None, nine, last(nine)), typed(nine), "99 is past the most");
        let negative = offsets.typed(below_zero, "", last(three)).map(|(_, number)| number);
        assert_eq!(negative, typed(three).map(|(_, number)| -number), "the step's sign stays");
    }
}
