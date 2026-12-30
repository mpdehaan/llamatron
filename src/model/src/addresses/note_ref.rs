// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The address of one note of a pattern, or of one hit of a kit's: its settings as rows, read from its step and written
//! to it, the tabs they are shown on, and the chord it plays.

use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;

use crate::addresses::addressed::{FieldLabels, SettingRows, SharedRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::ClipRef;
use crate::file::constants::file_format::PatternRowWords;
use crate::fundamentals::chord_text::ChordInWords;
use crate::objects::ids::{ClipId, TrackId};
use crate::objects::pattern::chord_tones::value_text;
use crate::objects::pattern::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, numbered_slot_name, slot_rows,
};
use crate::objects::pattern::notes::{pattern_chord_scale, value, TieAfter};
use crate::objects::pattern::rows::{row_label, MIN_DEGREE, ROW_DESCRIPTIONS};
use crate::objects::pattern::step_settings::{row_setting_id, NoteContext, StepSettings};
use crate::objects::pattern::Pattern;
use crate::objects::{clip, song};
use crate::pages::page_tab::{PageColumn, PageRow, PageTab};
use crate::pages::pattern_rows::PatternRows;
use crate::pages::row_sections::RowSection;

/// The rows of a pattern's steps that a hit of a kit has a value on.
const HIT_ROWS: [&str; 3] =
    [PatternRowWords::VELOCITY, PatternRowWords::ACCENT, PatternRowWords::PROBABILITY];

/// Where a note is in its pattern: on a step, or, in a kit's pattern, on a step of one of its sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotePosition {
    Step(usize),
    Hit { sound: i64, step: usize },
}

/// A note of a pattern, by the pattern's name and where in it the note is; and the clip, and the track, that the
/// pattern's page was opened from, each where it was opened from one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteRef {
    pub pattern: String,
    pub position: NotePosition,
    pub opened_clip: Option<ClipId>,
    pub opened_track: Option<TrackId>,
}

/// Writes a value to a row of the note that starts on a step, the chord's other rows blank where it has a chord no
/// more.
fn write_step(
    pattern: &mut Pattern,
    step: usize,
    row: &str,
    value: Option<Data>,
) -> Result<(), Refused> {
    if row == PatternRowWords::TIE {
        let is_on = value.as_ref().is_some_and(Data::is_true);
        let tie = if is_on { TieAfter::Tied } else { TieAfter::NotTied };
        return tie.write(pattern, step);
    }
    if row == PatternRowWords::CHORD && value.is_none() {
        for of_chord in ROW_DESCRIPTIONS.iter().filter(|each| each.needs_chord) {
            pattern.set_value(of_chord.name, step, None)?;
        }
    }
    Ok(pattern.set_value(row, step, value)?)
}

impl NoteRef {
    /// Whether the pattern has a note there.
    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        scope.setlist().pattern(&self.pattern).is_some_and(|pattern| match self.position {
            NotePosition::Step(step) => pattern.has_sound(step),
            NotePosition::Hit { sound, step } => pattern.hits().at(sound, step).is_some(),
        })
    }

    /// The note's value on each row, none where the pattern has no note there.
    fn settings(&self, scope: ReadScope<'_>) -> Option<StepSettings> {
        let pattern = scope.setlist().pattern(&self.pattern).filter(|_| self.exists(scope))?;
        Some(match self.position {
            NotePosition::Step(step) => StepSettings::from_values(|row| match row {
                PatternRowWords::TIE => {
                    Some(Data::Bool(TieAfter::of(pattern, step) == TieAfter::Tied))
                }
                _ => value(pattern, row, step).cloned(),
            }),
            NotePosition::Hit { sound, step } => {
                let hit = pattern.hits().at(sound, step)?;
                StepSettings::from_values(|row| hit.row_value(row))
            }
        })
    }

    /// The song's Default velocity, and the keyswitch slots of the instrument that plays the note, each by its number and
    /// its name.
    fn context(&self, scope: ReadScope<'_>) -> NoteContext {
        let instrument = keyswitch_instrument(scope, &self.pattern, self.opened_track);
        let keyswitches = instrument_keyswitches(scope, instrument.as_deref());
        let choice = |slot: usize| {
            let name = numbered_slot_name(&keyswitches, slot);
            LabeledChoice::of(PlainValue::Whole(slot as i64), name)
        };
        let slots = slot_rows(scope, &self.pattern, instrument.as_deref());
        NoteContext {
            default_velocity: scope.song().get(&song::DEFAULT_VELOCITY),
            slots: slots.into_iter().map(choice).collect(),
        }
    }

    /// The pattern's rows of steps.
    fn pattern_rows<'a>(&'a self, scope: ReadScope<'a>) -> Option<PatternRows<'a>> {
        PatternRows::new(scope, (&self.pattern, self.opened_track))
    }

    /// The name of a row: the row's own, or the name and the number of the CC that a CC's row sends.
    fn row_label(&self, scope: ReadScope<'_>, row: &str) -> Option<String> {
        Some(self.pattern_rows(scope)?.label(row))
    }

    /// The parts of the note's settings, each with the rows of its settings: those the pattern's rows of steps have, and
    /// of a hit only those a hit has.
    fn sections(&self, scope: ReadScope<'_>) -> Vec<(RowSection, Vec<&'static str>)> {
        if let NotePosition::Hit { .. } = self.position {
            return vec![(RowSection::Velocity, HIT_ROWS.to_vec())];
        }
        self.pattern_rows(scope).map_or_else(Vec::new, |rows| rows.note_sections())
    }

    /// The column of the clip's track to grab from, for the part of a note that grabs; none for a pattern whose page was
    /// opened from no clip.
    fn grab_track(&self, scope: ReadScope<'_>) -> Option<PageRow> {
        let from = self.opened_clip?;
        let clip = ClipRef { scene: scope.song().scene_index(from.scene)?, track: from.track };
        Some(PageRow::Setting { rows: clip.shared(), setting: clip::GRAB_TRACK.id() })
    }

    /// The tab of a part of the note's settings: its rows in a column, a chord's tensions in one of their own beside it,
    /// and under the switch that grabs, the clip's track to grab from.
    fn tab(
        &self,
        scope: ReadScope<'_>,
        (section, rows): (RowSection, Vec<&'static str>),
    ) -> PageTab {
        let shared = self.shared();
        let settings = |rows: Vec<&'static str>| {
            let ids: Vec<SettingId> = rows.into_iter().filter_map(row_setting_id).collect();
            PageRow::settings(&shared, &ids)
        };
        let (tensions, others) = rows.into_iter().partition(|row| *row == PatternRowWords::TENSION);
        let mut first = settings(others);
        if section == RowSection::Grab {
            first.extend(self.grab_track(scope));
        }
        let mut columns = vec![PageColumn::new(section.tab().label(), first)];
        let tensions: Vec<PageRow> = settings(tensions);
        if !tensions.is_empty() {
            let heading = row_label(PatternRowWords::TENSION);
            columns.push(PageColumn::new(heading.to_string(), tensions));
        }
        PageTab { columns, ..PageTab::new(section.tab()) }
    }

    /// The tabs of the note's settings, one for each part of them.
    pub fn tabs(&self, scope: ReadScope<'_>) -> Vec<PageTab> {
        self.sections(scope).into_iter().map(|section| self.tab(scope, section)).collect()
    }

    /// The chord the note plays, in words, its scale known where every clip that plays the pattern has the same; none for
    /// a hit and for a pattern the set does not have.
    pub fn chord(&self, scope: ReadScope<'_>) -> Option<ChordInWords> {
        let NotePosition::Step(step) = self.position else { return None };
        let pattern = scope.setlist().pattern(&self.pattern)?;
        let degree = value(pattern, PatternRowWords::DEGREE, step).and_then(Data::as_i64);
        let is_in_scale = degree.is_some() && !pattern.is_drum();
        let scale = pattern_chord_scale(scope.setlist(), scope.song(), &self.pattern);
        let tensions = value(pattern, PatternRowWords::TENSION, step).and_then(Data::as_list);
        let names = tensions.unwrap_or_default().iter().filter_map(Data::as_str);
        let inversion = value(pattern, PatternRowWords::INVERSION, step).and_then(Data::as_i64);
        Some(ChordInWords {
            scale: scale.filter(|_| is_in_scale),
            degree: degree.unwrap_or(MIN_DEGREE),
            accidental: value_text(pattern, PatternRowWords::ACCIDENTAL, step),
            kind: value_text(pattern, PatternRowWords::CHORD_SCALE, step),
            symbol: value_text(pattern, PatternRowWords::CHORD, step),
            tensions: names.map(str::to_string).collect(),
            inversion: inversion.and_then(|inversion| usize::try_from(inversion).ok()),
            doubling: value_text(pattern, PatternRowWords::DOUBLE, step),
        })
    }
}

impl SettingRows for NoteRef {
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        let (note, context) = (self.settings(scope)?, self.context(scope));
        let row = StepSettings::row(setting)?;
        let mut facts = ResolvedRow::of(&row, &note, &context, &StepSettings::blank());
        facts.title = self.row_label(scope, setting.name());
        Some(facts)
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        let Some(pattern) = edited.setlist.pattern_mut(&self.pattern) else { return Ok(()) };
        match self.position {
            NotePosition::Step(step) => {
                let written =
                    |pattern: &mut Pattern| write_step(pattern, step, setting.name(), value);
                edited.heard_note = pattern.edit_heard(step, written)?.heard_note;
            }
            NotePosition::Hit { sound, step } => {
                let hit = pattern.hits().at(sound, step);
                let hit = hit.map(|hit| hit.with_row_value(setting.name(), value.as_ref()));
                pattern.set_hit(sound, step, hit)?;
            }
        }
        Ok(())
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn address(&self) -> RowsAddress {
        RowsAddress::Note(self.clone())
    }

    fn labels(&self, facts: &ResolvedRow) -> FieldLabels {
        let label = facts.title.clone().unwrap_or_default();
        FieldLabels { full: label.clone(), shown: label }
    }
}
