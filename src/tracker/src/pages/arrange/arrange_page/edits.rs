// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's edits of the current song's clips: adding, pasting and deleting one, a blank pattern made for an empty
//! cell, and the questions every edit of the page asks. A scene's edits are in `scene_edits.rs` and a track's in
//! `track_edits.rs`.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::new_clip;
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::defaults::NEW_PATTERN_STEPS;
use llamatron_model::schema::tables::file_format::{ClipSlotSetting, Section};
use llamatron_model::schema::tables::limits::{MAX_SCALE_LENGTH, MIN_SCALE_LENGTH};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, messages, named};

use super::ArrangePage;
use crate::dialogs::{Answer, ChoiceDialog, ConfirmDialog, OpensOn, Pick};
use crate::document::patterns::BlankPattern;
use crate::document::settings::sorted_names;
use crate::document::Document;
use crate::music::patterns::{pattern_scale, scale_half_steps};
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::pages::pattern::open_clip_pattern;
use crate::widgets::panels::dialog::Asks;

/// The colon between a scene and a column in a cursor row cursor_row writes.
const CURSOR_ROW_SEPARATOR: char = ':';

/// What the picker of how a copy's patterns go answers: sharing them, or copies of them.
const OWN_PATTERNS: usize = 1;

/// Where Arrange's cursor goes once a dialog has answered: a scene's place, or the row of track names, and a column.
pub(super) fn cursor_row(row: i64, column: usize) -> String {
    format!("{row}:{column}")
}

/// What takes whether a copy gets copies of its patterns.
type PatternsChosen = dyn Fn(&mut App, bool);

/// Ask whether a copy shares the patterns its clips play or gets copies of them, and hand on whether it gets copies.
pub(super) fn ask_how_patterns_copy(app: &mut App, title: &str, then: Box<PatternsChosen>) {
    let mut picks = Vec::new();
    for (place, choice) in labels::MSG_COPY_PATTERNS_CHOICES.iter().enumerate() {
        picks.push(Pick::of(choice, place == OWN_PATTERNS));
    }
    let dialog = ChoiceDialog::running(title, picks, 0, move |app: &mut App, copies: &bool| {
        then(app, *copies);
    });
    app.show_dialog(Box::new(dialog));
}

/// Ask whether to delete something, the question as the title in red and what else goes with it under it, and delete it on
/// YES alone.
pub(super) fn confirm_delete(
    app: &mut App,
    question: &str,
    lines: Vec<String>,
    then: Box<dyn Fn(&mut App) -> bool>,
) {
    let dialog = ConfirmDialog::new(question, lines, OpensOn::Yes, Asks::ToDelete).then(Box::new(
        move |app: &mut App, _: &Answer| {
            then(app);
        },
    ));
    app.show_dialog(Box::new(dialog));
}

/// Make a blank pattern named after a track, a drum pattern on a drum track, put a clip of it in a scene's empty cell, and
/// open it in the pattern editor with Arrange's crumbs before its own.
/// How many steps a new blank pattern has: a bar of the song at the set's step size, or 16 where a bar is no whole number
/// of steps.
pub fn new_pattern_steps(app: &App) -> i64 {
    let bar = app.document.song().get_time_signature().bar_length()
        / app.document.get_setlist().get_step_size();
    if bar.denominator() == 1 {
        bar.numerator() as i64
    } else {
        NEW_PATTERN_STEPS
    }
}

/// Ask before fracturing the song, giving each clip that shares a pattern a copy of its own, and say how many were made.
pub(super) fn ask_fracture(app: &mut App) {
    let dialog = ConfirmDialog::new(
        messages::MSG_FRACTURE_TITLE,
        Vec::new(),
        OpensOn::Yes,
        Asks::ToConfirm,
    )
    .then(Box::new(|app: &mut App, _: &Answer| {
        match app.document.fracture() {
            Ok(copies) if copies.is_empty() => app.say(messages::MSG_NOTHING_TO_FRACTURE),
            Ok(copies) => app.say(&named(
                messages::MSG_FRACTURED,
                &[(fill::COUNT, copies.len().into())],
            )),
            Err(problem) => app.refuse(&problem),
        }
    }));
    app.show_dialog(Box::new(dialog));
}

fn blank_pattern(app: &mut App, row: usize, track: &str, crumbs: Vec<String>) {
    let name = app.document.new_name(Section::PATTERNS, track);
    let song = app.document.song();
    let drum = song.get_track(track).is_some_and(|held| held.is_drum());
    let steps = new_pattern_steps(app);
    let blank = BlankPattern {
        name: &name,
        steps,
        group: Some(track),
        drum,
        scale_length: None,
    };
    if !ArrangePage::edited(app, |document| document.add_blank_pattern(&blank)) {
        return;
    }
    if !ArrangePage::edited(app, |document| {
        document.put_clip(row, track, &new_clip(&name))
    }) {
        return;
    }
    if !drum {
        // The pattern is written for a scale as large as the one its clip plays under.
        let setlist = app.document.get_setlist();
        let length = pattern_scale(setlist, app.document.song(), &name)
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64)
            .filter(|size| (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).contains(size));
        if let Some(length) = length {
            let pattern = name.clone();
            app.document.change_set(|setlist| {
                if let Some(held) = setlist.get_pattern_mut(&pattern) {
                    held.set_written(
                        file_format::PatternSetting::SCALE_LENGTH,
                        Some(Data::whole(length)),
                    );
                }
            });
        }
    }
    app.show_page(open_clip_pattern(&name, crumbs, track));
}

impl ArrangePage {
    /// A blank pattern in the cursor's cell, made and opened.
    pub(super) fn blank_pattern_here(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let row = self.row.max(0) as usize;
        let crumbs = self.crumbs(app);
        blank_pattern(app, row, &track, crumbs);
    }

    /// Put the cursor where a dialog's answer said, as cursor_row wrote it.
    pub(super) fn put_cursor_at(&mut self, row: &str) {
        let Some((scene, column)) = row.split_once(CURSOR_ROW_SEPARATOR) else {
            return;
        };
        if let (Ok(scene), Ok(column)) = (scene.parse(), column.parse()) {
            self.row = scene;
            self.column = column;
        }
    }

    /// Make an edit of the set, refusing with why where it could not be made, and say whether it was made.
    pub(super) fn edited(
        app: &mut App,
        edit: impl FnOnce(&mut Document) -> Result<(), String>,
    ) -> bool {
        match edit(&mut app.document) {
            Ok(()) => true,
            Err(problem) => {
                app.refuse(&problem);
                false
            }
        }
    }

    /// Ask what the empty cell's clip plays: a new blank pattern first, or one of the set's patterns.
    pub(super) fn add_clip(&self, app: &mut App) {
        let row = self.row.max(0) as usize;
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        // A clip holds only a pattern of its track's kind.
        let drum = Self::is_drum_track(app, &track);
        let patterns = sorted_names(
            &app.document
                .get_setlist()
                .items(Section::PATTERNS)
                .iter()
                .filter(
                    |(_, item)| matches!(item, Item::Pattern(pattern) if pattern.is_drum() == drum),
                )
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>(),
        );
        let a_new_pattern: Option<String> = None;
        let mut picks = vec![Pick::of(messages::MSG_NEW_PATTERN_CHOICE, a_new_pattern)];
        for pattern in &patterns {
            picks.push(Pick::of(pattern, Some(pattern.clone())));
        }
        let crumbs = self.crumbs(app);
        let first = 0;
        let dialog = ChoiceDialog::running(
            messages::MSG_PATTERN_FOR_CLIP_TITLE,
            picks,
            first,
            move |app: &mut App, pattern: &Option<String>| {
                let Some(pattern) = pattern else {
                    blank_pattern(app, row, &track, crumbs.clone());
                    return;
                };
                let clip = new_clip(pattern);
                ArrangePage::edited(app, |document| document.put_clip(row, &track, &clip));
            },
        );
        app.show_dialog(Box::new(dialog));
    }

    /// Put the clip copied with C on the cursor's cell; one that would grab from its own track or round in a circle keeps
    /// its own notes, and says so.
    pub(super) fn paste_clip(&self, app: &mut App) {
        let Some(copied) = &self.copied else { return };
        let row = self.row.max(0) as usize;
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let copied_drum = app
            .document
            .get_setlist()
            .get_pattern(&copied.first_pattern_name());
        let fits = match copied_drum {
            Some(pattern) => pattern.is_drum() == Self::is_drum_track(app, &track),
            None => true,
        };
        if !fits {
            app.refuse(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND);
            return;
        }
        let mut clip = copied.clone();
        let grab = clip
            .get_written(ClipSlotSetting::GRAB_TRACK)
            .and_then(Data::as_str)
            .map(str::to_string);
        let dropped =
            grab.filter(|other| *other == track || Self::grab_circles(app, row, &track, other));
        if dropped.is_some() {
            clip.set_written(ClipSlotSetting::GRAB_TRACK, None);
        }
        if Self::edited(app, |document| {
            document.put_clip(row, &track, &clip.to_data())
        }) {
            if let Some(other) = dropped {
                app.say(&named(
                    messages::MSG_PASTED_WITHOUT_GRAB,
                    &[(fill::TRACK, other.as_str().into())],
                ));
            }
        }
    }

    /// Delete the cursor's clip after asking.
    pub(super) fn delete_clip(&self, app: &mut App) {
        let row = self.row.max(0) as usize;
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let question = named(
            messages::MSG_DELETE_CLIP_QUESTION,
            &[(fill::TRACK, track.as_str().into())],
        );
        confirm_delete(
            app,
            &question,
            Vec::new(),
            Box::new(move |app: &mut App| {
                ArrangePage::edited(app, |document| document.remove_clip(row, &track))
            }),
        );
    }
}
