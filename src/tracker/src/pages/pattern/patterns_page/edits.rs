// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Patterns page's edits: A makes a pattern in the cursor's group,
//! asking its kind and its name, and opens it; G moves a pattern to another group or a new one; on the row of tabs N
//! renames the group, C copies all of it and Bksp takes every pattern out of it; the + New tab makes a group, which shows
//! with only its + (New) row until a pattern is made in it. Renaming, copying and deleting a pattern are the list page's,
//! as on every list of named things. A dialog's answer puts the cursor on a row through the cursor request, by the row's
//! name: a pattern's, or the + (New) row's.

use llamatron_model::objects::naming::{copy_name, is_taken, new_name};
use llamatron_model::schema::tables::defaults::NEW_PATTERN_STEPS;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_strings::{errors, labels, messages, named, names};

use super::{PatternTab, PatternsPage, BUTTON_ROW};
use crate::dialogs::new_pattern::NewPatternDialog;
use crate::dialogs::{Answer, ChoiceDialog, ConfirmDialog, OpensOn, Pick, PromptDialog};
use crate::document::patterns::BlankPattern;
use crate::keybindings::PatternsPage as Keys;
use crate::page_core::app::App;
use crate::pages::list_page::choose_tab;
use crate::pages::pattern::open_pattern;
use crate::widgets::panels::dialog::Asks;

/// Choose the tab a pattern is in: its group's, or Ungrouped.
fn choose_tab_of(app: &mut App, name: &str) {
    let group = PatternsPage::group_of_pattern(app, name);
    let label = group.unwrap_or_else(|| labels::MSG_UNGROUPED.to_string());
    choose_tab(app, Keys::CLASS.name, &label);
}

/// Put the cursor on a pattern's row, choosing its group's tab.
fn cursor_on_pattern(app: &mut App, name: &str) {
    choose_tab_of(app, name);
    app.cursor_to(name);
}

/// A name asked for that no other thing of a list has.
struct UnusedName<'a> {
    title: &'a str,
    /// The name the prompt starts from.
    value: &'a str,
    taken: Vec<String>,
}

/// Ask for a name no other thing of a list has, and hand it on.
fn ask_unused_name(app: &mut App, asked: UnusedName<'_>, then: impl Fn(&mut App, &str) + 'static) {
    let UnusedName {
        title,
        value,
        taken,
    } = asked;
    let mut dialog = PromptDialog::new(title, value);
    dialog.max_length = Some(MAX_NAME_LENGTH as usize);
    let dialog = dialog.then(Box::new(move |app: &mut App, answer: &Answer| {
        hand_on_unused(app, answer, &taken, &then);
    }));
    app.show_dialog(Box::new(dialog));
}

/// Hand on a typed name, or refuse one that is empty or taken.
fn hand_on_unused(
    app: &mut App,
    answer: &Answer,
    taken: &[String],
    then: &impl Fn(&mut App, &str),
) {
    let Answer::Typed(text) = answer else {
        return;
    };
    let text = text.trim();
    if text.is_empty() || is_taken(text, taken) {
        app.refuse(errors::ERR_NAME_EMPTY_OR_IN_USE);
        return;
    }
    then(app, text);
}

/// How many steps a new pattern has: one bar of the current song, or 16 where a bar is not whole steps.
fn new_pattern_steps(app: &App) -> i64 {
    let bar = app.document.song().get_time_signature().bar_length()
        / app.document.get_setlist().get_step_size();
    if bar.denominator() == 1 {
        bar.numerator() as i64
    } else {
        NEW_PATTERN_STEPS
    }
}

impl PatternsPage {
    /// The groups made on the page that hold no pattern yet, shown beside the groups patterns are in.
    pub(super) fn groups_made_here(&self) -> Vec<String> {
        self.new_groups.borrow().clone()
    }

    /// The group whose tab is chosen, where one is.
    fn chosen_group(&self, app: &App) -> Option<String> {
        match self.chosen(app) {
            PatternTab::Group(group) => Some(group),
            _ => None,
        }
    }

    /// Ask what kind of pattern to make, a drum pattern or one written for a scale of so many notes, then its name, make it
    /// in the chosen tab's group and open it.
    pub(super) fn add(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let group = self.chosen_group(app);
        let made_here = self.new_groups.clone();
        let then = Box::new(
            move |app: &mut App, drum: bool, scale_length: Option<i64>| {
                let taken = app.document.names_of(Section::PATTERNS);
                let value = app
                    .document
                    .new_name(Section::PATTERNS, names::MSG_NEW_PATTERN_WORD);
                let (group, made_here) = (group.clone(), made_here.clone());
                let asked = UnusedName {
                    title: messages::MSG_NEW_PATTERN_PROMPT,
                    value: &value,
                    taken,
                };
                ask_unused_name(app, asked, move |app, text| {
                    let steps = new_pattern_steps(app);
                    let blank = BlankPattern {
                        name: text,
                        steps,
                        group: group.as_deref(),
                        drum,
                        scale_length,
                    };
                    if let Err(problem) = app.document.add_blank_pattern(&blank) {
                        app.refuse(&problem);
                        return;
                    }
                    made_here
                        .borrow_mut()
                        .retain(|made| Some(made) != group.as_ref());
                    cursor_on_pattern(app, text);
                    app.show_page(open_pattern(text));
                });
            },
        );
        app.show_dialog(Box::new(NewPatternDialog::new(then)));
        None
    }

    /// `G`: move the pattern under the cursor to another group, picked from the groups, or to a new one, the picker's last
    /// entry.
    pub(super) fn choose_group(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let name = row?;
        let groups = self.groups(app);
        let current = Self::group_of_pattern(app, name);
        let place = current
            .and_then(|current| groups.iter().position(|group| *group == current))
            .unwrap_or(0);
        let a_new_group: Option<String> = None;
        let mut picks = Vec::new();
        for group in &groups {
            picks.push(Pick::of(group, Some(group.clone())));
        }
        picks.push(Pick::of(labels::MSG_NEW_GROUP_BUTTON, a_new_group));
        let (name, made_here) = (name.to_string(), self.new_groups.clone());
        let moved = std::rc::Rc::new(move |app: &mut App, group: &str| {
            let (pattern, group) = (name.clone(), group.to_string());
            app.document.change_set(|setlist| {
                if let Some(held) = setlist.get_pattern_mut(&pattern) {
                    held.set_group(Some(&group));
                }
            });
            made_here.borrow_mut().retain(|made| *made != group);
            cursor_on_pattern(app, &name);
        });
        let all = groups;
        let dialog = ChoiceDialog::running(
            messages::MSG_GROUP_TITLE,
            picks,
            place,
            move |app: &mut App, group: &Option<String>| {
                if let Some(group) = group {
                    moved(app, group);
                    return;
                }
                let moved = moved.clone();
                let value = new_name(names::MSG_NEW_GROUP_WORD, &all);
                let asked = UnusedName {
                    title: messages::MSG_NEW_GROUP_PROMPT,
                    value: &value,
                    taken: all.clone(),
                };
                ask_unused_name(app, asked, move |app, text| moved(app, text));
            },
        );
        app.show_dialog(Box::new(dialog));
        None
    }

    /// Make a group, whose tab shows with only its + (New) row until a pattern is made in it.
    pub(super) fn new_group(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let groups = self.groups(app);
        let value = new_name(names::MSG_NEW_GROUP_WORD, &groups);
        let made_here = self.new_groups.clone();
        let asked = UnusedName {
            title: messages::MSG_NEW_GROUP_PROMPT,
            value: &value,
            taken: groups,
        };
        ask_unused_name(app, asked, move |app, text| {
            made_here.borrow_mut().push(text.to_string());
            choose_tab(app, Keys::CLASS.name, text);
            app.cursor_to(BUTTON_ROW);
        });
        None
    }

    /// `N` on a group's tab: ask for the group's new name, one no group has, for every pattern in it.
    pub(super) fn rename_group(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let group = self.chosen_group(app)?;
        let taken: Vec<String> = self
            .groups(app)
            .into_iter()
            .filter(|each| *each != group)
            .collect();
        let title = named(
            messages::MSG_RENAME_GROUP_PROMPT,
            &[(fill::NAME, group.as_str().into())],
        );
        let (old, made_here) = (group.clone(), self.new_groups.clone());
        let asked = UnusedName {
            title: &title,
            value: &group,
            taken,
        };
        ask_unused_name(app, asked, move |app, text| {
            if text == old {
                return;
            }
            for made in made_here
                .borrow_mut()
                .iter_mut()
                .filter(|made| **made == old)
            {
                *made = text.to_string();
            }
            app.document.rename_pattern_group(&old, text);
            choose_tab(app, Keys::CLASS.name, text);
        });
        None
    }

    /// Bksp on a group's tab: take every pattern out of the group after asking, deleting none; a group made here that holds
    /// none is simply gone.
    pub(super) fn ungroup(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let group = self.chosen_group(app)?;
        let title = named(
            messages::MSG_UNGROUP_TITLE,
            &[(fill::NAME, group.as_str().into())],
        );
        let lines = vec![messages::MSG_UNGROUP_QUESTION.to_string()];
        let made_here = self.new_groups.clone();
        let dialog = ConfirmDialog::new(&title, lines, OpensOn::Yes, Asks::ToConfirm).then(
            Box::new(move |app: &mut App, _: &Answer| {
                made_here.borrow_mut().retain(|made| *made != group);
                app.document.ungroup_patterns(&group);
                choose_tab(app, Keys::CLASS.name, labels::MSG_UNGROUPED);
            }),
        );
        app.show_dialog(Box::new(dialog));
        None
    }

    /// `C` on a group's tab: copy the whole group under a new name, asked for in a prompt that starts from the group's
    /// name counted up.
    pub(super) fn copy_group(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let group = self.chosen_group(app)?;
        let groups = self.groups(app);
        let title = named(
            messages::MSG_COPY_GROUP_TITLE,
            &[(fill::NAME, group.as_str().into())],
        );
        let value = copy_name(&group, &groups);
        let made_here = self.new_groups.clone();
        let asked = UnusedName {
            title: &title,
            value: &value,
            taken: groups,
        };
        ask_unused_name(app, asked, move |app, text| {
            let copies = match app.document.copy_pattern_group(&group, text) {
                Ok(copies) => copies,
                Err(problem) => return app.refuse(&problem),
            };
            if copies.is_empty() {
                made_here.borrow_mut().push(text.to_string());
            }
            app.say(&named(
                messages::MSG_GROUP_COPIED,
                &[(fill::NAME, text.into())],
            ));
            choose_tab(app, Keys::CLASS.name, text);
        });
        None
    }
}
