// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Add track as an operation: a new track after a track or last among its kind, asked among the drums whether it is a
//! drum or a kit.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{messages, names};

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::commands::prompt::{Answer, ChoiceRow, Prompt};
use crate::objects::ids::TrackId;
use crate::objects::instrument::Instrument;
use crate::objects::naming::new_track_name;
use crate::objects::song::NewTrack;
use crate::objects::track_type::TrackType;

/// Add track: a track after a track, or last among the drums or the others, asked among the drums whether it is a drum
/// or a kit; the cursor then on its header.
pub static ADD_TRACK: Operation =
    Operation::new(ActionTitle::ADD_TRACK, kind_prompt, apply_add_track);

/// The track a new track goes after, where it has one, and whether it goes among the drums.
fn new_track(request: &Request) -> Option<(Option<TrackId>, bool)> {
    match request.target {
        Target::NewTrack { after, is_drums } => Some((after, is_drums)),
        _ => None,
    }
}

/// Asked once among the drums: a drum or a kit.
fn kind_prompt(_: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let Some((_, true)) = new_track(request).filter(|_| request.answers.is_empty()) else {
        return Ok(None);
    };
    let rows = TrackType::DRUM_KINDS.map(|kind| ChoiceRow {
        cells: vec![kind.label().to_string()],
        answer: Answer::Word(kind.label()),
    });
    Ok(Some(Prompt::choose(messages::MSG_NEW_DRUM_TRACK_TITLE, rows.to_vec())))
}

/// A track of the kind chosen, or a main track where none was asked, under a name of its kind's word no track has,
/// playing its kind's starting instrument, the cursor on its header; refused, nothing changed, where the set would name
/// something it does not hold.
fn apply_add_track(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((after, _)) = new_track(request) else { return Ok(Outcome::default()) };
    let kind = match request.answers.first() {
        None => Some(TrackType::Normal),
        Some(answer) => {
            TrackType::DRUM_KINDS.into_iter().find(|kind| *answer == Answer::Word(kind.label()))
        }
    };
    let mut changed = scope.setlist.clone();
    let (Some(kind), Some(song)) = (kind, changed.song_mut(&scope.song)) else {
        return Ok(Outcome::default());
    };
    let word = if kind.is_drum() {
        names::MSG_NEW_DRUM_TRACK_WORD
    } else {
        names::MSG_NEW_MAIN_TRACK_WORD
    };
    let name = new_track_name(word, &song.track_names());
    let place = after.and_then(|track| song.place_after_track(track));
    let id = song.add_track(&NewTrack { name: &name, place, kind }, Instrument::starting(kind));
    changed.check_references().map_err(Refused::said)?;
    *scope.setlist = changed;
    Ok(Outcome::at(FocusAfter::Track(id)))
}
