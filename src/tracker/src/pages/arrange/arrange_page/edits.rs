// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds and pastes clips on Arrange, and asks the questions that several of its edits share.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::new_clip;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::song::ClipSlot;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::NEW_PATTERN_STEPS;
use llamatron_model::schema::tables::limits::{MAX_SCALE_LENGTH, MIN_SCALE_LENGTH};
use llamatron_names::file_format::{ClipSlotSetting, Section};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, messages, named};

use super::grid_cursor::GridCursor;
use super::ArrangePage;
use crate::dialogs::{Answer, ChoiceDialog, ConfirmDialog, OpensOn, Pick};
use crate::document::patterns::BlankPattern;
use crate::document::settings::sorted_names;
use crate::document::Document;
use crate::music::patterns::{pattern_scale, scale_half_steps};
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::pages::pattern::open_clip_pattern;
use crate::widgets::panels::dialog::TitleKind;

const COPY_PATTERNS_CHOICE: usize = 1;

type PatternsCallback = dyn Fn(&mut App, bool);

pub(super) fn ask_how_patterns_copy(app: &mut App, title: &str, then: Box<PatternsCallback>) {
    let mut picks = Vec::new();
    for (place, choice) in labels::MSG_COPY_PATTERNS_CHOICES.iter().enumerate() {
        picks.push(Pick::of(choice, place == COPY_PATTERNS_CHOICE));
    }
    let dialog = ChoiceDialog::running(title, picks, 0, move |app: &mut App, copies: &bool| {
        then(app, *copies);
    });
    app.show_dialog(Box::new(dialog));
}

pub(super) fn confirm_delete(
    app: &mut App,
    question: &str,
    lines: Vec<String>,
    then: Box<dyn Fn(&mut App) -> bool>,
) {
    let dialog = ConfirmDialog::new(question, lines, OpensOn::Yes, TitleKind::Delete).then(
        Box::new(move |app: &mut App, _: &Answer| {
            then(app);
        }),
    );
    app.show_dialog(Box::new(dialog));
}

pub fn new_pattern_steps(app: &App) -> i64 {
    let bar =
        app.document.song().time_signature().bar_length() / app.document.setlist().step_size();
    if bar.denominator() == 1 {
        bar.numerator() as i64
    } else {
        NEW_PATTERN_STEPS
    }
}

pub(super) fn ask_fracture(app: &mut App) {
    let dialog = ConfirmDialog::new(
        messages::MSG_FRACTURE_TITLE,
        Vec::new(),
        OpensOn::Yes,
        TitleKind::Confirm,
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

/// What is on screen after a new pattern is made for a clip.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AfterNewPattern {
    ItsEditor,
    Arrange,
}

/// Puts a clip of a new blank pattern in a scene's cell, and gives back the pattern's name.
fn put_blank_pattern(app: &mut App, row: usize, track: &str) -> Option<String> {
    let name = app.document.new_name(Section::PATTERNS, track);
    let song = app.document.song();
    let kind = song.track(track).map_or(TrackKind::Normal, Track::kind);
    let steps = new_pattern_steps(app);
    let blank = BlankPattern {
        name: &name,
        steps,
        group: Some(track),
        kind,
        scale_length: None,
    };
    if !ArrangePage::edited(app, |document| document.add_blank_pattern(&blank)) {
        return None;
    }
    if !ArrangePage::edited(app, |document| {
        document.put_clip(row, track, &new_clip(&name))
    }) {
        return None;
    }
    if !kind.is_drum() {
        let setlist = app.document.setlist();
        let length = pattern_scale(setlist, app.document.song(), &name)
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64)
            .filter(|size| (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).contains(size));
        if let Some(length) = length {
            let pattern = name.clone();
            app.document.change_set(|setlist| {
                if let Some(held) = setlist.pattern_mut(&pattern) {
                    held.set_written(
                        file_format::PatternSetting::SCALE_LENGTH,
                        Some(Data::whole(length)),
                    );
                }
            });
        }
    }
    Some(name)
}

fn edit_blank_pattern(app: &mut App, row: usize, track: &str, crumbs: Vec<String>) {
    if let Some(name) = put_blank_pattern(app, row, track) {
        app.show_page(open_clip_pattern(&name, crumbs, track));
    }
}

impl ArrangePage {
    pub(super) fn add_blank_pattern(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let row = self.scene_index();
        let crumbs = self.crumbs(app);
        edit_blank_pattern(app, row, &track, crumbs);
    }

    pub(super) fn put_cursor_at(&mut self, row: &str) {
        self.cursor = GridCursor::from_text(row).unwrap_or(self.cursor);
    }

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

    /// Asks for the pattern of a new clip in the cell under the cursor.
    pub(super) fn add_clip(&self, app: &mut App, after: AfterNewPattern) {
        let row = self.scene_index();
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let kind = Self::kind_of_track(app, &track);
        let patterns = sorted_names(
            &app.document
                .setlist()
                .items(Section::PATTERNS)
                .iter()
                .filter(
                    |(_, item)| matches!(item, Item::Pattern(pattern) if pattern.kind() == kind),
                )
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>(),
        );
        let new_pattern_choice: Option<String> = None;
        let mut picks = vec![Pick::of(
            messages::MSG_NEW_PATTERN_CHOICE,
            new_pattern_choice,
        )];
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
                    match after {
                        AfterNewPattern::ItsEditor => {
                            edit_blank_pattern(app, row, &track, crumbs.clone());
                        }
                        AfterNewPattern::Arrange => {
                            put_blank_pattern(app, row, &track);
                        }
                    }
                    return;
                };
                let clip = new_clip(pattern);
                ArrangePage::edited(app, |document| document.put_clip(row, &track, &clip));
            },
        );
        app.show_dialog(Box::new(dialog));
    }

    /// Whether a clip's patterns are of a track's kind.
    pub(super) fn suits_track(app: &App, clip: &ClipSlot, track: &str) -> bool {
        let pattern = app.document.setlist().pattern(&clip.first_pattern_name());
        let kind = Self::kind_of_track(app, track);
        pattern.is_none_or(|pattern| pattern.kind() == kind)
    }

    pub(super) fn paste_clip(&self, app: &mut App) {
        let Some(copied) = &self.copied else { return };
        let row = self.scene_index();
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        if !Self::suits_track(app, copied, &track) {
            app.refuse(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND);
            return;
        }
        let mut clip = copied.clone();
        let grab = clip
            .stored_value(ClipSlotSetting::GRAB_TRACK)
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

    pub(super) fn delete_clip(&self, app: &mut App) {
        let row = self.scene_index();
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
