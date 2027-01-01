// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern of the set is chosen for: a clip's cell, a pattern to load another over, or one to compare another
//! with; each with its title and the patterns that fit there.

use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::MSG_LOAD_OVER_CHOICE_TITLE;
use llamatron_strings::text::window::{MSG_COMPARE_CHOICE_TITLE, MSG_PATTERN_FOR_CLIP_TITLE};
use llamatron_strings::{errors, named};

use crate::addresses::scope::ReadScope;
use crate::commands::operation::Target;
use crate::objects::ids::TrackId;
use crate::objects::pattern::whole_pattern::{patterns_to_compare, patterns_to_load_over};
use crate::objects::song::clip_patterns::{cell, patterns_for_track};
use crate::objects::track_type::TrackType;

/// A choice of one of the set's patterns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternChoice {
    pub title: String,
    /// The kinds of the patterns that fit.
    pub kinds: Vec<TrackType>,
    /// The patterns that fit, by name.
    pub names: Vec<String>,
    /// The pattern chosen now.
    pub current: Option<String>,
    /// The track that is to play the pattern.
    pub track: Option<TrackId>,
    pub can_be_none: bool,
    pub can_be_new: bool,
}

/// The choice of a pattern that an operation asks for its target, none for a target of another kind; refused where
/// nothing fits.
pub type PatternChoosing = fn(ReadScope<'_>, &Target) -> Result<Option<PatternChoice>, Refused>;

/// The patterns that a clip in a cell can play, those of its track's kind, or a new one.
pub(crate) fn pattern_for_clip(
    scope: ReadScope<'_>,
    target: &Target,
) -> Result<Option<PatternChoice>, Refused> {
    let Some((scene, track)) = cell(target) else { return Ok(None) };
    let song = scope.song();
    let (Some(index), Some(_)) = (song.scene_index(scene), song.track(track)) else {
        return Ok(None);
    };
    let words = [
        (fill::TRACK, song.track_name(track).into()),
        (fill::SCENE, song.scene_name(index).into()),
    ];
    Ok(Some(PatternChoice {
        title: named(MSG_PATTERN_FOR_CLIP_TITLE, &words),
        kinds: vec![song.track_type(track)],
        names: patterns_for_track(scope, track),
        current: None,
        track: Some(track),
        can_be_none: false,
        can_be_new: true,
    }))
}

/// The patterns that can replace a pattern, the others of its kind.
pub(crate) fn pattern_to_load(
    scope: ReadScope<'_>,
    target: &Target,
) -> Result<Option<PatternChoice>, Refused> {
    let Target::Pattern(pattern) = target else { return Ok(None) };
    let names = patterns_to_load_over(scope.setlist(), &pattern.name);
    if names.is_empty() {
        return Err(Refused::said(errors::ERR_NO_OTHER_PATTERNS.to_string()));
    }
    let words = [(fill::NAME, pattern.name.as_str().into())];
    Ok(Some(PatternChoice {
        title: named(MSG_LOAD_OVER_CHOICE_TITLE, &words),
        kinds: vec![pattern.kind],
        names,
        current: None,
        track: None,
        can_be_none: false,
        can_be_new: false,
    }))
}

/// The patterns that a pattern can be compared with, the others that are no kit's, or none; `compared` is the one it is
/// compared with now.
pub fn pattern_to_compare(
    scope: ReadScope<'_>,
    pattern: &str,
    compared: Option<String>,
) -> PatternChoice {
    PatternChoice {
        title: named(MSG_COMPARE_CHOICE_TITLE, &[(fill::NAME, pattern.into())]),
        kinds: TrackType::ON_ROLL.to_vec(),
        names: patterns_to_compare(scope.setlist(), pattern),
        current: compared,
        track: None,
        can_be_none: true,
        can_be_new: false,
    }
}
