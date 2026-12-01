// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Patterns page's edits: A makes a pattern in the cursor's group,
//! asking its kind and its name, and opens it; N renames a pattern, C copies it, G moves it to another group or a new one
//! and Bksp deletes it once nothing uses it; on the row of tabs N renames the group, C copies all of it and Bksp takes
//! every pattern out of it; the + New tab makes a group, which shows with only its + (New) row until a pattern is made in
//! it. A dialog's answer puts the cursor through the cursor request, as a pattern's name or a group's + (New) row.

use llamatron_model::objects::naming::{copy_name, is_taken, new_name};
use llamatron_model::schema::tables::defaults::NEW_PATTERN_STEPS;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, labels, legends, messages, named, names};

use super::{Listed, PatternTab, PatternsPage};
use crate::dialogs::new_pattern::NewPatternDialog;
use crate::dialogs::rename::ask_rename;
use crate::dialogs::{Answer, ChoiceDialog, ConfirmDialog, OpensOn, PromptDialog};
use crate::keybindings::PatternsPage as Keys;
use crate::pages::list_page::delete_after_checks;
use crate::pages::pattern::open_pattern;
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::widgets::controls::list_cursor::ListRows;
use crate::widgets::panels::dialog::Asks;

/// How the cursor request names a pattern's row, and a group's + (New) row.
const PATTERN_ROW: &str = "pattern:";
const NEW_PATTERN_ROW: &str = "new:";
/// The key the page's chosen tab is kept under for the session.
const PAGE: &str = "PatternsPage";

/// Choose the tab a pattern is in: its group's, or Ungrouped.
fn choose_tab_of(app: &mut App, name: &str) {
    let group = app
        .document
        .get_setlist()
        .get_pattern(name)
        .and_then(|pattern| pattern.get_written(file_format::PatternSetting::GROUP))
        .and_then(|group| group.as_str())
        .map(str::to_string);
    let label = group.unwrap_or_else(|| labels::MSG_UNGROUPED.to_string());
    app.session.chosen_tabs.insert(PAGE.to_string(), label);
}

/// Choose a tab by the label it shows.
fn choose_tab(app: &mut App, label: &str) {
    app.session
        .chosen_tabs
        .insert(PAGE.to_string(), label.to_string());
}

/// Put the cursor on a pattern's row, choosing its group's tab.
fn cursor_on_pattern(app: &mut App, name: &str) {
    choose_tab_of(app, name);
    app.cursor_to(&format!("{PATTERN_ROW}{name}"));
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

    /// Put the cursor where a dialog's answer said: a pattern's row, or a group's + (New) row.
    pub(super) fn put_cursor_at(&mut self, app: &App, row: &str) {
        let wanted = if let Some(name) = row.strip_prefix(PATTERN_ROW) {
            Listed::Pattern(name.to_string())
        } else if let Some(group) = row.strip_prefix(NEW_PATTERN_ROW) {
            Listed::NewPattern(group.to_string())
        } else {
            return;
        };
        self.on_tabs = false;
        if let Some(found) = self
            .rows(app)
            .iter()
            .position(|(listed, _)| *listed == wanted)
        {
            self.list.set_place(found);
        }
    }

    /// ENTER at the end of a search: the cursor stays on the pattern found, its group's tab chosen.
    pub(super) fn keep_found(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let found = self.listed(app);
        let names = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count: names.len(),
        };
        self.list.press(item, key, rows);
        if let Listed::Pattern(name) = found {
            choose_tab_of(app, &name);
            self.put_cursor_at(app, &format!("{PATTERN_ROW}{name}"));
        }
    }

    /// Do what a key that edits the patterns or their groups does, and say whether the key was one.
    pub(super) fn press_edit(&mut self, app: &mut App, item: &KeyItem) -> bool {
        if self.on_tabs {
            return self.press_on_tab(app, item);
        }
        match self.listed(app) {
            Listed::Pattern(name) => self.press_on_pattern(app, item, &name),
            Listed::NewPattern(_) if item.is(&Keys::NEW_PATTERN) || item.is(&Keys::ADD) => {
                self.add(app);
                true
            }
            Listed::NewGroup if item.is(&Keys::NEW_GROUP) => {
                self.new_group(app);
                true
            }
            _ => false,
        }
    }

    /// The keys on the row of tabs: a group's rename, copy, ungroup and add, and the New tab's new group.
    fn press_on_tab(&mut self, app: &mut App, item: &KeyItem) -> bool {
        let group = match self.chosen(app) {
            PatternTab::Group(group) => group,
            PatternTab::New if item.is(&Keys::NEW_GROUP) => {
                self.new_group(app);
                return true;
            }
            _ => return false,
        };
        if item.is(&Keys::RENAME) {
            self.rename_group(app, &group);
        } else if item.is(&Keys::COPY) {
            self.copy_group(app, &group);
        } else if item.is(&Keys::UNGROUP) {
            self.ungroup(app, &group);
        } else if item.is(&Keys::ADD) {
            self.add(app);
        } else {
            return false;
        }
        true
    }

    /// The keys on a pattern's row: rename, copy, delete, group and add.
    fn press_on_pattern(&mut self, app: &mut App, item: &KeyItem, name: &str) -> bool {
        if item.is(&Keys::RENAME) {
            let prompt = messages::MSG_RENAME_PATTERN_PROMPT;
            ask_rename(app, Section::PATTERNS, name, prompt);
        } else if item.is(&Keys::COPY) {
            self.copy_pattern(app, name);
        } else if item.is(&Keys::DELETE) {
            let what = legends::MSG_PATTERN_WHAT;
            delete_after_checks(app, Section::PATTERNS, what, name);
        } else if item.is(&Keys::GROUP) {
            self.choose_group(app, name);
        } else if item.is(&Keys::ADD) {
            self.add(app);
        } else {
            return false;
        }
        true
    }

    /// Copy a pattern under a new name, saying which, and put the cursor on the copy.
    fn copy_pattern(&mut self, app: &mut App, name: &str) {
        let new = match app.document.copy_named(Section::PATTERNS, name) {
            Ok(new) => new,
            Err(problem) => {
                app.refuse(&problem);
                return;
            }
        };
        app.say(&named(
            messages::MSG_COPIED_TO,
            &[(fill::NAME, new.as_str().into())],
        ));
        let copy = Listed::Pattern(new);
        if let Some(found) = self
            .rows(app)
            .iter()
            .position(|(listed, _)| *listed == copy)
        {
            self.list.set_place(found);
        }
    }

    /// Ask what kind of pattern to make, a drum pattern or one written for a scale of so many notes, then its name, make it
    /// in the cursor's group and open it.
    fn add(&self, app: &mut App) {
        let group = match self.chosen(app) {
            PatternTab::Group(group) => Some(group),
            _ => None,
        };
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
                    if let Err(problem) = app.document.add_blank_pattern(
                        text,
                        steps,
                        group.as_deref(),
                        drum,
                        scale_length,
                    ) {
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
    }

    /// Move a pattern to another group, picked from the groups, or to a new one, the picker's last entry.
    fn choose_group(&self, app: &mut App, name: &str) {
        let groups = self.groups(app);
        let current = app
            .document
            .get_setlist()
            .get_pattern(name)
            .and_then(|pattern| pattern.get_written(file_format::PatternSetting::GROUP))
            .and_then(|group| group.as_str())
            .map(str::to_string);
        let place = current
            .and_then(|current| groups.iter().position(|group| *group == current))
            .unwrap_or(0);
        let mut options = groups.clone();
        options.push(labels::MSG_NEW_GROUP_BUTTON.to_string());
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
        let mut dialog = ChoiceDialog::new(messages::MSG_GROUP_TITLE, options, place);
        let all = groups.clone();
        dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
            let Answer::Chosen(chosen) = answer else {
                return;
            };
            if *chosen < groups.len() {
                moved(app, &groups[*chosen]);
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
        }));
        app.show_dialog(Box::new(dialog));
    }

    /// Make a group, whose tab shows with only its + (New) row until a pattern is made in it.
    fn new_group(&self, app: &mut App) {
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
            choose_tab(app, text);
            app.cursor_to(&format!("{NEW_PATTERN_ROW}{text}"));
        });
    }

    /// Ask for the group's new name, one no group has, for every pattern in it.
    fn rename_group(&self, app: &mut App, group: &str) {
        let taken: Vec<String> = self
            .groups(app)
            .into_iter()
            .filter(|each| each != group)
            .collect();
        let title = named(
            messages::MSG_RENAME_GROUP_PROMPT,
            &[(fill::NAME, group.into())],
        );
        let (old, made_here) = (group.to_string(), self.new_groups.clone());
        let asked = UnusedName {
            title: &title,
            value: group,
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
            choose_tab(app, text);
        });
    }

    /// Take every pattern out of the group after asking, deleting none; a group made here that holds none is simply gone.
    fn ungroup(&self, app: &mut App, group: &str) {
        let title = named(messages::MSG_UNGROUP_TITLE, &[(fill::NAME, group.into())]);
        let lines = vec![messages::MSG_UNGROUP_QUESTION.to_string()];
        let (group, made_here) = (group.to_string(), self.new_groups.clone());
        let dialog = ConfirmDialog::new(&title, lines, OpensOn::Yes, Asks::ToConfirm).then(
            Box::new(move |app: &mut App, _: &Answer| {
                made_here.borrow_mut().retain(|made| *made != group);
                app.document.ungroup_patterns(&group);
                choose_tab(app, labels::MSG_UNGROUPED);
            }),
        );
        app.show_dialog(Box::new(dialog));
    }

    /// Copy the whole group under a new name, asked for in a prompt that starts from the group's name counted up.
    fn copy_group(&self, app: &mut App, group: &str) {
        let groups = self.groups(app);
        let title = named(
            messages::MSG_COPY_GROUP_TITLE,
            &[(fill::NAME, group.into())],
        );
        let value = copy_name(group, &groups);
        let (group, made_here) = (group.to_string(), self.new_groups.clone());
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
            choose_tab(app, text);
        });
    }
}
