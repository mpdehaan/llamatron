// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renames, copies, deletes, sorts and moves the items of a list page.

use llamatron_names::fill;
use llamatron_strings::{errors, messages, named};

use super::{ItemWords, ListPage, Listing, SharedKey, MAX_LISTED_USES};
use crate::dialogs::rename::ask_rename;
use crate::dialogs::{Answer, ConfirmDialog, MessageDialog, OpensOn};
use crate::document::uses::uses_of;
use crate::keybindings::ListPage as Keys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::move_mode::say_carried;
use crate::widgets::panels::dialog::TitleKind;

pub(super) fn delete_after_checks(app: &mut App, section: &'static str, what: &str, name: &str) {
    let what = named(what, &[(fill::NAME, name.into())]);
    let uses = uses_of(app.document.setlist(), section, name);
    if !uses.is_empty() {
        let mut lines = vec![named(
            errors::ERR_STILL_USED,
            &[(fill::WHAT, what.as_str().into())],
        )];
        lines.extend(uses.iter().take(MAX_LISTED_USES).cloned());
        if uses.len() > MAX_LISTED_USES {
            lines.push(named(
                errors::ERR_AND_MORE,
                &[(fill::COUNT, (uses.len() - MAX_LISTED_USES).into())],
            ));
        }
        app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_CANT_DELETE_TITLE,
            lines,
        )));
        return;
    }
    let name = name.to_string();
    let question = named(
        messages::MSG_DELETE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    let confirm = ConfirmDialog::new(&question, Vec::new(), OpensOn::Yes, TitleKind::Delete).then(
        Box::new(move |app: &mut App, _: &Answer| {
            if let Err(problem) = app.document.delete_named(section, &name) {
                app.refuse(&problem);
            }
        }),
    );
    app.show_dialog(Box::new(confirm));
}

impl<L: Listing> ListPage<L> {
    pub(super) fn press_shared(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        if self.move_mode.is_carrying() {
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

    fn sort(&mut self, app: &mut App, words: &ItemWords, name: &str) {
        match app.document.sort_named(words.section) {
            Ok(()) => self.put_cursor_on(app, name),
            Err(problem) => app.refuse(&problem),
        }
    }

    fn rename(&self, app: &mut App, words: &ItemWords, name: &str) {
        ask_rename(app, words.section, name, words.rename_prompt);
    }

    fn delete(&self, app: &mut App, words: &ItemWords, name: &str) {
        if let Some(refusal) = self.listing.delete_refusal(app) {
            app.refuse(refusal);
            return;
        }
        delete_after_checks(app, words.section, words.what, name);
    }

    fn carry(&mut self, app: &mut App, step: Step) {
        let place = self.list.row();
        let name = self.current(app);
        let listing = &mut self.listing;
        let moved = self.move_mode.carry(app, |app| {
            if listing.carries_rows() {
                listing.carry_row(app, place, step)
            } else {
                carry_named(listing, app, name.as_deref(), step)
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
        row.and_then(|row| row.cells.first().cloned())
            .unwrap_or_default()
    }
}

fn carry_named<L: Listing>(listing: &L, app: &mut App, name: Option<&str>, step: Step) -> bool {
    let (Some(words), Some(name)) = (listing.named(), name) else {
        return false;
    };
    let items = app.document.setlist().items(words.section);
    let Some(own) = items.iter().position(|(each, _)| each == name) else {
        return false;
    };
    app.document.move_named(words.section, own, step.offset())
}
