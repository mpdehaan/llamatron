// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The groups the set's patterns stand in, and the patterns added to them: what the groups are, an empty group added, a
//! pattern put in one or taken out, a group renamed or deleted with its patterns, a blank pattern added, and the
//! operations that ask for each.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionRequest;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::errors::ERR_NAME_RESERVED;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::legends::MSG_PATTERN_GROUP_WHAT;
use llamatron_strings::text::messages::{
    MSG_GROUP_USED_IN_CLIPS, MSG_NEW_GROUP_PROMPT, MSG_NEW_PATTERN_PROMPT, MSG_RENAME_GROUP_PROMPT,
};
use llamatron_strings::text::names::{MSG_NEW_GROUP_WORD, MSG_NEW_PATTERN_WORD};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_UNGROUPED};

use super::settings::EMPTY_PATTERN_GROUPS;
use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Check, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::fields::field_edits::copy_values_above;
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::naming::{check_name, name_order, new_name, rename_prompt, same_name};
use crate::objects::pattern::{Pattern, PatternContext, GROUP};
use crate::objects::setlist::uses::{clips_playing, counted};
use crate::objects::setlist::{self, Item, Setlist};
use crate::objects::song::{self, Song};
use crate::objects::track_type::TrackType;
use crate::pages::lists::ListGroupKind;

/// The steps a new pattern has where a bar is not a whole number of steps.
const NEW_PATTERN_STEPS: i64 = 16;

impl Setlist {
    /// The groups of patterns, by name, each once, in the order of names: those the patterns stand in and the empty
    /// ones.
    pub fn pattern_groups(&self) -> Vec<String> {
        let patterns = self.items(SetSectionWords::PATTERNS);
        let named = patterns.iter().filter_map(|(_, item)| group_of(item));
        let mut groups: Vec<String> = named.chain(self.empty_pattern_groups()).collect();
        groups.sort_by_key(|group| name_order(group));
        groups.dedup();
        groups
    }

    /// The groups no pattern stands in, in the order they were added.
    fn empty_pattern_groups(&self) -> Vec<String> {
        self.own(&EMPTY_PATTERN_GROUPS).unwrap_or_default()
    }

    /// Stores the groups no pattern stands in, the setting left out where there are none.
    fn store_empty_pattern_groups(&mut self, groups: Vec<String>) {
        self.put(&EMPTY_PATTERN_GROUPS, (!groups.is_empty()).then_some(groups));
    }

    /// Takes off the list of empty groups each group a pattern now stands in, which its patterns make from then on.
    pub(super) fn list_only_empty_groups(&mut self) {
        let mut groups = self.empty_pattern_groups();
        groups.retain(|group| self.patterns_in(Some(group)).is_empty());
        self.store_empty_pattern_groups(groups);
    }

    /// Adds a group no pattern stands in yet; refused, nothing added, where the name cannot be a new group's.
    pub fn add_pattern_group(&mut self, name: &str) -> Result<(), Refused> {
        check_group_name(name, &self.pattern_groups())?;
        let mut groups = self.empty_pattern_groups();
        groups.push(name.to_string());
        self.store_empty_pattern_groups(groups);
        Ok(())
    }

    /// The names of the patterns in a group, or in none, in the set's order.
    pub fn patterns_in(&self, group: Option<&str>) -> Vec<String> {
        let patterns = self.items(SetSectionWords::PATTERNS);
        let found = patterns.iter().filter(|(_, item)| group_of(item).as_deref() == group);
        found.map(|(name, _)| name.clone()).collect()
    }

    /// The group of the Patterns list a pattern stands in: its own group, else the group of those in none; none where
    /// the set has no pattern of the name.
    pub fn pattern_group(&self, name: &str) -> Option<ListGroupKind> {
        let own = self.pattern(name)?.own(&GROUP);
        Some(own.map_or(ListGroupKind::Ungrouped, ListGroupKind::Named))
    }

    /// Puts patterns in a group, made by putting them there, or, for none, takes them out of theirs.
    pub fn put_in_group(&mut self, names: &[String], group: Option<&str>) {
        for name in names {
            if let Some(pattern) = self.pattern_mut(name) {
                pattern.put(&GROUP, group.map(str::to_string));
            }
        }
        self.list_only_empty_groups();
    }

    /// Renames a group: every pattern of it moved into the group under its new name, or, for an empty group, the group
    /// itself.
    pub fn rename_pattern_group(&mut self, old: &str, new: &str) {
        let names = self.patterns_in(Some(old));
        self.put_in_group(&names, Some(new));
        let renamed = self
            .empty_pattern_groups()
            .into_iter()
            .map(|group| if group == old { new.to_string() } else { group })
            .collect();
        self.store_empty_pattern_groups(renamed);
    }

    /// Deletes a group and every pattern in it; refused, at the pattern it stopped at, where a pattern cannot be
    /// deleted.
    pub fn delete_pattern_group(&mut self, group: &str) -> Result<(), Refused> {
        for name in self.patterns_in(Some(group)) {
            let delete = ListActionRequest::Delete { name: &name };
            self.perform(SetSectionWords::PATTERNS, delete)?;
        }
        let mut groups = self.empty_pattern_groups();
        groups.retain(|each| each != group);
        self.store_empty_pattern_groups(groups);
        Ok(())
    }

    /// Adds a pattern; refused, nothing added, where a pattern has its name or the set would name something it does not
    /// contain.
    pub fn add_pattern(&mut self, name: &str, pattern: Pattern) -> Result<(), Refused> {
        let mut changed = self.clone();
        changed.add_item(SetSectionWords::PATTERNS, name, Item::Pattern(pattern))?;
        changed.check_references()?;
        changed.list_only_empty_groups();
        *self = changed;
        Ok(())
    }

    /// The steps a new pattern of a song has: a bar's worth at the set's step size, else, where a bar is not a whole
    /// number of steps, a fixed count.
    fn new_pattern_steps(&self, song: &Song) -> i64 {
        let bar = song.get(&song::TIME_SIGNATURE).bar_length() / self.get(&setlist::STEP_SIZE);
        let whole = (bar.denominator() == 1).then(|| i64::try_from(bar.numerator()).ok());
        whole.flatten().unwrap_or(NEW_PATTERN_STEPS)
    }
}

/// Adds a blank pattern as long as a bar of the current song, with the values that a new pattern copies from the set
/// and the song.
pub(crate) fn add_new_pattern(
    scope: &mut EditScope<'_>,
    name: &str,
    group: Option<&str>,
    kind: TrackType,
) -> Result<(), Refused> {
    let Some(read) = scope.read_scope() else { return Ok(()) };
    let steps = read.setlist().new_pattern_steps(read.song());
    let mut pattern = Pattern::blank_of_kind(steps, group, kind)?;
    copy_values_above(&mut pattern, &PatternContext { scope: read, name })?;
    scope.setlist.add_pattern(name, pattern)
}

/// The group of a pattern, where it has one; none for any other item.
fn group_of(item: &Item) -> Option<String> {
    match item {
        Item::Pattern(pattern) => pattern.own(&GROUP),
        _ => None,
    }
}

/// Add a pattern, in no group: its name asked, a new one first; its page then opened.
pub static ADD_PATTERN: Operation =
    Operation::asks_once(ActionTitle::ADD, new_pattern_box, Change::Edit(add_pattern));

/// Add Group: a new group's name asked, a name new to the groups first; the group made empty, the patterns left as
/// they are.
pub static ADD_GROUP: Operation =
    Operation::asks_once(ActionTitle::ADD_GROUP, new_group_box, Change::Edit(add_group));

/// A pattern dropped on a group, put in the group its answer names, or, for ungrouped, taken out of its own.
pub static PUT_IN_GROUP: Operation =
    Operation::immediate(ActionTitle::GROUP, Change::Edit(put_in_group));

/// Refused where a name cannot be a new group's: the name of the patterns in no group's heading, whatever its
/// capitals, or a name a name check refuses among the groups taken.
fn check_group_name(name: &str, taken: &[String]) -> Result<(), Refused> {
    if same_name(name, MSG_WINDOW_UNGROUPED) {
        return Err(Refused::said(named(ERR_NAME_RESERVED, &[(fill::NAME, name.into())])));
    }
    check_name(name, taken)
}

/// The answer to PUT_IN_GROUP that puts a pattern in a group of the Patterns list, or, for the group of those in none, takes it
/// out of its own; none for the group it stands in already and for no such pattern.
pub fn joining_answer(setlist: &Setlist, pattern: &str, group: &ListGroupKind) -> Option<Answer> {
    if setlist.pattern_group(pattern)? == *group {
        return None;
    }
    match group {
        ListGroupKind::Named(name) => Some(Answer::Name(name.clone())),
        ListGroupKind::Ungrouped => Some(Answer::Word(MSG_WINDOW_UNGROUPED)),
    }
}

/// Rename group: the new name asked, its own first; the list's cursor then on its heading.
pub static RENAME_GROUP: Operation =
    Operation::asks_once(ActionTitle::RENAME_GROUP, rename_group_box, Change::Edit(rename_group));

/// Delete group: asked first, warning of the clips its patterns play in; then every pattern of the group is deleted,
/// each taken out of the clips that play it.
pub static DELETE_GROUP: Operation = Operation::asks_once(
    ActionTitle::DELETE_GROUP,
    delete_group_question,
    Change::Edit(delete_group),
);

/// The group a request acts on, by its name; none for a request of anything else.
fn group(request: &Request) -> Option<&str> {
    match &request.target {
        Target::Group(group) => Some(group),
        _ => None,
    }
}

/// The name a request's box was answered with, trimmed.
fn typed(request: &Request) -> Option<&str> {
    request.answers.iter().find_map(|answer| match answer {
        Answer::Text(text) => Some(text.trim()),
        _ => None,
    })
}

/// A box asking a name under a title, a first name in it.
fn name_box(title: String, first_text: String) -> Option<Dialog> {
    Some(Dialog::text_input(title, first_text, Check::Name))
}

/// The new pattern's name asked, a name new to the set's patterns first.
fn new_pattern_box(scope: ReadScope<'_>, _: &Target) -> Result<Option<Dialog>, Refused> {
    let name = scope.setlist().new_name(SetSectionWords::PATTERNS, MSG_NEW_PATTERN_WORD);
    Ok(name_box(MSG_NEW_PATTERN_PROMPT.to_string(), name))
}

/// A blank pattern of the name typed added in no group, as long as a bar of the song; its row then opened.
fn add_pattern(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(name) = typed(request) else {
        return Ok(Outcome::default());
    };
    check_name(name, &scope.setlist.names_of(SetSectionWords::PATTERNS))?;
    add_new_pattern(scope, name, None, TrackType::Normal)?;
    Ok(Outcome::at(FocusAfter::NewRow(name.to_string())))
}

/// The pattern a request of a list's item acts on, by its name.
fn listed_pattern(request: &Request) -> Option<&str> {
    match &request.target {
        Target::Listed {
            item: ListedItem::Named { section: SetSectionWords::PATTERNS, name },
            ..
        } => Some(name),
        _ => None,
    }
}

/// The new group's name asked, a name new to the groups first.
fn new_group_box(scope: ReadScope<'_>, _: &Target) -> Result<Option<Dialog>, Refused> {
    let name = new_name(MSG_NEW_GROUP_WORD, &scope.setlist().pattern_groups());
    Ok(name_box(MSG_NEW_GROUP_PROMPT.to_string(), name))
}

/// An empty group of the name typed added, refused where the name cannot be a new group's; the list's cursor then on
/// its heading.
fn add_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(name) = typed(request) else { return Ok(Outcome::default()) };
    scope.setlist.add_pattern_group(name)?;
    Ok(Outcome::at(FocusAfter::GroupHeading(name.to_string())))
}

/// The pattern put in the group its answer names, or, for any other answer, taken out of its group; the list's cursor
/// then on the pattern.
fn put_in_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(pattern) = listed_pattern(request) else { return Ok(Outcome::default()) };
    let group = match request.answers.as_slice() {
        [Answer::Name(group)] => Some(group.as_str()),
        _ => None,
    };
    scope.setlist.put_in_group(&[pattern.to_string()], group);
    Ok(Outcome::at(FocusAfter::SidebarRow(pattern.to_string())))
}

/// The group's new name asked, its own first.
fn rename_group_box(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Group(group) = target else { return Ok(None) };
    Ok(name_box(rename_prompt(MSG_RENAME_GROUP_PROMPT, group), group.clone()))
}

/// Whether to delete the group and every pattern in it, with a warning of how many clips play them where any does.
fn delete_group_question(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Group(group) = target else { return Ok(None) };
    let setlist = scope.setlist();
    let clips = clips_playing(setlist, &setlist.patterns_in(Some(group)));
    let what = named(MSG_PATTERN_GROUP_WHAT, &[(fill::NAME, group.as_str().into())]);
    let warning = (clips > 0).then(|| counted(clips, MSG_GROUP_USED_IN_CLIPS));
    let warnings = warning.into_iter().collect();
    Ok(Some(Dialog::deletion(ActionTitle::DELETE_GROUP, &what, warnings)))
}

/// Every pattern of the group deleted, each taken out of the clips that play it.
fn delete_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(group) = group(request) else { return Ok(Outcome::default()) };
    scope.setlist.delete_pattern_group(group)?;
    Ok(Outcome::default())
}

/// The group renamed by the name typed, refused where another group has it or a new group could not take it; the
/// list's cursor then on its heading.
/// Nothing for the name it has.
fn rename_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(group), Some(new)) = (group(request), typed(request)) else {
        return Ok(Outcome::default());
    };
    if new == group {
        return Ok(Outcome::default());
    }
    let mut others = scope.setlist.pattern_groups();
    others.retain(|each| each != group);
    check_group_name(new, &others)?;
    scope.setlist.rename_pattern_group(group, new);
    Ok(Outcome::at(FocusAfter::GroupHeading(new.to_string())))
}
