// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renames, copies, deletes, sorts and moves the items of a list page.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_session::document::list_edits::{Deletion, ItemWords};
use llamatron_strings::{errors, messages};

use super::{binding_of, ListPage, ListPageContent, RowSource};
use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{ConfirmDialog, DefaultAnswer, MessageDialog};
use crate::keybindings::ListPage as Keys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::StepWay;
use crate::page_core::move_mode::say_carried;
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

/// Deletes an item once asked, unless the set refuses it or something uses it where that refuses the deletion.
fn delete_after_checks(app: &mut App, words: &ItemWords, name: &str) {
    let (question, lines) = match app.session.document.deletion(words, name) {
        Deletion::Refused(refusal) => return app.refuse(&refusal),
        Deletion::StillUsed(lines) => {
            let refusal = MessageDialog::new(errors::ERR_CANT_DELETE_TITLE, lines);
            return app.show_dialog(Box::new(refusal));
        }
        Deletion::Asked { question, lines } => (question, lines),
    };
    let (section, name) = (words.section, name.to_string());
    let confirm = ConfirmDialog::new(&question, lines, DefaultAnswer::Yes, TitleKind::Delete).then(
        move |app: &mut App| {
            if let Err(problem) = app.session.document.delete_named(section, &name) {
                app.refuse(&problem);
            }
        },
    );
    app.show_dialog(Box::new(confirm));
}

impl<L: ListPageContent> ListPage<L> {
    pub(super) fn press_shared(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if self.move_mode.is_carrying() {
            self.press_moving(app, item, key);
            return true;
        }
        let Some(name) = self.current(app) else {
            return false;
        };
        let offered = self.listing.shared_keys(app, &name);
        let Some(action) = offered.into_iter().find(|action| item.is(binding_of(*action))) else {
            return false;
        };
        self.act_shared(app, action, &name);
        true
    }

    fn act_shared(&mut self, app: &mut App, action: ListActionKind, name: &str) {
        if let ListActionKind::Move = action {
            self.pick_up(app);
            return;
        }
        let Some(words) = self.listing.words_of(app, name) else {
            return;
        };
        match action {
            ListActionKind::Rename => self.rename(app, &words, name),
            ListActionKind::Copy => self.copy(app, &words, name),
            ListActionKind::Delete => delete_after_checks(app, &words, name),
            ListActionKind::Sort => self.sort(app, &words, name),
            ListActionKind::Add | ListActionKind::Move => {}
        }
    }

    fn press_moving(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::DROP) {
            self.move_mode.put_down();
        } else if item.is(&Keys::CARRY) {
            self.carry(app, item.step_of(key));
        }
    }

    fn pick_up(&mut self, app: &mut App) {
        let name = self.shown_name(app);
        self.move_mode.pick_up(app, &name);
    }

    fn copy(&mut self, app: &mut App, words: &ItemWords, name: &str) {
        match app.session.document.copy_named(words.section, name) {
            Ok(new) => {
                app.say(&named(messages::MSG_COPIED_TO, &[(fill::NAME, new.as_str().into())]));
                self.put_cursor_on(app, &new);
            }
            Err(problem) => app.refuse(&problem),
        }
    }

    fn sort(&mut self, app: &mut App, words: &ItemWords, name: &str) {
        match app.session.document.sort_named(words.section) {
            Ok(()) => self.put_cursor_on(app, name),
            Err(problem) => app.refuse(&problem),
        }
    }

    fn rename(&self, app: &mut App, words: &ItemWords, name: &str) {
        NameQuestion::renaming_item(app, words.section, name, &words.rename_prompt).ask(app);
    }

    fn carry(&mut self, app: &mut App, step: StepWay) {
        let place = self.list.row();
        let rows = self.listed_rows(app);
        let row_at = |place: i64| usize::try_from(place).ok().and_then(|place| rows.get(place));
        let carried = (row_at(place as i64), row_at(place as i64 + step.offset()));
        let listing = &mut self.listing;
        let moved = self.move_mode.carry(app, |app| {
            if listing.row_source() == RowSource::Places {
                return listing.carry_row(app, place, step);
            }
            match carried {
                (Some(row), Some(neighbour)) => {
                    carry_named(listing, app, &row.name, &neighbour.name)
                }
                _ => false,
            }
        });
        if moved {
            let offset = step.offset();
            self.list.set_row((place as i64 + offset).max(0) as usize);
        }
        let name = self.shown_name(app);
        say_carried(app, &name);
    }

    fn shown_name(&self, app: &App) -> String {
        let rows = self.listed_rows(app);
        let row = rows.get(self.list.row());
        row.and_then(|row| row.cells.first().cloned()).unwrap_or_default()
    }
}

/// Carries an item past the row next to it, in the list the set keeps it in.
fn carry_named<L: ListPageContent>(
    listing: &L,
    app: &mut App,
    name: &str,
    neighbour: &str,
) -> bool {
    let Some(words) = listing.words_of(app, name) else {
        return false;
    };
    app.session.document.move_past(words.section, name, neighbour)
}
