// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The document's edits of patterns: a blank one added, a clip's given to it alone, the groups patterns are listed
//! in, one loaded over another, and one split in parts.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::naming::{new_name, split_trailing_number, unique_name};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::file_format::PatternSetting;
use llamatron_names::fill;
use llamatron_strings::{errors, named, names};

use crate::document::Document;

/// A pattern of empty steps to add: its name, its steps, the group it is listed in, whether it is a drum pattern, and
/// the number of notes of the scale it is written for, where it is written for one.
pub struct BlankPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
    pub group: Option<&'a str>,
    pub drum: bool,
    pub scale_length: Option<i64>,
}

impl Document {
    /// Add a pattern of empty steps: a drum pattern, or one written for a scale of a number of notes.
    pub fn add_blank_pattern(&mut self, blank: &BlankPattern<'_>) -> Result<(), String> {
        let BlankPattern {
            name,
            steps,
            group,
            drum,
            scale_length,
        } = *blank;
        let pattern = edits::blank_pattern(steps, group, drum, scale_length);
        self.edit_data(|data| {
            let mut data = data.clone();
            let mut patterns = data
                .get(Section::PATTERNS)
                .cloned()
                .unwrap_or(Data::Map(Vec::new()));
            if let Data::Map(pairs) = &mut patterns {
                pairs.push((Data::text(name), pattern));
            }
            data.set(Section::PATTERNS, patterns);
            data
        })
    }

    /// Give clips of the current song, each by its scene's place and its track, copies of the patterns they play, each
    /// pattern copied once under a new name however many of them play it, so that a copied scene or track can be changed
    /// without changing the one it was copied from.
    pub fn give_own_patterns(&mut self, clips: &[(usize, String)]) -> Result<(), String> {
        let mut copies: Vec<(String, String)> = Vec::new();
        for (index, track) in clips {
            let Some(clip) = self.clip_data(*index, track) else {
                continue;
            };
            for name in edits::clip_patterns(&clip) {
                if !copies.iter().any(|(old, _)| *old == name) {
                    let new = self.copy_named(Section::PATTERNS, &name)?;
                    copies.push((name, new));
                }
            }
        }
        for (index, track) in clips {
            let Some(clip) = self.clip_data(*index, track) else {
                continue;
            };
            let renamed = |name: &str| {
                copies
                    .iter()
                    .find(|(old, _)| old == name)
                    .map_or(name.to_string(), |(_, new)| new.clone())
            };
            let playing = edits::clip_playing(&clip, &renamed);
            self.put_clip(*index, track, &playing)?;
        }
        Ok(())
    }

    /// The set's patterns in a group, in the file's order, or in no group for None.
    pub fn patterns_in_group(&self, group: Option<&str>) -> Vec<String> {
        self.get_setlist()
            .items(Section::PATTERNS)
            .iter()
            .filter_map(|(name, item)| match item {
                Item::Pattern(pattern) => {
                    let held = pattern
                        .get_written(PatternSetting::GROUP)
                        .and_then(Data::as_str);
                    (held == group).then(|| name.clone())
                }
                _ => None,
            })
            .collect()
    }

    /// Put patterns in a group, or in none.
    fn set_groups(&mut self, names: &[String], group: Option<&str>) {
        self.change_set(|setlist| {
            for name in names {
                if let Some(pattern) = setlist.get_pattern_mut(name) {
                    pattern.set_group(group);
                }
            }
        });
    }

    /// Give a group another name, for every pattern in it.
    pub fn rename_pattern_group(&mut self, old: &str, new: &str) {
        let names = self.patterns_in_group(Some(old));
        self.set_groups(&names, Some(new));
    }

    /// Take every pattern out of a group, deleting none.
    pub fn ungroup_patterns(&mut self, group: &str) {
        let names = self.patterns_in_group(Some(group));
        self.set_groups(&names, None);
    }

    /// Copy every pattern of a group into a new group, and return the copies' names: each named with the new group's name
    /// in place of the old's at its front, or joined to it with an underscore, a taken name counting up. A name longer than
    /// a name may be refuses the whole copy.
    pub fn copy_pattern_group(&mut self, group: &str, new: &str) -> Result<Vec<String>, String> {
        let mut taken = self.names_taken(Section::PATTERNS);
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
        let most = MAX_NAME_LENGTH as usize;
        if let Some((_, long)) = names
            .iter()
            .find(|(_, copied)| copied.chars().count() > most)
        {
            return Err(named(
                errors::ERR_GROUP_COPY_NAME_TOO_LONG,
                &[
                    (fill::NAME, long.as_str().into()),
                    (fill::MOST, most.into()),
                ],
            ));
        }
        let setlist = self.get_setlist();
        let copies: Vec<(String, Pattern)> = names
            .iter()
            .filter_map(|(name, copied)| {
                let mut copy = setlist.get_pattern(name)?.clone();
                copy.set_group(Some(new));
                Some((copied.clone(), copy))
            })
            .collect();
        self.change_set(|setlist| {
            for (copied, copy) in copies {
                setlist.add_item(Section::PATTERNS, &copied, Item::Pattern(copy));
            }
        });
        Ok(names.into_iter().map(|(_, copied)| copied).collect())
    }

    /// Put a copy of another pattern's steps and settings in place of a pattern's, keeping its name and its place.
    pub fn load_over(&mut self, name: &str, other: &str) -> Result<(), String> {
        let copy = self
            .get_setlist()
            .get_pattern(other)
            .cloned()
            .ok_or_else(|| {
                named(
                    errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
                    &[(fill::NAME, other.into())],
                )
            })?;
        let name = name.to_string();
        self.change_set(|setlist| {
            if let Some(pattern) = setlist.get_pattern_mut(&name) {
                *pattern = copy;
            }
        });
        Ok(())
    }

    /// Make new patterns of a pattern's steps, so many steps each and the last with what is left, and return their names,
    /// the pattern itself left as it is: each part keeps the pattern's settings and group, named after it with the word
    /// split and a number counted on from the highest such name in use. A part's name longer than a name may be refuses the
    /// whole split.
    pub fn split_pattern(&mut self, name: &str, steps: usize) -> Result<Vec<String>, String> {
        let pattern = self
            .get_setlist()
            .get_pattern(name)
            .cloned()
            .ok_or_else(|| {
                named(
                    errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
                    &[(fill::NAME, name.into())],
                )
            })?;
        let count = pattern.get_steps() as usize;
        let starts: Vec<usize> = (0..count).step_by(steps.max(1)).collect();
        let word = named(names::MSG_SPLIT_BASE, &[(fill::NAME, name.into())]);
        let first = split_trailing_number(&new_name(&word, &self.names_taken(Section::PATTERNS)))
            .map_or(1, |(_, _, number)| number);
        let made: Vec<String> = (0..starts.len())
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
        let most = MAX_NAME_LENGTH as usize;
        if let Some(long) = made.iter().find(|part| part.chars().count() > most) {
            return Err(named(
                errors::ERR_GROUP_COPY_NAME_TOO_LONG,
                &[
                    (fill::NAME, long.as_str().into()),
                    (fill::MOST, most.into()),
                ],
            ));
        }
        let mut parts = Vec::new();
        for (part, start) in made.iter().zip(&starts) {
            let mut copy = pattern.clone();
            let order: Vec<usize> = (*start..(*start + steps).min(count)).collect();
            copy.take_steps(&order).map_err(|problem| problem.message)?;
            parts.push((part.clone(), copy));
        }
        self.change_set(|setlist| {
            for (part, copy) in parts {
                setlist.add_item(Section::PATTERNS, &part, Item::Pattern(copy));
            }
        });
        Ok(made)
    }
}
