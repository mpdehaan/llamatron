// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern an edit of the whole pattern acts on, as its page stands, the set's other patterns such an edit may
//! take, and the pattern changed through its own methods.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_strings::errors;

use crate::addresses::scope::ReadScope;
use crate::commands::dialog::{Answer, ChoiceRow, Dialog};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::pattern::notes::{scale_half_steps, scales_of_pattern};
use crate::objects::pattern::{Pattern, STEP_SIZE};
use crate::objects::setlist::shown::sorted_names;
use crate::objects::setlist::Setlist;
use crate::objects::track_type::{TrackType, TRACK_TYPE};

/// The pattern a whole-pattern edit acts on, as its page stands: its name, the step under the cursor, its count of
/// steps, its kind, its default octave, the length of the scale it plays in (none for drums or a pattern in no scale)
/// and the length of its steps.
#[derive(Clone, Debug, PartialEq)]
pub struct WholePattern {
    pub name: String,
    pub step: usize,
    pub steps: usize,
    pub kind: TrackType,
    pub default_octave: i64,
    pub scale_size: Option<i64>,
    pub step_size: Rational,
}

impl WholePattern {
    /// A pattern of the set as a whole-pattern edit acts on it, the cursor on a step; None where the set holds no
    /// pattern of the name.
    pub fn new(scope: ReadScope<'_>, name: &str, step: usize) -> Option<WholePattern> {
        let setlist = scope.setlist();
        let pattern = setlist.pattern(name)?;
        let kind = pattern.get(&TRACK_TYPE);
        let scale = scales_of_pattern(setlist, scope.song(), name).into_iter().next();
        let scale_size = scale
            .filter(|_| !kind.is_drum())
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64);
        Some(WholePattern {
            name: name.to_string(),
            step,
            steps: pattern.step_count() as usize,
            kind,
            default_octave: setlist.pattern_default_octave(pattern),
            scale_size,
            step_size: pattern.get(&STEP_SIZE),
        })
    }
}

/// The set's other patterns an edit of a pattern can take, by name.
fn other_patterns(
    setlist: &Setlist,
    name: &str,
    can_take: fn(&Pattern, &Pattern) -> bool,
) -> Vec<String> {
    let Some(pattern) = setlist.pattern(name) else { return Vec::new() };
    let is_taken = |each: &str| {
        each != name && setlist.pattern(each).is_some_and(|other| can_take(pattern, other))
    };
    let names = setlist.items(SetSectionWords::PATTERNS).iter().map(|(each, _)| each.clone());
    sorted_names(&names.filter(|each| is_taken(each)).collect::<Vec<String>>())
}

/// The patterns that may be loaded over a pattern: the set's others of its kind, by name.
pub fn patterns_to_load_over(setlist: &Setlist, name: &str) -> Vec<String> {
    other_patterns(setlist, name, |pattern, other| {
        pattern.get(&TRACK_TYPE) == other.get(&TRACK_TYPE)
    })
}

/// The patterns that a pattern can be compared with on a piano roll: the set's others that are drawn on one, by name.
pub fn patterns_to_compare(setlist: &Setlist, name: &str) -> Vec<String> {
    other_patterns(setlist, name, |_, other| TrackType::ON_ROLL.contains(&other.get(&TRACK_TYPE)))
}

/// The patterns whose steps can go among a pattern's own, by name.
pub(super) fn patterns_to_mix_in(setlist: &Setlist, name: &str) -> Vec<String> {
    other_patterns(setlist, name, Pattern::mixes_with)
}

/// A choice of other patterns under a title, each row a pattern's name; refused where there are none.
pub(super) fn choose_pattern(title: &str, names: Vec<String>) -> Result<Dialog, Refused> {
    if names.is_empty() {
        return Err(Refused::said(errors::ERR_NO_OTHER_PATTERNS.to_string()));
    }
    let rows = names.into_iter().map(|name| ChoiceRow::new(vec![name.clone()], Answer::Name(name)));
    Ok(Dialog::choice(title, rows.collect()))
}

/// Changes the pattern through its own methods; refused, the pattern as it was, where they refuse. A name the set
/// holds no pattern by changes nothing.
pub fn change_pattern(
    setlist: &mut Setlist,
    target: &WholePattern,
    change: impl FnOnce(&mut Pattern) -> Result<(), NearestValueError>,
) -> Result<(), Refused> {
    let Some(pattern) = setlist.pattern_mut(&target.name) else {
        return Ok(());
    };
    let mut changed = pattern.clone();
    change(&mut changed).map_err(|problem| Refused::from(problem.error))?;
    *pattern = changed;
    Ok(())
}
