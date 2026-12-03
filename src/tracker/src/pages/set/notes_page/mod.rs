// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's notes: read, or written while editing, as a draft of the page's own that
//! Save stores in the set as one edit and CANCEL throws away.

use llamatron_model::file::data::Data;
use llamatron_names::characters;
use llamatron_names::file_format::SetlistSetting;
use llamatron_strings::{labels, messages};

use crate::dialogs::{Answer, ConfirmDialog, OpensOn};
use crate::keybindings::{KeyClass, NotesPage as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, arrow_step, stepped_place, Direction, Step};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{body_room, Drawn, Identity, Keyed, Named, Page};
use crate::screen::drawing::{wrapped, Style, INDENT};
use crate::screen::text::{cell_width, Text};
use crate::screen::themes::{self, Color};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::geometry::Size;
use crate::widgets::panels::dialog::TitleKind;

/// The room kept at the right of the line being typed, its indent and the cursor's cell; and the margin a line is
/// wrapped inside, its indent either side.
const EDIT_MARGIN: usize = 6;
const WRAP_MARGIN: usize = 4;

/// The two buttons' places, in the order they stand.
const SAVE: usize = 0;

pub struct NotesPage {
    /// The lines being typed, until Save stores them, while editing.
    draft: Option<Vec<String>>,
    on_buttons: bool,
    button: usize,
    row: usize,
    column: usize,
    /// The first line shown, which the layout step keeps in range.
    top: usize,
}

fn stored_text(app: &App) -> String {
    app.document
        .setlist()
        .stored_value(SetlistSetting::NOTES)
        .and_then(Data::as_str)
        .unwrap_or("")
        .to_string()
}

/// Ask before clearing all of the notes, and clear them on YES.
fn ask_clear(app: &mut App) {
    let dialog = ConfirmDialog::new(
        messages::MSG_CLEAR_NOTES_TITLE,
        Vec::new(),
        OpensOn::No,
        TitleKind::Delete,
    )
    .then(Box::new(|app: &mut App, _: &Answer| {
        app.document
            .change_set(|setlist| setlist.set_written(SetlistSetting::NOTES, None));
    }));
    app.show_dialog(Box::new(dialog));
}

fn stored_lines(app: &App) -> Vec<String> {
    let text = stored_text(app);
    let mut lines: Vec<String> = text
        .split(characters::NEWLINE)
        .map(str::to_string)
        .collect();
    if text.ends_with(characters::NEWLINE) {
        lines.pop();
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn is_protected(app: &App) -> bool {
    matches!(
        app.document
            .setlist()
            .stored_value(SetlistSetting::PROTECTED),
        Some(Data::Bool(true))
    )
}

fn chars(line: &str) -> usize {
    cell_width(line)
}

fn slice(line: &str, start: usize, end: usize) -> String {
    line.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

impl NotesPage {
    /// The page, editing at once where it opens to edit and the set is not protected.
    pub fn new(app: &App, editing: bool) -> NotesPage {
        let mut page = NotesPage {
            draft: None,
            on_buttons: false,
            button: SAVE,
            row: 0,
            column: 0,
            top: 0,
        };
        if editing && !is_protected(app) {
            page.start_editing(app);
        }
        page
    }

    fn start_editing(&mut self, app: &App) {
        let lines = stored_lines(app);
        self.on_buttons = false;
        self.button = SAVE;
        self.row = lines.len() - 1;
        self.column = chars(&lines[self.row]);
        self.draft = Some(lines);
    }

    fn stop_editing(&mut self, app: &mut App) {
        self.draft = None;
        self.on_buttons = false;
        app.status.clear();
    }

    fn store(&mut self, app: &mut App, lines: Vec<String>) {
        if self.draft.is_some() {
            self.draft = Some(lines);
            return;
        }
        let text = format!("{}\n", lines.join("\n"));
        app.document.change_set(|setlist| {
            setlist.set_written(SetlistSetting::NOTES, Some(Data::Text(text)));
        });
    }

    fn lines(&self, app: &App) -> Vec<String> {
        self.draft.clone().unwrap_or_else(|| stored_lines(app))
    }

    /// ENTER on a button: Save stores the draft where it changed the notes, and either button stops editing.
    fn press_button(&mut self, app: &mut App) {
        let draft = self.draft.clone().unwrap_or_default();
        self.stop_editing(app);
        if self.button == SAVE && draft != stored_lines(app) {
            self.store(app, draft);
        }
    }

    /// PgUp or PgDn: the notes scrolled a line, never above the first.
    fn scroll(&mut self, step: Step) {
        let top = self.top as i64 + step.offset();
        self.top = top.max(0) as usize;
    }

    /// An arrow in the text: Up and Down a line, keeping the column where the line allows; Left and Right a character,
    /// across the end of a line onto the next.
    fn move_cursor(&mut self, app: &App, key: &str) {
        let lines = self.lines(app);
        match arrow_direction(key) {
            Direction::Up | Direction::Down => {
                self.row = stepped_place(self.row, lines.len(), arrow_step(key));
                self.column = self.column.min(chars(&lines[self.row]));
            }
            Direction::Left => {
                if self.column > 0 {
                    self.column -= 1;
                } else if self.row > 0 {
                    self.row -= 1;
                    self.column = chars(&lines[self.row]);
                }
            }
            Direction::Right => {
                if self.column < chars(&lines[self.row]) {
                    self.column += 1;
                } else if self.row + 1 < lines.len() {
                    self.row += 1;
                    self.column = 0;
                }
            }
        }
    }

    fn new_line(&mut self, app: &mut App) {
        let mut lines = self.lines(app);
        let line = lines[self.row].clone();
        lines[self.row] = slice(&line, 0, self.column);
        lines.insert(self.row + 1, slice(&line, self.column, chars(&line)));
        self.store(app, lines);
        self.row += 1;
        self.column = 0;
    }

    fn erase(&mut self, app: &mut App) {
        let mut lines = self.lines(app);
        if self.column > 0 {
            let line = lines[self.row].clone();
            lines[self.row] = format!(
                "{}{}",
                slice(&line, 0, self.column - 1),
                slice(&line, self.column, chars(&line))
            );
            self.column -= 1;
        } else if self.row > 0 {
            self.column = chars(&lines[self.row - 1]);
            let joined = format!("{}{}", lines[self.row - 1], lines[self.row]);
            lines.splice(self.row - 1..self.row + 1, [joined]);
            self.row -= 1;
        } else {
            return;
        }
        self.store(app, lines);
    }

    /// The row of buttons under the draft, boxed as every row of buttons is, the chosen one double-lined while the
    /// cursor is on the row.
    fn button_lines(&self) -> Vec<Text> {
        let selected = self.on_buttons.then_some(self.button);
        ButtonRow::named(labels::MSG_NOTES_BUTTONS, selected).boxed_lines()
    }
}

/// The keys on the buttons under the draft.
static ON_BUTTONS: KeyTable<NotesPage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |page, app, _| page.stop_editing(app),
        },
        KeyEntry {
            binding: &Keys::SELECT_BUTTON,
            when: always,
            action: |page, _, press| page.select_button(press.key),
        },
        KeyEntry {
            binding: &Keys::PRESS_BUTTON,
            when: always,
            action: |page, app, _| page.press_button(app),
        },
        KeyEntry {
            binding: &Keys::TO_TEXT,
            when: always,
            action: |page, _, _| page.on_buttons = false,
        },
    ],
};

/// The keys while the draft is edited.
static EDITING: KeyTable<NotesPage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |page, app, _| page.stop_editing(app),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |page, app, press| page.move_cursor(app, press.key),
        },
        KeyEntry {
            binding: &Keys::NEW_LINE,
            when: always,
            action: |page, app, _| page.new_line(app),
        },
        KeyEntry {
            binding: &Keys::ERASE,
            when: always,
            action: |page, app, _| page.erase(app),
        },
        KeyEntry {
            binding: &Keys::TO_BUTTONS,
            when: always,
            action: |page, _, _| page.on_buttons = true,
        },
    ],
};

/// The keys while the notes are read.
static READING: KeyTable<NotesPage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::BACK,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &Keys::SCROLL,
            when: always,
            action: |page, _, press| page.scroll(press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &Keys::EDIT,
            when: |_, app| !is_protected(app),
            action: |page, app, _| page.edit(app),
        },
        KeyEntry {
            binding: &Keys::CLEAR,
            when: |_, app| !is_protected(app),
            action: |_, app, _| clear_if_any(app),
        },
    ],
};

/// Ask to clear the notes, where there are any.
fn clear_if_any(app: &mut App) {
    if !stored_text(app).is_empty() {
        ask_clear(app);
    }
}

impl NotesPage {
    /// The keys of what the page is doing: the draft's buttons, the draft, or the notes read.
    fn key_table(&self) -> &'static KeyTable<NotesPage> {
        if self.draft.is_none() {
            &READING
        } else if self.on_buttons {
            &ON_BUTTONS
        } else {
            &EDITING
        }
    }

    /// The next or the previous button under the draft.
    fn select_button(&mut self, key: &str) {
        let buttons = labels::MSG_NOTES_BUTTONS.len();
        self.button = stepped_place(self.button, buttons, arrow_step(key));
    }

    /// E: the notes opened to edit.
    fn edit(&mut self, app: &mut App) {
        self.start_editing(app);
        app.say(messages::MSG_EDITING);
    }
}

impl Named for NotesPage {
    fn name(&self) -> &'static str {
        "NotesPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for NotesPage {
    /// The first line shown kept in range: on the draft, so that the line being edited shows; on the notes as read,
    /// so that no room is left empty under the last.
    fn lay_out(&mut self, app: &App, screen: Size) {
        let room = body_room(&*self, app, screen.width, screen.height).max(1);
        self.top = match &self.draft {
            Some(_) => {
                let room = self.draft_room(room);
                self.top
                    .min(self.row)
                    .max((self.row + 1).saturating_sub(room))
            }
            None => {
                let count = read_lines(app, screen.width).len();
                self.top.min(count.saturating_sub(room))
            }
        };
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.key_table().keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = self.key_table().action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }

    fn takes_text(&self) -> bool {
        self.draft.is_some() && !self.on_buttons
    }

    fn type_text(&mut self, app: &mut App, character: char) {
        let mut lines = self.lines(app);
        let line = lines[self.row].clone();
        lines[self.row] = format!(
            "{}{character}{}",
            slice(&line, 0, self.column),
            slice(&line, self.column, chars(&line))
        );
        self.store(app, lines);
        self.column += 1;
    }
}

impl NotesPage {
    /// The lines between the header and the status line.
    fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let room = height.max(1);
        if let Some(lines) = &self.draft {
            let buttons = self.button_lines();
            let room = self.draft_room(room);
            let mut shown = Vec::new();
            for (number, line) in lines.iter().enumerate().skip(self.top).take(room) {
                if number != self.row {
                    shown.push(Text::plain(&format!("{INDENT}{line}")));
                    continue;
                }
                let start = self
                    .column
                    .saturating_sub(width.saturating_sub(EDIT_MARGIN));
                let mut text = Text::plain(&format!("{INDENT}{}", slice(line, start, self.column)));
                let under = slice(line, self.column, self.column + 1);
                text.append(if under.is_empty() { " " } else { &under }, Style::REVERSE);
                text.append(&slice(line, self.column + 1, chars(line)), Style::PLAIN);
                shown.push(text);
            }
            while shown.len() < room + 1 {
                shown.push(Text::default());
            }
            shown.extend(buttons);
            return shown;
        }
        if stored_text(app).is_empty() {
            let note = if is_protected(app) {
                messages::MSG_NO_NOTES_PROTECTED
            } else {
                messages::MSG_NO_NOTES_NOTE
            };
            return vec![Text::styled(note, Style::DIM)];
        }
        read_lines(app, width)
            .into_iter()
            .skip(self.top)
            .take(room)
            .collect()
    }

    /// The lines the draft's text has room for, under it the blank line and the buttons.
    fn draft_room(&self, room: usize) -> usize {
        let blank_line = 1;
        room.saturating_sub(blank_line + self.button_lines().len())
            .max(1)
    }
}

/// The notes as read, each stored line wrapped to the width, an empty line kept as an empty one.
fn read_lines(app: &App, width: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    for line in stored_lines(app) {
        let parts = wrapped(&line, width.saturating_sub(WRAP_MARGIN));
        if parts.is_empty() {
            lines.push(Text::plain(INDENT));
        }
        for part in parts {
            let mut indented = Text::plain(INDENT);
            indented.append_text(&part);
            lines.push(indented);
        }
    }
    lines
}

impl Identity for NotesPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::FILE.to_string(),
            labels::Crumb::NOTES.to_string(),
        ]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SET_FILE)
    }
}

impl Page for NotesPage {
    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        Drawn::unmapped(self.body_lines(app, width, height))
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}

#[cfg(test)]
mod tests;
