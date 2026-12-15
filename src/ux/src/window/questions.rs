// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions an edit asks before it is made, in a picker or a confirmation over the glass, and what each answer
//! goes on to do: the row chosen, or YES with the text typed in the box.

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::addresses::sound_resets::SoundReset;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::munge_table::{MungeAnswer, NumberQuestion};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{DIRECTION, SCALE_LENGTH, STEP_SIZE, TIME_SIGNATURE};
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::document::arrangement::CopiedPatterns;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_session::document::whole_pattern::scale_lengths;
use llamatron_session::pattern_page::rows::edits::RowQuestion;
use llamatron_strings::text::labels::{PageName, MSG_NEW_SET_BUTTON};
use llamatron_strings::text::window::ActionTitle;

use crate::window::arrange_edits::UiAfterPattern;
use crate::window::page_lists::UiAddedPattern;
use crate::window::UiWindow;

/// A question an edit asks, with what it acts on: how a copy of a scene or a track pasted copies its patterns, whether a track
/// added among the drums is a drum or a kit (and its place), a new clip's pattern, a deletion, Fracture, a track's
/// or a scene's new name, a pattern's whole's edits, a new song's name, and Save's questions before a copy and before
/// writing over a file changed elsewhere, Reset part's before it puts a part of a sound back, and a pattern's step's row's
/// number, length or statement's part, its entry size and a kit's lane's number.
#[derive(Clone, Debug, PartialEq)]
pub enum UiQuestion {
    PasteSceneCopy(usize),
    PasteTrackCopy(TrackId),
    DrumKind(Option<usize>),
    ClipPattern { scene: usize, track: TrackId, after: UiAfterPattern },
    DeleteScene(usize),
    DeleteTrack(TrackId),
    DeleteClip { scene: usize, track: TrackId },
    Fracture,
    RenameTrack(TrackId),
    RenameScene(usize),
    Size(String),
    Shorten { name: String, steps: i64 },
    Munge(WholePattern),
    MungeNumber { target: WholePattern, munge: &'static str, number: NumberQuestion },
    MungePattern { target: WholePattern, munge: &'static str },
    Reconfigure(WholePattern),
    StepSize(String),
    TimeSignature(String),
    Direction(String),
    ScaleLength(String),
    LoadOver(String),
    ConfirmLoadOver { name: String, other: String },
    NewSong,
    SaveCopy,
    Overwrite,
    Quit,
    NewSet,
    ResetPart(SoundReset),
    PatternSource { scene: usize, track: TrackId },
    ExistingPattern { scene: usize, track: TrackId, names: Vec<String> },
    NewClipPattern { scene: usize, track: TrackId },
    Row { at: UiStepRow, question: Box<RowQuestion> },
    EntrySize(String),
    LaneNumber(String),
}

/// A row of a pattern's step: the pattern by name, the step, counted from 0, and the row by its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiStepRow {
    pub name: String,
    pub step: usize,
    pub row: String,
}

impl UiQuestion {
    /// The title of the action that asks it.
    pub fn action(&self) -> &'static str {
        match self {
            UiQuestion::PasteSceneCopy(_) | UiQuestion::PasteTrackCopy(_) => ActionTitle::PASTE,
            UiQuestion::DrumKind(_) => ActionTitle::ADD_TRACK,
            UiQuestion::ClipPattern { .. } => ActionTitle::ADD_CLIP,
            UiQuestion::DeleteScene(_)
            | UiQuestion::DeleteTrack(_)
            | UiQuestion::DeleteClip { .. } => ActionTitle::DELETE,
            UiQuestion::Fracture => ActionTitle::FRACTURE,
            UiQuestion::RenameTrack(_) => ActionTitle::RENAME_TRACK,
            UiQuestion::RenameScene(_) => ActionTitle::RENAME_SCENE,
            UiQuestion::Size(_) | UiQuestion::Shorten { .. } => ActionTitle::SIZE,
            UiQuestion::Munge(_)
            | UiQuestion::MungeNumber { .. }
            | UiQuestion::MungePattern { .. } => ActionTitle::MUNGE,
            UiQuestion::Reconfigure(_)
            | UiQuestion::StepSize(_)
            | UiQuestion::TimeSignature(_)
            | UiQuestion::Direction(_)
            | UiQuestion::ScaleLength(_) => ActionTitle::RECONFIGURE,
            UiQuestion::LoadOver(_) | UiQuestion::ConfirmLoadOver { .. } => ActionTitle::LOAD_OVER,
            UiQuestion::Row { .. } => ActionTitle::OK,
            UiQuestion::EntrySize(_) => ActionTitle::ENTRY_SIZE,
            UiQuestion::LaneNumber(_) => ActionTitle::OK,
            UiQuestion::NewSong => ActionTitle::ADD,
            UiQuestion::SaveCopy | UiQuestion::Overwrite => PageName::SAVE,
            UiQuestion::Quit => PageName::QUIT,
            UiQuestion::NewSet => MSG_NEW_SET_BUTTON,
            UiQuestion::ResetPart(_) => ActionTitle::RESET_PART,
            UiQuestion::PatternSource { .. }
            | UiQuestion::ExistingPattern { .. }
            | UiQuestion::NewClipPattern { .. } => ActionTitle::ADD_PATTERN,
        }
    }
}

/// An answer: the row of a picker chosen, or YES with the text of its box, empty where it has none.
pub enum UiReply<'a> {
    Row(usize),
    Yes(&'a str),
}

impl UiWindow {
    /// Do what an answer to a question goes on to do; an answer a question does not take does nothing.
    pub(crate) fn reply(&mut self, question: UiQuestion, reply: &UiReply<'_>) {
        match (question, reply) {
            (UiQuestion::PasteSceneCopy(after), UiReply::Row(row)) => {
                self.paste_scene_copy(after, copies_of(*row));
            }
            (UiQuestion::PasteTrackCopy(after), UiReply::Row(row)) => {
                self.paste_track_copy(after, copies_of(*row));
            }
            (UiQuestion::DrumKind(place), UiReply::Row(row)) => {
                if let Some(kind) = TrackType::DRUM_KINDS.get(*row) {
                    self.insert_track_of_kind(*kind, place);
                }
            }
            (UiQuestion::ClipPattern { scene, track, after }, UiReply::Row(row)) => {
                self.add_clip(ArrangeCell { scene, track }, *row, after);
            }
            (UiQuestion::DeleteScene(scene), UiReply::Yes(_)) => self.delete_scene(scene),
            (UiQuestion::DeleteTrack(track), UiReply::Yes(_)) => self.delete_track(track),
            (UiQuestion::DeleteClip { scene, track }, UiReply::Yes(_)) => {
                self.delete_clip(scene, track);
            }
            (UiQuestion::Fracture, UiReply::Yes(_)) => self.fracture(),
            (UiQuestion::RenameTrack(track), UiReply::Yes(new)) => {
                self.rename_track(track, new.trim());
            }
            (UiQuestion::RenameScene(scene), UiReply::Yes(new)) => {
                self.rename_scene(scene, new.trim());
            }
            (UiQuestion::NewSong, UiReply::Yes(name)) => self.add_named_song(name.trim()),
            (UiQuestion::SaveCopy, UiReply::Yes(_)) => self.ask_save_as(),
            (UiQuestion::Overwrite, UiReply::Yes(_)) => self.write_in_place(),
            (UiQuestion::Quit, UiReply::Row(row)) => self.answer_quit(*row),
            (UiQuestion::NewSet, UiReply::Yes(_)) => self.start_new_set(),
            (UiQuestion::ResetPart(reset), UiReply::Yes(_)) => self.reset_part(&reset),
            (UiQuestion::PatternSource { scene, track }, UiReply::Row(row)) => {
                self.ask_added_pattern(scene, track, *row);
            }
            (UiQuestion::ExistingPattern { scene, track, names }, UiReply::Row(row)) => {
                if let Some(name) = names.get(*row) {
                    let cell = ArrangeCell { scene, track };
                    self.add_clip_pattern(cell, UiAddedPattern::Existing(name));
                }
            }
            (UiQuestion::NewClipPattern { scene, track }, UiReply::Yes(name)) => {
                let cell = ArrangeCell { scene, track };
                self.add_clip_pattern(cell, UiAddedPattern::New(name.trim()));
            }
            (question, reply) => self.reply_on_pattern(question, reply),
        }
    }

    /// Do what an answer to a pattern's page's question goes on to do.
    fn reply_on_pattern(&mut self, question: UiQuestion, reply: &UiReply<'_>) {
        match (question, reply) {
            (UiQuestion::Size(name), UiReply::Yes(text)) => self.resize(&name, text),
            (UiQuestion::Shorten { name, steps }, UiReply::Yes(_)) => self.set_steps(&name, steps),
            (UiQuestion::Munge(target), UiReply::Row(row)) => self.choose_munge(target, *row),
            (UiQuestion::MungeNumber { target, munge, number }, UiReply::Yes(text)) => {
                match number.range.whole(text, "") {
                    Ok(typed) => self.make_munge(&target, munge, &MungeAnswer::Number(typed)),
                    Err(refusal) => self.refuse(refusal),
                }
            }
            (UiQuestion::MungePattern { target, munge }, UiReply::Row(row)) => {
                self.munge_with_pattern(&target, munge, *row);
            }
            (UiQuestion::Reconfigure(target), UiReply::Row(row)) => self.reconfigure(&target, *row),
            (UiQuestion::StepSize(name), UiReply::Yes(text)) => {
                self.edit_pattern_setting(&name, STEP_SIZE.id(), FieldEdit::Type(text));
            }
            (UiQuestion::TimeSignature(name), UiReply::Yes(text)) => {
                self.edit_pattern_setting(&name, TIME_SIGNATURE.id(), FieldEdit::Type(text));
            }
            (UiQuestion::Direction(name), UiReply::Row(row)) => {
                if let Some(direction) = StepDirection::ALL.get(*row) {
                    let chosen = FieldEdit::Choose(Some(direction.word()));
                    self.edit_pattern_setting(&name, DIRECTION.id(), chosen);
                }
            }
            (UiQuestion::ScaleLength(name), UiReply::Row(row)) => {
                let length = row.checked_sub(1).and_then(|at| scale_lengths().get(at).copied());
                let typed = length.map(|length| length.to_string());
                let edit = typed.as_deref().map_or(FieldEdit::Choose(None), FieldEdit::Type);
                self.edit_pattern_setting(&name, SCALE_LENGTH.id(), edit);
            }
            (UiQuestion::LoadOver(name), UiReply::Row(row)) => self.choose_load_over(&name, *row),
            (UiQuestion::ConfirmLoadOver { name, other }, UiReply::Yes(_)) => {
                self.load_over(&name, &other);
            }
            (UiQuestion::Row { at, question }, reply) => self.answer_row(&at, &question, reply),
            (UiQuestion::EntrySize(name), UiReply::Row(row)) => self.choose_entry_size(&name, *row),
            (UiQuestion::LaneNumber(_), UiReply::Yes(text)) => self.type_lane_number(text),
            _ => {}
        }
    }
}

/// How a copy copies its patterns, by the row chosen.
fn copies_of(row: usize) -> CopiedPatterns {
    CopiedPatterns::ALL.get(row).copied().unwrap_or(CopiedPatterns::Same)
}
