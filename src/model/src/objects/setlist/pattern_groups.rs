// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The groups the set's patterns stand in, and the patterns added to them: what the groups are, a pattern put in one or
//! taken out, a group renamed or copied, a blank pattern added, and the operations that ask for each.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::MSG_NEW_GROUP_BUTTON;
use llamatron_strings::text::messages::{
    MSG_COPY_GROUP_TITLE, MSG_GROUP_COPIED, MSG_GROUP_TITLE, MSG_NEW_GROUP_PROMPT,
    MSG_NEW_PATTERN_PROMPT, MSG_RENAME_GROUP_PROMPT,
};
use llamatron_strings::text::names::{MSG_NEW_GROUP_WORD, MSG_NEW_PATTERN_WORD};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_UNGROUPED};
use llamatron_strings::{errors, named};

use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Check, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome, Status};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::naming::{
    check_name, copy_name, name_order, new_name, unique_name, MAX_NAME_LENGTH,
};
use crate::objects::pattern::{Pattern, GROUP};
use crate::objects::setlist::{self, Item, Setlist};
use crate::objects::song::{self, Song};
use crate::objects::track_type::TrackType;
use crate::pages::lists::ListGroupKind;

/// The steps a new pattern has where a bar is not a whole number of steps.
const NEW_PATTERN_STEPS: i64 = 16;

/// A blank pattern to add: its name, its steps, its group where it has one, and the kind of track it is for.
pub struct BlankPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
    pub group: Option<&'a str>,
    pub kind: TrackType,
}

impl Setlist {
    /// The groups the patterns stand in, by name, each once, in the order of names.
    pub fn pattern_groups(&self) -> Vec<String> {
        let patterns = self.items(SetSectionWords::PATTERNS);
        let mut groups: Vec<String> =
            patterns.iter().filter_map(|(_, item)| group_of(item)).collect();
        groups.sort_by_key(|group| name_order(group));
        groups.dedup();
        groups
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
    }

    /// Moves every pattern of a group into the group under its new name.
    pub fn rename_pattern_group(&mut self, old: &str, new: &str) {
        let names = self.patterns_in(Some(old));
        self.put_in_group(&names, Some(new));
    }

    /// Copies every pattern of a group into a group of a new name, each copy named from its own name with the group's
    /// new name in place of the old at its start, else in front of it; refused, nothing copied, where a copy's name
    /// would be too long.
    pub fn copy_pattern_group(&mut self, group: &str, new: &str) -> Result<(), Refused> {
        let mut taken = self.names_taken(SetSectionWords::PATTERNS);
        let mut copies = Vec::new();
        for name in self.patterns_in(Some(group)) {
            let base = if name.to_lowercase().starts_with(&group.to_lowercase()) {
                format!("{new}{}", &name[group.len()..])
            } else {
                format!("{new}_{name}")
            };
            let copied = unique_name(&base, &taken);
            taken.push(copied.clone());
            copies.push((name, copied));
        }
        let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
        if let Some((_, long)) = copies.iter().find(|(_, copied)| copied.chars().count() > most) {
            let words = [(fill::NAME, long.as_str().into()), (fill::MOST, most.into())];
            return Err(Refused::said(named(errors::ERR_GROUP_COPY_NAME_TOO_LONG, &words)));
        }
        let mut changed = self.clone();
        for (name, copied) in &copies {
            if let Some(mut copy) = self.pattern(name).cloned() {
                copy.put(&GROUP, Some(new.to_string()));
                changed.add_item(SetSectionWords::PATTERNS, copied, Item::Pattern(copy))?;
            }
        }
        *self = changed;
        Ok(())
    }

    /// Adds a blank pattern; refused, nothing added, where a pattern has its name or the set would name something it
    /// does not hold.
    pub fn add_blank_pattern(&mut self, blank: &BlankPattern<'_>) -> Result<(), Refused> {
        let BlankPattern { name, steps, group, kind } = *blank;
        let pattern = Pattern::blank_of_kind(steps, group, kind)?;
        let mut changed = self.clone();
        changed.add_item(SetSectionWords::PATTERNS, name, Item::Pattern(pattern))?;
        changed.check_references().map_err(Refused::said)?;
        *self = changed;
        Ok(())
    }

    /// The steps a new pattern of a song has: a bar's worth at the set's step size, else, where a bar is not a whole
    /// number of steps, a fixed count.
    pub fn new_pattern_steps(&self, song: &Song) -> i64 {
        let bar = song.get(&song::TIME_SIGNATURE).bar_length() / self.get(&setlist::STEP_SIZE);
        let whole = (bar.denominator() == 1).then(|| i64::try_from(bar.numerator()).ok());
        whole.flatten().unwrap_or(NEW_PATTERN_STEPS)
    }
}

/// The group of a pattern, where it has one; none for any other item.
fn group_of(item: &Item) -> Option<String> {
    match item {
        Item::Pattern(pattern) => pattern.own(&GROUP),
        _ => None,
    }
}

/// Add a pattern to the group a list shows, or to none: its name asked, a new one first; its page then opened.
pub static ADD_PATTERN: Operation =
    Operation::asks_once(ActionTitle::ADD, new_pattern_box, Change::Edit(add_pattern));

/// Group, of a pattern: the group chosen, none first, then each group, then a new one by the name asked.
pub static PUT_IN_GROUP: Operation =
    Operation::asks_each(ActionTitle::GROUP, group_prompt, Change::Edit(put_in_group));

/// The answer to Group that puts a pattern in a group of the Patterns list, or, for the group of those in none, takes it
/// out of its own; none for the group of every pattern, for the group it stands in already and for no such pattern.
pub fn joining_answer(setlist: &Setlist, pattern: &str, group: &ListGroupKind) -> Option<Answer> {
    if setlist.pattern_group(pattern)? == *group {
        return None;
    }
    match group {
        ListGroupKind::Named(name) => Some(Answer::Name(name.clone())),
        ListGroupKind::Ungrouped => Some(Answer::Word(MSG_WINDOW_UNGROUPED)),
        ListGroupKind::Every => None,
    }
}

/// Rename group: the new name asked, its own first; the list then showing it.
pub static RENAME_GROUP: Operation =
    Operation::asks_once(ActionTitle::RENAME_GROUP, rename_group_box, Change::Edit(rename_group));

/// Copy group: the copy's name asked, one made from its own first; the list then showing the copy.
pub static COPY_GROUP: Operation =
    Operation::asks_once(ActionTitle::COPY_GROUP, copy_group_box, Change::Edit(copy_group));

/// The group a request acts on, or none for the patterns in no group; none for a request of anything else.
fn group(request: &Request) -> Option<Option<&str>> {
    match &request.target {
        Target::Group(group) => Some(group.as_deref()),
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

/// A blank pattern of the name typed added to the group, as long as a bar of the song; its row then opened.
fn add_pattern(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(group), Some(name)) = (group(request), typed(request)) else {
        return Ok(Outcome::default());
    };
    check_name(name, &scope.setlist.names_taken(SetSectionWords::PATTERNS))?;
    let steps = scope
        .read_scope()
        .map_or(NEW_PATTERN_STEPS, |read| read.setlist().new_pattern_steps(read.song()));
    let blank = BlankPattern { name, steps, group, kind: TrackType::Normal };
    scope.setlist.add_blank_pattern(&blank)?;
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

/// First the group chosen, the cursor on the pattern's own: no group, each group, a new group; then, for a new group,
/// its name asked, a name new to the groups first.
fn group_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Dialog>, Refused> {
    let Some(pattern) = listed_pattern(request) else { return Ok(None) };
    let groups = scope.setlist().pattern_groups();
    match request.answers.as_slice() {
        [] => {
            let own = scope.setlist().pattern(pattern).and_then(|pattern| pattern.own(&GROUP));
            let current =
                groups.iter().position(|each| Some(each) == own.as_ref()).map_or(0, |at| at + 1);
            let named_rows = groups
                .into_iter()
                .map(|group| ChoiceRow { cells: vec![group.clone()], answer: Answer::Name(group) });
            let word_row = |word: &'static str| ChoiceRow {
                cells: vec![word.to_string()],
                answer: Answer::Word(word),
            };
            let rows = [
                vec![word_row(MSG_WINDOW_UNGROUPED)],
                named_rows.collect(),
                vec![word_row(MSG_NEW_GROUP_BUTTON)],
            ];
            Ok(Some(Dialog::choice(MSG_GROUP_TITLE, rows.concat()).with_current(current)))
        }
        [Answer::Word(MSG_NEW_GROUP_BUTTON)] => {
            let name = new_name(MSG_NEW_GROUP_WORD, &groups);
            Ok(name_box(MSG_NEW_GROUP_PROMPT.to_string(), name))
        }
        _ => Ok(None),
    }
}

/// The pattern taken out of its group, or put in the group chosen, or in a new group by the name typed, refused where
/// the name cannot be taken; the list then showing the group, the cursor on the pattern.
fn put_in_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(pattern) = listed_pattern(request) else { return Ok(Outcome::default()) };
    let group = match request.answers.as_slice() {
        [Answer::Name(group)] => Some(group.as_str()),
        [Answer::Word(MSG_NEW_GROUP_BUTTON), Answer::Text(typed)] => {
            let typed = typed.trim();
            check_name(typed, &scope.setlist.pattern_groups())?;
            Some(typed)
        }
        _ => None,
    };
    scope.setlist.put_in_group(&[pattern.to_string()], group);
    let group = group.map(str::to_string);
    Ok(Outcome::at(FocusAfter::PatternGroup { group, pattern: Some(pattern.to_string()) }))
}

/// The group's new name asked, its own first.
fn rename_group_box(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Group(Some(group)) = target else { return Ok(None) };
    let title = named(MSG_RENAME_GROUP_PROMPT, &[(fill::NAME, group.as_str().into())]);
    Ok(name_box(title, group.clone()))
}

/// The group renamed by the name typed, refused where another group has it; the list then showing it. Nothing for the
/// name it has.
fn rename_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(Some(group)), Some(new)) = (group(request), typed(request)) else {
        return Ok(Outcome::default());
    };
    if new == group {
        return Ok(Outcome::default());
    }
    let mut others = scope.setlist.pattern_groups();
    others.retain(|each| each != group);
    check_name(new, &others)?;
    scope.setlist.rename_pattern_group(group, new);
    Ok(Outcome::at(FocusAfter::PatternGroup { group: Some(new.to_string()), pattern: None }))
}

/// The copy's name asked, one made from the group's own first.
fn copy_group_box(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Group(Some(group)) = target else { return Ok(None) };
    let title = named(MSG_COPY_GROUP_TITLE, &[(fill::NAME, group.as_str().into())]);
    Ok(name_box(title, copy_name(group, &scope.setlist().pattern_groups())))
}

/// The group's patterns copied into a group of the name typed, refused where a group has it; the list then showing the
/// copy, the status saying so.
fn copy_group(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(Some(group)), Some(new)) = (group(request), typed(request)) else {
        return Ok(Outcome::default());
    };
    check_name(new, &scope.setlist.pattern_groups())?;
    scope.setlist.copy_pattern_group(group, new)?;
    let told = named(MSG_GROUP_COPIED, &[(fill::NAME, new.into())]);
    Ok(Outcome {
        status: Some(Status::Told(told)),
        ..Outcome::at(FocusAfter::PatternGroup { group: Some(new.to_string()), pattern: None })
    })
}
