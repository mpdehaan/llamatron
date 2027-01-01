// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An operation: an edit of the set declared beside the object it changes, with the question it asks of what it acts
//! on and the change it makes once answered.

use std::fmt;

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_math::mersenne_twister::MersenneTwister;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_addresses::SoundOwner;
use crate::addresses::sound_resets::SoundReset;
use crate::addresses::{InstrumentRef, PatternRef, SongRef};
use crate::commands::dialog::{Answer, Dialog};
use crate::commands::outcome::Outcome;
use crate::commands::pattern_choice::{PatternChoice, PatternChoosing};
use crate::commands::pending_object::SharedPending;
use crate::fields::field_edits::FieldEdit;
use crate::file::exports::ExportOffer;
use crate::file::file_job::WrittenFile;
use crate::file::set_file::SetFile;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::pattern::hit_edits::{HitDrag, KitPlace};
use crate::objects::pattern::note_edits::{NoteDrag, NotePlace};
use crate::objects::pattern::played_keys::PlayedKeys;
use crate::objects::pattern::step_rows::StepWrite;
use crate::objects::pattern::whole_pattern::WholePattern;
use crate::objects::song::clip_patterns::DropPlace;
use crate::objects::song::clipboard::{ArrangeItem, ArrangePlace, Taking};
use crate::pages::own_editors::EditedSetting;

/// What an operation acts on: the current song; a pattern as its page is now, the cursor on a step; what Arrange's
/// cursor is on, with whether the song is playing; a place on Arrange to paste what the clipboard contains, with how it
/// came there; an item a list shows, with whether the song is playing; a scene or a track dragged onto another of its
/// kind; a clip dragged from its cell onto another; the place of Arrange a pattern is dragged onto; a row of the list a
/// target shows, counted from 0; the place of a new track, after a track or last, with whether it goes among the drums;
/// the place of a new scene, after a scene or last; a part of a sound to put back; a kit's voice of a sound, counted
/// from 1; an instrument, by its key; the set's file as the program knows it; a set file to open over it, by its path;
/// a file, or a folder of files, to write at a path; a group of patterns by its name; the kinds of export the program
/// offers; the note the piano roll's cursor is on; a note dragged on the piano roll; the hit a kit's grid's cursor is
/// on; a step of a pattern with what is written to its rows; a setting edited on its own editor, or typed in a box
/// where no page shows it; or an object a person fills in before it changes the set.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Song,
    Group(String),
    Pattern(WholePattern),
    Note(NotePlace),
    NoteDrag(Box<NoteDrag>),
    Played(PlayedKeys),
    Hit(KitPlace),
    HitDrag(Box<HitDrag>),
    Step(StepWrite),
    Arranged { place: ArrangePlace, is_playing: bool },
    Dropped(DropPlace),
    Paste { item: ArrangeItem, taking: Taking, after: ArrangePlace },
    Listed { item: ListedItem, is_playing: bool },
    Moving { item: ListedItem, onto: ListedItem },
    MovingClip { from: ArrangePlace, onto: ArrangePlace },
    Row { list: Box<Target>, row: usize },
    NewTrack { after: Option<TrackId>, is_drums: bool },
    NewScene { after: Option<SceneId> },
    EffectBlock { owner: SoundOwner, number: usize },
    Instrument(String),
    Reset(SoundReset),
    File(SetFile),
    Opening { file: SetFile, path: String },
    Writing(WrittenFile),
    Exports(Vec<ExportOffer>),
    Edited(EditedSetting),
    Pending(SharedPending),
}

/// An operation asked of a target, with the answers its dialogs were given so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub target: Target,
    pub answers: Vec<Answer>,
}

/// The dialog an operation asks once of its target, reading the set on the current song: none where it asks nothing of
/// this target; refused where it cannot be made whatever the answer.
type Asking = fn(ReadScope<'_>, &Target) -> Result<Option<Dialog>, Refused>;
/// The dialog an operation that asks more than once asks next of a request: none once it can be applied.
type NextDialog = fn(ReadScope<'_>, &Request) -> Result<Option<Dialog>, Refused>;
/// The change an operation makes of a request answered, drawing what is random from a generator.
pub type Applying =
    fn(&mut EditScope<'_>, &Request, &mut MersenneTwister) -> Result<Outcome, Refused>;
/// The outcome of a request answered that changes nothing of the set, asking the program to do what only it can.
pub type Requesting = fn(&Request) -> Outcome;

/// What an operation does once answered: a change of the set, made whole or not at all and one undo step; a setting of
/// its target stored from the answer as the setting's field stores it, also one undo step; or a request only the
/// program carries out, such as writing the set to its file or quitting, which changes nothing of the set.
#[derive(Clone, Copy)]
pub enum Change {
    Edit(Applying),
    Field(SettingId),
    Request(Requesting),
}

/// What an operation asks before it is applied: nothing; a dialog once; the setting its change stores, asked as its
/// field asks it; or dialogs one after another, each depending on the answers before.
enum Prompting {
    Nothing,
    Once(Asking),
    Field,
    Each(NextDialog),
}

/// An operation: the title of the command it is, none for an edit a key makes on a cell of a page's drawing, which is
/// no command; the pattern of the set it asks for first, where it asks for one; what it asks; and its change.
pub struct Operation {
    pub title: Option<&'static str>,
    choosing: Option<PatternChoosing>,
    prompting: Prompting,
    change: Change,
}

impl Request {
    /// A request of a target, nothing answered yet.
    pub fn new(target: Target) -> Request {
        Request { target, answers: Vec::new() }
    }

    /// The pattern the request acts on; none for a request of anything else.
    pub fn pattern(&self) -> Option<&WholePattern> {
        match &self.target {
            Target::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }
}

impl PartialEq for Operation {
    fn eq(&self, other: &Operation) -> bool {
        std::ptr::eq(self, other)
    }
}

impl fmt::Debug for Operation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.title, formatter)
    }
}

impl Operation {
    const fn new(title: Option<&'static str>, prompting: Prompting, change: Change) -> Operation {
        Operation { title, choosing: None, prompting, change }
    }

    /// An operation applied at once, asking nothing.
    pub const fn immediate(title: &'static str, change: Change) -> Operation {
        Operation::new(Some(title), Prompting::Nothing, change)
    }

    /// An operation asking a dialog once, applied with its answer.
    pub const fn asks_once(title: &'static str, dialog: Asking, change: Change) -> Operation {
        Operation::new(Some(title), Prompting::Once(dialog), change)
    }

    /// The operation asking first for a pattern of the set, which is then its first answer.
    pub const fn choosing_pattern(self, choosing: PatternChoosing) -> Operation {
        Operation { choosing: Some(choosing), ..self }
    }

    /// An operation asking its dialogs one after another, each depending on the answers before.
    pub const fn asks_each(
        title: &'static str,
        next_dialog: NextDialog,
        change: Change,
    ) -> Operation {
        Operation::new(Some(title), Prompting::Each(next_dialog), change)
    }

    /// An operation asking a setting of its target exactly as the setting's field asks it, and storing the answer as
    /// the field stores it.
    pub const fn asks_field(title: &'static str, setting: SettingId) -> Operation {
        Operation::new(Some(title), Prompting::Field, Change::Field(setting))
    }

    /// An edit a page's own input makes, such as a key on a cell of its drawing or a step dialog's choice: no command,
    /// so it has no title, and applied at once.
    pub const fn on_cell(change: Applying) -> Operation {
        Operation::new(None, Prompting::Nothing, Change::Edit(change))
    }

    /// The choice of a pattern asked before anything else of a request; none once it is made, and for an operation that
    /// asks for none.
    pub fn pattern_choice(
        &self,
        scope: ReadScope<'_>,
        request: &Request,
    ) -> Result<Option<PatternChoice>, Refused> {
        match self.choosing {
            Some(choosing) if request.answers.is_empty() => choosing(scope, &request.target),
            _ => Ok(None),
        }
    }

    /// The dialog asked next of a request; none once the operation can be applied. An operation asking once asks
    /// nothing more once answered; one asking a field of a target without that field asks nothing.
    pub fn dialog(
        &self,
        scope: ReadScope<'_>,
        request: &Request,
    ) -> Result<Option<Dialog>, Refused> {
        match self.prompting {
            Prompting::Each(next_dialog) => next_dialog(scope, request),
            Prompting::Nothing => Ok(None),
            _ if !request.answers.is_empty() => Ok(None),
            Prompting::Once(dialog) => dialog(scope, &request.target),
            Prompting::Field => match self.change {
                Change::Field(setting) => Ok(request.target.rows().and_then(|rows| {
                    let row = rows.row(scope, setting)?;
                    Some(Dialog::field(setting, &row, rows.labels(&row).full))
                })),
                Change::Edit(_) | Change::Request(_) => Ok(None),
            },
        }
    }

    /// What the operation does once answered: a change of the set, or a request of the program.
    pub fn change(&self) -> Change {
        self.change
    }

    /// The outcome of a request answered: the change made to the set, refused where it cannot be made; or the request
    /// of the program, the set left as it is.
    pub fn apply(
        &self,
        scope: &mut EditScope<'_>,
        request: &Request,
        random: &mut MersenneTwister,
    ) -> Result<Outcome, Refused> {
        match self.change {
            Change::Edit(applying) => applying(scope, request, random),
            Change::Field(setting) => store_field(scope, request, setting),
            Change::Request(requesting) => Ok(requesting(request)),
        }
    }
}

impl Target {
    /// The rows of settings the target's fields show; none for a target with no settings of its own.
    pub fn rows(&self) -> Option<SharedRows> {
        match self {
            Target::Song => Some(SongRef.shared()),
            Target::Pattern(pattern) => Some(PatternRef { name: pattern.name.clone() }.shared()),
            Target::Instrument(key) => Some(InstrumentRef { name: key.clone() }.shared()),
            Target::Edited(edited) => Some(edited.rows.clone()),
            _ => None,
        }
    }
}

/// A setting of a request's target stored from its answer as the setting's field stores it: a choice by its key, or a
/// text typed; refused in the setting's own words.
fn store_field(
    scope: &mut EditScope<'_>,
    request: &Request,
    setting: SettingId,
) -> Result<Outcome, Refused> {
    let (Some(rows), Some(answer)) = (request.target.rows(), request.answers.first()) else {
        return Ok(Outcome::default());
    };
    let edit = match answer {
        Answer::Choice(key) => FieldEdit::Choose(key.as_deref()),
        Answer::Text(text) => FieldEdit::Type(text),
        _ => return Ok(Outcome::default()),
    };
    rows.edit(scope, setting, edit)?;
    Ok(Outcome::default())
}
