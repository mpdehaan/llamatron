// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound dialog's keys.

use crate::dialogs::sound::SoundDialog;
use crate::dialogs::Answer;
use crate::keybindings::{KeyClass, SoundDialog as SoundKeys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, arrow_step, stepped_place, Direction};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Keyed, Named};
use crate::screen::drawing::SPACE;
use crate::widgets::panels::picker::complete_search;

impl Named for SoundDialog {
    fn name(&self) -> &'static str {
        "SoundDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &SoundKeys::CLASS
    }
}

impl Keyed for SoundDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.key_table().keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        self.refusal.clear();
        let before = self.under_cursor();
        if let Some(act) = self.key_table().action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
        let closing = item.is(&SoundKeys::CANCEL) || item.is(&SoundKeys::CHOOSE);
        if app.preview.playing_sound().is_some() && (closing || self.under_cursor() != before) {
            app.preview.stop();
        }
    }

    fn takes_text(&self) -> bool {
        self.typed.is_some()
    }

    fn type_text(&mut self, _app: &mut App, character: char) {
        if let Some(typed) = self.typed.as_mut() {
            typed.push(character);
            self.found_index = 0;
        }
    }
}

static BROWSING: KeyTable<SoundDialog> = KeyTable {
    class: &SoundKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &SoundKeys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &SoundKeys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_cursor(press.key),
        },
        KeyEntry {
            binding: &SoundKeys::OPEN,
            when: |dialog, _| dialog.on_group(),
            action: |dialog, _, _| dialog.open_flyout(),
        },
        KeyEntry {
            binding: &SoundKeys::CHOOSE,
            when: |dialog, _| !dialog.on_group(),
            action: |dialog, app, _| dialog.choose(app),
        },
        KeyEntry {
            binding: &SoundKeys::SEARCH,
            when: always,
            action: |dialog, _, _| dialog.start_search(),
        },
        KeyEntry {
            binding: &SoundKeys::LISTEN,
            when: SoundDialog::can_listen,
            action: |dialog, app, _| dialog.listen(app),
        },
        KeyEntry {
            binding: &SoundKeys::STOP_LISTENING,
            when: SoundDialog::is_listening,
            action: |_, app, _| app.preview.stop(),
        },
    ],
};

static FLYOUT: KeyTable<SoundDialog> = KeyTable {
    class: &SoundKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &SoundKeys::CLOSE,
            when: always,
            action: |dialog, _, _| dialog.close_layer(),
        },
        KeyEntry {
            binding: &SoundKeys::MOVE_IN_FLYOUT,
            when: always,
            action: |dialog, _, press| dialog.move_in_flyout(press.key),
        },
        KeyEntry {
            binding: &SoundKeys::CHOOSE,
            when: always,
            action: |dialog, app, _| dialog.choose(app),
        },
        KeyEntry {
            binding: &SoundKeys::LISTEN,
            when: SoundDialog::can_listen,
            action: |dialog, app, _| dialog.listen(app),
        },
        KeyEntry {
            binding: &SoundKeys::STOP_LISTENING,
            when: SoundDialog::is_listening,
            action: |_, app, _| app.preview.stop(),
        },
    ],
};

static SEARCHING: KeyTable<SoundDialog> = KeyTable {
    class: &SoundKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &SoundKeys::CLOSE,
            when: always,
            action: |dialog, _, _| dialog.close_layer(),
        },
        KeyEntry {
            binding: &SoundKeys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_among_found(press.key),
        },
        KeyEntry {
            binding: &SoundKeys::FIND,
            when: always,
            action: |dialog, _, _| dialog.go_to_found(),
        },
        KeyEntry {
            binding: &SoundKeys::TYPE,
            when: always,
            action: |dialog, _, press| dialog.type_key(press.key),
        },
        KeyEntry {
            binding: &SoundKeys::ERASE,
            when: SoundDialog::has_typed,
            action: |dialog, _, _| dialog.erase(),
        },
        KeyEntry {
            binding: &SoundKeys::COMPLETE,
            when: SoundDialog::has_typed,
            action: |dialog, _, _| dialog.complete(),
        },
    ],
};

impl SoundDialog {
    fn close_layer(&mut self) {
        if self.typed.is_some() {
            self.typed = None;
        } else {
            self.flyout = None;
        }
    }

    fn move_among_found(&mut self, key: &str) {
        let found = self.found().len();
        if found > 0 {
            self.found_index = stepped_place(self.found_index, found, arrow_step(key));
        }
    }

    fn move_in_flyout(&mut self, key: &str) {
        let count = self.flyout.map_or(0, |group| self.groups[group].1.len());
        match arrow_direction(key) {
            Direction::Left => self.flyout = None,
            Direction::Up | Direction::Down => {
                self.flyout_row = stepped_place(self.flyout_row, count, arrow_step(key));
            }
            Direction::Right => {}
        }
    }

    fn open_flyout(&mut self) {
        let group = self.cursor - self.ungrouped.len();
        self.flyout_row = self.groups[group]
            .1
            .iter()
            .position(|(_, value)| *value == self.current)
            .unwrap_or(0);
        self.flyout = Some(group);
    }

    fn type_key(&mut self, key: &str) {
        let typed = self.typed.get_or_insert_with(String::new);
        let character = if key == llamatron_names::keys::SPACE {
            SPACE
        } else {
            key
        };
        typed.push_str(character);
        self.found_index = 0;
    }

    fn erase(&mut self) {
        if let Some(typed) = self.typed.as_mut() {
            typed.pop();
        }
        self.found_index = 0;
    }

    fn complete(&mut self) {
        let labels: Vec<String> = self
            .found()
            .into_iter()
            .map(|(_, _, label)| label)
            .collect();
        let typed = self.typed.clone().unwrap_or_default();
        self.typed = Some(complete_search(&labels, &typed));
        self.found_index = 0;
    }

    fn go_to_found(&mut self) {
        let found = self.found();
        let place = self.found_index.min(found.len().saturating_sub(1));
        let Some((group, place, _)) = found.get(place).cloned() else {
            return;
        };
        self.typed = None;
        self.cursor = self.ungrouped.len() + group;
        self.flyout = Some(group);
        self.flyout_row = place;
    }

    fn choose(&self, app: &mut App) {
        if let Some(value) = self.under_cursor() {
            app.go_back();
            app.answer(Answer::Chosen(value.to_string()));
        }
    }

    pub(super) fn key_table(&self) -> &'static KeyTable<SoundDialog> {
        if self.typed.is_some() {
            &SEARCHING
        } else if self.flyout.is_some() {
            &FLYOUT
        } else {
            &BROWSING
        }
    }

    fn on_group(&self) -> bool {
        self.cursor >= self.ungrouped.len()
    }

    fn has_typed(&self, _app: &App) -> bool {
        self.typed.as_ref().is_some_and(|typed| !typed.is_empty())
    }

    fn can_listen(&self, app: &App) -> bool {
        let value = self.under_cursor();
        app.fluidsynth_installed
            && Self::can_try(value)
            && !(value.is_some() && app.preview.playing_sound() == value)
    }

    fn is_listening(&self, app: &App) -> bool {
        let value = self.under_cursor();
        Self::can_try(value) && value.is_some() && app.preview.playing_sound() == value
    }

    fn move_cursor(&mut self, key: &str) {
        let rows = self.ungrouped.len() + self.groups.len();
        self.cursor = stepped_place(self.cursor, rows, arrow_step(key));
    }

    fn start_search(&mut self) {
        self.typed = Some(String::new());
        self.found_index = 0;
    }

    fn listen(&mut self, app: &mut App) {
        if let Some(value) = self.under_cursor() {
            self.try_sound(app, value);
        }
    }
}
