// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds, copies, groups, replaces and splits patterns.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::instrument_previews::preview_instrument;
use llamatron_model::objects::naming::{
    new_name, split_trailing_number, unique_name, MAX_NAME_LENGTH,
};
use llamatron_model::objects::pattern::{Pattern, GROUP};
use llamatron_model::objects::setlist::{self, Item};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{clip, song};
use llamatron_strings::{errors, names};

use crate::document::Document;
use crate::prelude::*;

/// The steps a new pattern has where a bar is not a whole number of steps.
const NEW_PATTERN_STEPS: i64 = 16;
/// The scale length a new pattern starts with.
pub const NEW_PATTERN_SCALE_LENGTH: i64 = 7;

pub struct BlankPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
    pub group: Option<&'a str>,
    pub kind: TrackType,
    pub scale_length: Option<i64>,
}

impl Document {
    pub fn add_blank_pattern(&mut self, blank: &BlankPattern<'_>) -> Result<(), String> {
        let BlankPattern { name, steps, group, kind, scale_length } = *blank;
        let pattern = Pattern::blank_for_scale(steps, group, kind, scale_length)
            .map_err(|problem| problem.error.into_message())?;
        let mut changed = self.setlist().clone();
        changed
            .add_item(SetSectionWords::PATTERNS, name, Item::Pattern(pattern))
            .map_err(ValueError::into_message)?;
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    pub fn give_own_patterns(&mut self, clips: &[(usize, String)]) -> Result<(), String> {
        let mut copies: Vec<(String, String)> = Vec::new();
        for (index, track) in clips {
            let Some(clip) = self.clip(*index, track) else {
                continue;
            };
            for name in clip.get(&clip::PATTERNS) {
                if !copies.iter().any(|(old, _)| *old == name) {
                    let new = self.copy_named(SetSectionWords::PATTERNS, &name)?;
                    copies.push((name, new));
                }
            }
        }
        for (index, track) in clips {
            let Some(mut clip) = self.clip(*index, track) else {
                continue;
            };
            let renamed = |name: &str| {
                copies
                    .iter()
                    .find(|(old, _)| old == name)
                    .map_or(name.to_string(), |(_, new)| new.clone())
            };
            clip.play_renamed_patterns(&renamed).map_err(ValueError::into_message)?;
            self.put_clip(*index, track, clip)?;
        }
        Ok(())
    }

    pub(crate) fn patterns_in_group(&self, group: Option<&str>) -> Vec<String> {
        self.setlist()
            .items(SetSectionWords::PATTERNS)
            .iter()
            .filter_map(|(name, item)| match item {
                Item::Pattern(pattern) => {
                    let pattern_group = pattern.own(&GROUP);
                    (pattern_group.as_deref() == group).then(|| name.clone())
                }
                _ => None,
            })
            .collect()
    }

    fn set_groups(&mut self, names: &[String], group: Option<&str>) {
        self.change_set(|setlist| {
            for name in names {
                if let Some(pattern) = setlist.pattern_mut(name) {
                    let group = group.filter(|group| !group.is_empty()).map(str::to_string);
                    // The program's own value, the group its prompt took, so a refusal is not guarded against.
                    let _ = pattern.set(&GROUP, group);
                }
            }
        });
    }

    /// Puts a pattern in a group, made by putting it there where no pattern is in it yet.
    pub fn group_pattern(&mut self, name: &str, group: &str) {
        self.set_groups(&[name.to_string()], Some(group));
    }

    /// Takes a pattern out of its group.
    pub fn ungroup_pattern(&mut self, name: &str) {
        self.set_groups(&[name.to_string()], None);
    }

    /// The steps a new pattern has: a bar's worth at the set's step size, else, where a bar is not a whole number of
    /// steps, a fixed count.
    pub fn new_pattern_steps(&self) -> i64 {
        let bar = self.song().get(&song::TIME_SIGNATURE).bar_length()
            / self.setlist().get(&setlist::STEP_SIZE);
        let whole = (bar.denominator() == 1).then(|| i64::try_from(bar.numerator()).ok());
        whole.flatten().unwrap_or(NEW_PATTERN_STEPS)
    }

    pub fn rename_pattern_group(&mut self, old: &str, new: &str) {
        let names = self.patterns_in_group(Some(old));
        self.set_groups(&names, Some(new));
    }

    pub fn ungroup_patterns(&mut self, group: &str) {
        let names = self.patterns_in_group(Some(group));
        self.set_groups(&names, None);
    }

    pub fn copy_pattern_group(&mut self, group: &str, new: &str) -> Result<Vec<String>, String> {
        let mut taken = self.names_taken(SetSectionWords::PATTERNS);
        let mut names = Vec::new();
        for name in self.patterns_in_group(Some(group)) {
            let base =
                if !group.is_empty() && name.to_lowercase().starts_with(&group.to_lowercase()) {
                    format!("{new}{}", &name[group.len()..])
                } else {
                    format!("{new}_{name}")
                };
            let copied = unique_name(&base, &taken);
            taken.push(copied.clone());
            names.push((name, copied));
        }
        let max_length = MAX_NAME_LENGTH as usize;
        if let Some((_, long)) =
            names.iter().find(|(_, copied)| copied.chars().count() > max_length)
        {
            return Err(named(
                errors::ERR_GROUP_COPY_NAME_TOO_LONG,
                &[(fill::NAME, long.as_str().into()), (fill::MOST, max_length.into())],
            ));
        }
        let setlist = self.setlist();
        let copies: Vec<(String, Item)> = names
            .iter()
            .filter_map(|(name, copied)| {
                let mut copy = setlist.pattern(name)?.clone();
                // The program's own value, a group name checked above, so a refusal is not guarded against.
                let _ = copy.set(&GROUP, Some(new.to_string()));
                Some((copied.clone(), Item::Pattern(copy)))
            })
            .collect();
        self.add_items(SetSectionWords::PATTERNS, copies)?;
        Ok(names.into_iter().map(|(_, copied)| copied).collect())
    }

    /// Replaces a pattern with a copy of another. A preview also takes the scale that the other plays in.
    pub fn load_over(
        &mut self,
        name: &str,
        other: &str,
        scale: Option<&str>,
    ) -> Result<(), String> {
        let Some(mut copy) = self.setlist().pattern(other).cloned() else {
            let words = [(fill::NAME, other.into())];
            return Err(named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &words));
        };
        if let Some(instrument) = preview_instrument(name) {
            let scale = scale.and_then(|scale| self.setlist().named_scale(scale).cloned());
            // A preview pattern is in no group.
            copy.unset(&GROUP);
            self.change_set(|setlist| {
                // A preview pattern is no setting the instrument refuses.
                let _ = setlist.change_instrument(instrument, |held| {
                    held.set_preview(copy, scale);
                    Ok(())
                });
            });
            return Ok(());
        }
        let name = name.to_string();
        self.change_set(|setlist| {
            if let Some(pattern) = setlist.pattern_mut(&name) {
                *pattern = copy;
            }
        });
        Ok(())
    }

    pub fn split_pattern(&mut self, name: &str, steps: usize) -> Result<Vec<String>, String> {
        let pattern = self.setlist().pattern(name).cloned().ok_or_else(|| {
            named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &[(fill::NAME, name.into())])
        })?;
        let count = pattern.step_count() as usize;
        let starts: Vec<usize> = (0..count).step_by(steps.max(1)).collect();
        let word = named(names::MSG_SPLIT_BASE, &[(fill::NAME, name.into())]);
        let first =
            split_trailing_number(&new_name(&word, &self.names_taken(SetSectionWords::PATTERNS)))
                .map_or(1, |(_, _, number)| number);
        let part_names: Vec<String> = (0..starts.len())
            .map(|part| {
                named(
                    names::MSG_NUMBERED_NAME,
                    &[
                        (fill::BASE, word.as_str().into()),
                        (fill::NUMBER, (first + part as i64).into()),
                    ],
                )
            })
            .collect();
        let max_length = MAX_NAME_LENGTH as usize;
        if let Some(long) = part_names.iter().find(|part| part.chars().count() > max_length) {
            return Err(named(
                errors::ERR_GROUP_COPY_NAME_TOO_LONG,
                &[(fill::NAME, long.as_str().into()), (fill::MOST, max_length.into())],
            ));
        }
        let mut parts = Vec::new();
        for (part, start) in part_names.iter().zip(&starts) {
            let mut copy = pattern.clone();
            let order: Vec<usize> = (*start..(*start + steps).min(count)).collect();
            copy.take_steps(&order).map_err(|problem| problem.error.into_message())?;
            parts.push((part.clone(), Item::Pattern(copy)));
        }
        self.add_items(SetSectionWords::PATTERNS, parts)?;
        Ok(part_names)
    }
}
