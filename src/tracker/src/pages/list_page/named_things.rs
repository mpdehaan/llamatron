// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys a list of a section's named things shares: rename, copy, delete and sort the selected one, and Move
//! mode, which carries it up and down the list.

use llamatron_names::fill;
use llamatron_strings::{messages, named};

use super::{ListPage, Listing, NamedWords, SharedKey, MOST_USES_SHOWN};
use crate::dialogs::rename::ask_rename;
use crate::dialogs::{Answer, ConfirmDialog, MessageDialog, OpensOn};
use crate::keybindings::ListPage as Keys;
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::stepping::Step;
use crate::uses::uses_of;
use crate::widgets::panels::dialog::Asks;

/// Refuse to delete a named thing of a section that anything still uses, listing up to a few of the uses, and otherwise
/// ask and delete it on YES; what is the template of its words in a question, taking its name.
pub(super) fn delete_after_checks(app: &mut App, section: &'static str, what: &str, name: &str) {
    let what = named(what, &[(fill::NAME, name.into())]);
    let uses = uses_of(app.document.get_setlist(), section, name);
    if !uses.is_empty() {
        let mut lines = vec![named(
            llamatron_strings::errors::ERR_STILL_USED,
            &[(fill::WHAT, what.as_str().into())],
        )];
        lines.extend(uses.iter().take(MOST_USES_SHOWN).cloned());
        if uses.len() > MOST_USES_SHOWN {
            lines.push(named(
                llamatron_strings::errors::ERR_AND_MORE,
                &[(fill::COUNT, (uses.len() - MOST_USES_SHOWN).into())],
            ));
        }
        app.show_dialog(Box::new(MessageDialog::new(
            llamatron_strings::errors::ERR_CANT_DELETE_TITLE,
            lines,
        )));
        return;
    }
    let name = name.to_string();
    let question = named(
        messages::MSG_DELETE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    let confirm = ConfirmDialog::new(&question, Vec::new(), OpensOn::Yes, Asks::ToDelete).then(
        Box::new(move |app: &mut App, _: &Answer| {
            if let Err(problem) = app.document.delete_named(section, &name) {
                app.refuse(&problem);
            }
        }),
    );
    app.show_dialog(Box::new(confirm));
}

impl<L: Listing> ListPage<L> {
    /// Do what Move mode's keys do, or a key every list of named things shares where the row under the cursor offers it,
    /// and say whether the key was one.
    pub(super) fn press_shared(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if self.moving {
            self.press_moving(app, item, key);
            return true;
        }
        let Some(name) = self.current(app) else {
            return false;
        };
        let offered = self.listing.shared_keys(app, &name);
        let Some(shared) = offered.iter().find(|shared| item.is(shared.binding())) else {
            return false;
        };
        self.act_shared(app, *shared, &name);
        true
    }

    /// Do what a shared key does to the named row: Move mode picks up any row, and the rest act on a section's named
    /// thing.
    fn act_shared(&mut self, app: &mut App, shared: SharedKey, name: &str) {
        if let SharedKey::Move = shared {
            self.pick_up(app);
            return;
        }
        let Some(words) = self.listing.named() else {
            return;
        };
        match shared {
            SharedKey::Rename => self.rename(app, &words, name),
            SharedKey::Copy => self.copy(app, &words, name),
            SharedKey::Delete => self.delete(app, &words, name),
            SharedKey::Sort => self.sort(app, &words, name),
            SharedKey::Move => {}
        }
    }

    /// A key in Move mode: ENTER, ESC or M drops the row carried, and the arrows carry it.
    fn press_moving(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::DROP) {
            self.moving = false;
        } else if item.is(&Keys::CARRY) {
            self.carry(app, item.step_of(key));
        }
    }

    /// Pick up the row under the cursor in Move mode, saying so.
    fn pick_up(&mut self, app: &mut App) {
        self.moving = true;
        self.carried = false;
        self.say_moving(app);
    }

    /// Copy the named thing under the cursor, the cursor going to the copy.
    fn copy(&mut self, app: &mut App, words: &NamedWords, name: &str) {
        match app.document.copy_named(words.section, name) {
            Ok(new) => {
                app.say(&named(
                    messages::MSG_COPIED_TO,
                    &[(fill::NAME, new.as_str().into())],
                ));
                self.put_cursor_on(app, &new);
            }
            Err(problem) => app.refuse(&problem),
        }
    }

    /// Sort the list for good, the cursor staying on the thing it was on.
    fn sort(&mut self, app: &mut App, words: &NamedWords, name: &str) {
        match app.document.sort_named(words.section) {
            Ok(()) => self.put_cursor_on(app, name),
            Err(problem) => app.refuse(&problem),
        }
    }

    /// Ask for the selected thing's new name, which cannot be empty or another's.
    fn rename(&self, app: &mut App, words: &NamedWords, name: &str) {
        ask_rename(app, words.section, name, words.rename_prompt);
    }

    /// Delete the selected thing after asking, or say what still uses it.
    fn delete(&self, app: &mut App, words: &NamedWords, name: &str) {
        if let Some(refusal) = self.listing.delete_refusal(app) {
            app.refuse(refusal);
            return;
        }
        delete_after_checks(app, words.section, words.what, name);
    }

    /// Carry the picked-up row one place up or down, every carry of one move making one undo step.
    fn carry(&mut self, app: &mut App, step: Step) {
        let offset = step.offset();
        if self.listing.carries_rows() {
            if self.carried {
                app.document.continue_edit();
            }
            self.carried = true;
            let place = self.list.place();
            if self.listing.carry_row(app, place, step) {
                self.list.set_place((place as i64 + offset).max(0) as usize);
            }
            self.say_moving(app);
            return;
        }
        let (Some(words), Some(name)) = (self.listing.named(), self.current(app)) else {
            return;
        };
        let Some(own) = app
            .document
            .get_setlist()
            .items(words.section)
            .iter()
            .position(|(each, _)| *each == name)
        else {
            return;
        };
        if self.carried {
            app.document.continue_edit();
        }
        self.carried = true;
        if app.document.move_named(words.section, own, offset) {
            self.list
                .set_place((self.list.place() as i64 + offset).max(0) as usize);
        }
        self.say_moving(app);
    }

    /// Say what Move mode carries.
    fn say_moving(&self, app: &mut App) {
        let rows = self.listed_rows(app);
        let shown = rows
            .get(self.list.place())
            .map(|(_, cells)| cells[0].clone())
            .unwrap_or_default();
        let row = named(
            messages::MSG_MOVING_ROW,
            &[(fill::NAME, shown.as_str().into())],
        );
        app.say(&named(
            messages::MSG_MOVING,
            &[(fill::WHAT, row.as_str().into())],
        ));
    }
}
