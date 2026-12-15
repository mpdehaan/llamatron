// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions an edit asks before it is made, in a picker or a confirmation over the glass, and what each answer
//! goes on to do: the row chosen, or YES with the text typed in the box.

use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::sound_resets::SoundReset;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::document::arrangement::CopiedPatterns;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_session::pattern_page::rows::edits::RowQuestion;
use llamatron_session::prompts::Reply;
use llamatron_strings::text::labels::{PageName, MSG_NEW_SET_BUTTON};
use llamatron_strings::text::window::ActionTitle;

use crate::window::arrange_edits::UiAfterPattern;
use crate::window::page_lists::UiAddedPattern;
use crate::window::UiWindow;

/// A question an edit asks, with what it acts on: how a copy of a scene or a track pasted copies its patterns, whether a track
/// added among the drums is a drum or a kit (and its place), a new clip's pattern, the deletion of an item a list
/// shows or of a clip, Fracture, an item's new name, the prompt the session's operation
/// waits on (by its command's title), a new song's name, and Save's questions before a copy and before
/// writing over a file changed elsewhere, Reset part's before it puts a part of a sound back, and a pattern's step's row's
/// number, length or statement's part, its entry size and a kit's lane's number.
#[derive(Clone, Debug, PartialEq)]
pub enum UiQuestion {
    PasteSceneCopy(usize),
    PasteTrackCopy(TrackId),
    DrumKind(Option<usize>),
    ClipPattern { scene: usize, track: TrackId, after: UiAfterPattern },
    Delete(ListedItem),
    DeleteClip { scene: usize, track: TrackId },
    Fracture,
    Rename(ListedItem),
    Prompt(&'static str),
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
            UiQuestion::Delete(_) | UiQuestion::DeleteClip { .. } => ActionTitle::DELETE,
            UiQuestion::Fracture => ActionTitle::FRACTURE,
            UiQuestion::Rename(ListedItem::Track(_)) => ActionTitle::RENAME_TRACK,
            UiQuestion::Rename(ListedItem::Scene(_)) => ActionTitle::RENAME_SCENE,
            UiQuestion::Rename(ListedItem::Named { .. }) => ActionTitle::RENAME,
            UiQuestion::Prompt(title) => title,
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
            (UiQuestion::Delete(item), UiReply::Yes(_)) => self.delete_item(&item),
            (UiQuestion::DeleteClip { scene, track }, UiReply::Yes(_)) => {
                self.delete_clip(scene, track);
            }
            (UiQuestion::Fracture, UiReply::Yes(_)) => self.fracture(),
            (UiQuestion::Rename(item), UiReply::Yes(new)) => self.rename_item(&item, new.trim()),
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
            (UiQuestion::Prompt(_), UiReply::Row(row)) => self.answer_prompt(Reply::Row(*row)),
            (UiQuestion::Prompt(_), UiReply::Yes(text)) => self.answer_prompt(Reply::Yes(text)),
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
