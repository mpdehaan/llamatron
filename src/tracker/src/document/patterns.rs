// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds, copies, groups, replaces and splits patterns.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::instrument_previews::preview_instrument;
use llamatron_model::objects::naming::{new_name, split_trailing_number, unique_name};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::file_format::{PatternSetting, Section};
use llamatron_names::fill;
use llamatron_strings::{errors, named, names};

use crate::document::Document;

pub struct BlankPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
    pub group: Option<&'a str>,
    pub kind: TrackKind,
    pub scale_length: Option<i64>,
}

impl Document {
    pub fn add_blank_pattern(&mut self, blank: &BlankPattern<'_>) -> Result<(), String> {
        let BlankPattern {
            name,
            steps,
            group,
            kind,
            scale_length,
        } = *blank;
        let pattern = edits::blank_pattern(steps, group, kind, scale_length);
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

    pub fn patterns_in_group(&self, group: Option<&str>) -> Vec<String> {
        self.setlist()
            .items(Section::PATTERNS)
            .iter()
            .filter_map(|(name, item)| match item {
                Item::Pattern(pattern) => {
                    let pattern_group = pattern
                        .stored_value(PatternSetting::GROUP)
                        .and_then(Data::as_str);
                    (pattern_group == group).then(|| name.clone())
                }
                _ => None,
            })
            .collect()
    }

    fn set_groups(&mut self, names: &[String], group: Option<&str>) {
        self.change_set(|setlist| {
            for name in names {
                if let Some(pattern) = setlist.pattern_mut(name) {
                    pattern.set_group(group);
                }
            }
        });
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
        let max_length = MAX_NAME_LENGTH as usize;
        if let Some((_, long)) = names
            .iter()
            .find(|(_, copied)| copied.chars().count() > max_length)
        {
            return Err(named(
                errors::ERR_GROUP_COPY_NAME_TOO_LONG,
                &[
                    (fill::NAME, long.as_str().into()),
                    (fill::MOST, max_length.into()),
                ],
            ));
        }
        let setlist = self.setlist();
        let copies: Vec<(String, Pattern)> = names
            .iter()
            .filter_map(|(name, copied)| {
                let mut copy = setlist.pattern(name)?.clone();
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
            copy.set_group(None);
            self.change_set(|setlist| {
                if let Some(held) = setlist.instrument_mut(instrument) {
                    held.set_preview(copy, scale);
                }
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
            named(
                errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
                &[(fill::NAME, name.into())],
            )
        })?;
        let count = pattern.step_count() as usize;
        let starts: Vec<usize> = (0..count).step_by(steps.max(1)).collect();
        let word = named(names::MSG_SPLIT_BASE, &[(fill::NAME, name.into())]);
        let first = split_trailing_number(&new_name(&word, &self.names_taken(Section::PATTERNS)))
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
        if let Some(long) = part_names
            .iter()
            .find(|part| part.chars().count() > max_length)
        {
            return Err(named(
                errors::ERR_GROUP_COPY_NAME_TOO_LONG,
                &[
                    (fill::NAME, long.as_str().into()),
                    (fill::MOST, max_length.into()),
                ],
            ));
        }
        let mut parts = Vec::new();
        for (part, start) in part_names.iter().zip(&starts) {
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
        Ok(part_names)
    }
}
