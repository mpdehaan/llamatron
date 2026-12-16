// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages a setting is edited on of its own, which ENTER or a double click on its field opens, each declared once by
//! its setting: the row it edits the setting's value as, and what a person's edit of that row stores.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};

use crate::addresses::addressed::SharedRows;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::timing::{
    self, DRAG_STEPS, GLIDE_STEPS, MAX_STEP_ROW, MIN_STEP_ROW, RUSH_STEPS, SHORTEN_STEPS,
};

/// How many steps a row of switches has where its setting holds none, every one off.
const NEW_SWITCH_STEPS: usize = 4;
/// A step put into a row of switches: off.
const NEW_SWITCH: bool = false;

/// The fewest and the most steps a Timing part's row holds.
const TIMING_STEP_COUNTS: StepCounts =
    StepCounts { fewest: MIN_STEP_ROW as usize, most: MAX_STEP_ROW as usize };

/// A setting's own editor: the setting, kept as its data, and the row its value is edited as.
pub struct OwnEditor {
    pub setting: &'static Setting<CheckedDataKind>,
    pub row: EditedRow,
}

/// What an editor edits a setting's value as: a row of switches, one a step, such as a Timing part's steps.
pub enum EditedRow {
    Switches(SwitchRow),
}

/// The fewest and the most steps a row holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepCounts {
    pub fewest: usize,
    pub most: usize,
}

/// A row of switches, one a step: its label, the remark above it saying what a step switched on does, and the fewest
/// and most steps it holds.
pub struct SwitchRow {
    pub label: &'static str,
    pub remark: &'static str,
    pub counts: StepCounts,
}

/// A person's edit of a row of steps: a step's switch flipped, a step put in before a step, or a step taken out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepRowEdit {
    Flip(usize),
    Insert(usize),
    Remove(usize),
}

/// Every setting edited on a page of its own, a line each.
static OWN_EDITORS: [OwnEditor; 4] = [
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
];

/// A Timing part's row of steps, switched on where a note starting on the step is changed.
const fn timing_part(
    setting: &'static Setting<CheckedDataKind>,
    label: &'static str,
    remark: &'static str,
) -> OwnEditor {
    OwnEditor {
        setting,
        row: EditedRow::Switches(SwitchRow { label, remark, counts: TIMING_STEP_COUNTS }),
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
        OWN_EDITORS.iter().find(|editor| editor.setting.id() == setting)
    }

    /// What the setting of the rows holds, none where it holds nothing; none at all where there are no such rows.
    pub fn held(&self, rows: &SharedRows, scope: ReadScope<'_>) -> Option<Option<Data>> {
        rows.row(scope, self.setting.id())?;
        Some(rows.data(scope, self.setting))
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
        let EditedRow::Switches(row) = &self.row;
        match row.edited(held.as_ref(), edit) {
            Some(value) => rows.write_data(edited, self.setting, Some(value)),
            None => Ok(()),
        }
    }
}

impl SwitchRow {
    /// The row's switches as a setting holds them, each on or off; where it holds none, a new row's, every one off.
    pub fn switches(&self, held: Option<&Data>) -> Vec<bool> {
        let steps = held.and_then(Data::as_list);
        steps.map_or_else(
            || vec![false; NEW_SWITCH_STEPS],
            |steps| steps.iter().map(Data::is_true).collect(),
        )
    }

    /// Whether an edit changes a row of a count of steps: a step within it, a count within the row's fewest and most.
    pub fn allows(&self, count: usize, edit: StepRowEdit) -> bool {
        match edit {
            StepRowEdit::Flip(step) => step < count,
            StepRowEdit::Insert(step) => count < self.counts.most && step <= count,
            StepRowEdit::Remove(step) => count > self.counts.fewest && step < count,
        }
    }

    /// What an edit of the row stores; none where the row does not allow it.
    pub fn edited(&self, held: Option<&Data>, edit: StepRowEdit) -> Option<Data> {
        let mut switches = self.switches(held);
        if !self.allows(switches.len(), edit) {
            return None;
        }
        match edit {
            StepRowEdit::Flip(step) => switches[step] = !switches[step],
            StepRowEdit::Insert(step) => switches.insert(step, NEW_SWITCH),
            StepRowEdit::Remove(step) => {
                switches.remove(step);
            }
        }
        Some(Data::List(switches.into_iter().map(Data::Bool).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> &'static SwitchRow {
        let EditedRow::Switches(row) =
            &OwnEditor::of(RUSH_STEPS.id()).expect("Rush steps has an editor").row;
        row
    }

    fn held(switches: &[bool]) -> Data {
        Data::List(switches.iter().copied().map(Data::Bool).collect())
    }

    #[test]
    fn a_row_left_out_shows_a_new_rows_steps_every_one_off() {
        assert_eq!(row().switches(None), vec![false; NEW_SWITCH_STEPS]);
    }

    #[test]
    fn flipping_a_step_switches_it_alone() {
        let step = 1;
        let flipped = row().edited(None, StepRowEdit::Flip(step));
        assert_eq!(flipped, Some(held(&[false, true, false, false])));
        assert_eq!(
            row().edited(None, StepRowEdit::Flip(NEW_SWITCH_STEPS)),
            None,
            "no step past the end"
        );
    }

    #[test]
    fn a_step_put_in_is_off_and_moves_the_rest_on() {
        let before = held(&[true, false]);
        let step = 0;
        assert_eq!(
            row().edited(Some(&before), StepRowEdit::Insert(step)),
            Some(held(&[false, true, false]))
        );
        let full = held(&[true; TIMING_STEP_COUNTS.most]);
        assert_eq!(
            row().edited(Some(&full), StepRowEdit::Insert(step)),
            None,
            "no more than the most"
        );
    }

    #[test]
    fn a_step_taken_out_moves_the_rest_back_but_never_the_last() {
        let before = held(&[true, false]);
        let step = 0;
        assert_eq!(row().edited(Some(&before), StepRowEdit::Remove(step)), Some(held(&[false])));
        let fewest = held(&[true; TIMING_STEP_COUNTS.fewest]);
        assert_eq!(
            row().edited(Some(&fewest), StepRowEdit::Remove(step)),
            None,
            "never fewer than the fewest"
        );
    }
}
