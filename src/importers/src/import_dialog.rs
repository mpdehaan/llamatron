// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Import MIDI dialog's object, as the text UI's dialog asked: the import's choices, what the file holds above
//! them, what the choices make below them, and the imported song added to the set and made current once answered.

use std::fmt;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::pending_rows::{PendingField, PendingPart};
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, Status};
use llamatron_model::commands::pending_object::{
    AnswerTitles, DialogRemarks, PartRows, PendingObject, Remark, RemarkWeight,
};
use llamatron_model::fields::field_edits::{object_row, store_value};
use llamatron_model::objects::naming::unique_name;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::page::Caption;
use llamatron_model::pages::page_tab::PageTab;
use llamatron_strings::named;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::text::{fill, importing};

use crate::constants::CHOICES_PART;
use crate::import::{ImportResult, MidiImport};
use crate::import_choices::{ImportChoices, LONGEST_PATTERN};
use crate::writing::{add_imported, default_scale_name};

/// The most keys the found line names; past them it names the first and counts the rest.
const MAX_NAMED_KEYS: usize = 2;
/// The import's one part, its choices.
const CHOICES: PendingPart = PendingPart { kind: CHOICES_PART, place: 0 };
/// What the found line shows of a file of no time signature.
const NO_TIME_SIGNATURE: &str = "None";

/// A MIDI file's import as the dialog asks it: the file read, the choices made so far, and what they make of the set.
#[derive(Clone)]
pub struct ImportDialog {
    import: Arc<MidiImport>,
    choices: ImportChoices,
    imported: Arc<ImportResult>,
}

impl ImportDialog {
    /// The dialog on a file read, its song named as given, made unique among the set's songs.
    pub fn new(import: MidiImport, song_name: &str, setlist: &Setlist) -> ImportDialog {
        let name = unique_name(song_name, &setlist.song_names());
        let choices = import.choices(&name);
        let imported = Arc::new(import.imported(setlist, &choices));
        ImportDialog { import: Arc::new(import), choices, imported }
    }

    /// What the file holds: its tracks, bars, time signature, tempo and keys.
    fn found_text(&self) -> String {
        let found = self.import.found();
        let mut names: Vec<String> = Vec::new();
        for key in &found.keys {
            let name = default_scale_name(key);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let keys = match names.first() {
            Some(first) if names.len() > MAX_NAMED_KEYS => named(
                importing::MSG_IMPORT_MORE_KEYS,
                &[(fill::FIRST, first.as_str().into()), (fill::COUNT, (names.len() - 1).into())],
            ),
            _ => names.join(importing::MSG_IMPORT_KEYS_JOIN),
        };
        let signature = found.time_signature.unwrap_or_else(|| NO_TIME_SIGNATURE.to_string());
        named(
            importing::MSG_IMPORT_FOUND,
            &[
                (fill::TRACKS, found.tracks.into()),
                (fill::BARS, found.bars.into()),
                (fill::TIME_SIGNATURE, signature.as_str().into()),
                (fill::TEMPO, found.tempo.as_written().as_str().into()),
                (fill::KEYS, keys.as_str().into()),
            ],
        )
    }

    /// What the choices make: tracks, patterns, those longer than the longest pattern, and scenes.
    fn makes_text(&self) -> String {
        let imported = &self.imported;
        if imported.long_patterns != 0 {
            return named(
                importing::MSG_IMPORT_MAKES_LONG,
                &[
                    (fill::TRACKS, imported.tracks.into()),
                    (fill::PATTERNS, imported.patterns.into()),
                    (fill::LONG, imported.long_patterns.into()),
                    (fill::LONGEST, self.choices.get(&LONGEST_PATTERN).into()),
                    (fill::SCENES, imported.scenes.into()),
                ],
            );
        }
        named(
            importing::MSG_IMPORT_MAKES,
            &[
                (fill::TRACKS, imported.tracks.into()),
                (fill::PATTERNS, imported.patterns.into()),
                (fill::SCENES, imported.scenes.into()),
            ],
        )
    }

    /// The notice of the song imported: what it holds, then its warnings, each after a blank line.
    fn imported_lines(&self) -> Vec<String> {
        let warnings = &self.imported.warnings;
        let mut lines = vec![self.imported_text(importing::MSG_IMPORTED_SONG)];
        if !warnings.is_empty() {
            lines.push(importing::MSG_IMPORTED_WARNINGS.to_string());
        }
        for warning in warnings {
            lines.extend([String::new(), warning.clone()]);
        }
        lines
    }

    /// A text naming the song imported and counting its tracks, patterns and scenes.
    fn imported_text(&self, text: &str) -> String {
        let imported = &self.imported;
        named(
            text,
            &[
                (fill::NAME, imported.song.name.as_str().into()),
                (fill::TRACKS, imported.tracks.into()),
                (fill::PATTERNS, imported.patterns.into()),
                (fill::SCENES, imported.scenes.into()),
            ],
        )
    }
}

impl fmt::Debug for ImportDialog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct(std::any::type_name::<Self>()).finish_non_exhaustive()
    }
}

impl PendingObject for ImportDialog {
    fn caption(&self, _scope: ReadScope<'_>) -> Caption {
        Caption::from_text(importing::MSG_IMPORT_TITLE)
    }

    fn answer_titles(&self) -> AnswerTitles {
        AnswerTitles { accept: importing::MSG_IMPORT_BUTTON, refuse: ActionTitle::CANCEL }
    }

    fn tabs(&self, rows_of: PartRows<'_>, _scope: ReadScope<'_>) -> Vec<PageTab> {
        PageTab::all_placed::<ImportChoices, ()>(&rows_of(CHOICES))
    }

    fn row(&self, field: PendingField, _scope: ReadScope<'_>) -> Option<ResolvedRow> {
        object_row(&self.choices, &(), field.setting)
    }

    /// The choice stored, and what the choices now make worked out again.
    fn write(
        &mut self,
        field: PendingField,
        value: Option<&Data>,
        scope: ReadScope<'_>,
    ) -> Result<(), Refused> {
        store_value(&mut self.choices, &(), field.setting, value)?;
        self.imported = Arc::new(self.import.imported(scope.setlist(), &self.choices));
        Ok(())
    }

    /// Above, what the file holds; below, what the choices make, how many of its patterns the set has already, and the
    /// import's warnings.
    /// The found line, the shared count and the warnings are details, drawn dim, as the text UI drew them.
    fn remarks(&self) -> DialogRemarks {
        let imported = &self.imported;
        let detail = |text: String| Remark::new(text, RemarkWeight::Detail);
        let mut below = vec![Remark::new(self.makes_text(), RemarkWeight::Main)];
        if imported.song.shared != 0 {
            let shared = [(fill::COUNT, imported.song.shared.into())];
            below.push(detail(named(importing::MSG_IMPORT_SHARED, &shared)));
        }
        below.extend(imported.warnings.iter().cloned().map(detail));
        DialogRemarks { above: vec![detail(self.found_text())], below }
    }

    /// The imported song added to the set and made current, Arrange shown, the status and a notice saying what it made.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused> {
        let imported = &self.imported;
        *edited.setlist = add_imported(edited.setlist, &imported.song)?;
        edited.song = imported.song.name.clone();
        Ok(Outcome {
            focus_after: Some(FocusAfter::Arrange),
            status: Some(Status::Told(self.imported_text(importing::MSG_IMPORTED))),
            ..Outcome::with_notice(importing::MSG_IMPORTED_TITLE, self.imported_lines())
        })
    }

    fn clone_box(&self) -> Box<dyn PendingObject> {
        Box::new(self.clone())
    }
}
