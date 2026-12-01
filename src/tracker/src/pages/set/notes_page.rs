// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's notes: read, or written while editing, as a draft of the page's own that
//! Save stores in the set as one edit and CANCEL throws away.

use std::cell::Cell;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::SetlistSetting;
use llamatron_names::characters;
#[cfg(test)]
use llamatron_names::words;
use llamatron_strings::{labels, messages};

use crate::dialogs::Answer;
use crate::dialogs::{ConfirmDialog, OpensOn};
use crate::keybindings::{KeyClass, NotesPage as Keys};
use crate::ui::app::App;
use crate::ui::drawing::{wrapped, Style, INDENT};
use crate::ui::keys::KeyItem;
use crate::ui::page::{Drawn, Keyed, Page};
use crate::ui::stepping::{arrow_direction, arrow_step, stepped_place, Direction, Step};
use crate::ui::text::cell_width;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::Asks;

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
    top: Cell<usize>,
}

fn stored_text(app: &App) -> String {
    app.document
        .get_setlist()
        .get_written(SetlistSetting::NOTES)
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
        Asks::ToDelete,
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
            .get_setlist()
            .get_written(SetlistSetting::PROTECTED),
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
            top: Cell::new(0),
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
    fn scroll(&self, step: Step) {
        let top = self.top.get() as i64 + step.offset();
        self.top.set(top.max(0) as usize);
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

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&Keys::CLASS, binding)
    }
}

impl Keyed for NotesPage {
    fn name(&self) -> &'static str {
        "NotesPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.draft.is_some() && self.on_buttons {
            return vec![
                Self::bind(&Keys::CANCEL),
                Self::bind(&Keys::SELECT_BUTTON).wanting_key(),
                Self::bind(&Keys::PRESS_BUTTON),
                Self::bind(&Keys::TO_TEXT),
            ];
        }
        if self.draft.is_some() {
            return vec![
                Self::bind(&Keys::CANCEL),
                Self::bind(&Keys::MOVE).wanting_key(),
                Self::bind(&Keys::NEW_LINE),
                Self::bind(&Keys::ERASE),
                Self::bind(&Keys::TO_BUTTONS),
            ];
        }
        let mut keys = vec![Self::bind(&Keys::BACK), Self::bind(&Keys::SCROLL)];
        if !is_protected(app) {
            keys.push(Self::bind(&Keys::EDIT));
            keys.push(Self::bind(&Keys::CLEAR));
        }
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&Keys::CANCEL) {
            self.stop_editing(app);
        } else if item.is(&Keys::SELECT_BUTTON) {
            let buttons = labels::MSG_NOTES_BUTTONS.len();
            self.button = stepped_place(self.button, buttons, arrow_step(key));
        } else if item.is(&Keys::PRESS_BUTTON) {
            self.press_button(app);
        } else if item.is(&Keys::TO_TEXT) {
            self.on_buttons = false;
        } else if item.is(&Keys::TO_BUTTONS) {
            self.on_buttons = true;
        } else if item.is(&Keys::MOVE) {
            self.move_cursor(app, key);
        } else if item.is(&Keys::NEW_LINE) {
            self.new_line(app);
        } else if item.is(&Keys::ERASE) {
            self.erase(app);
        } else if item.is(&Keys::SCROLL) {
            self.scroll(item.step_of(key));
        } else if item.is(&Keys::EDIT) {
            self.start_editing(app);
            app.say(messages::MSG_EDITING);
        } else if item.is(&Keys::CLEAR) && !stored_text(app).is_empty() {
            ask_clear(app);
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
            let blank_line = 1;
            let room = room.saturating_sub(blank_line + buttons.len()).max(1);
            let top = self
                .top
                .get()
                .min(self.row)
                .max((self.row + 1).saturating_sub(room));
            self.top.set(top);
            let mut shown = Vec::new();
            for (number, line) in lines.iter().enumerate().skip(top).take(room) {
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
        let top = self.top.get().min(lines.len().saturating_sub(room));
        self.top.set(top);
        lines.into_iter().skip(top).take(room).collect()
    }
}

impl Page for NotesPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::FILE.to_string(),
            labels::Crumb::NOTES.to_string(),
        ]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SET_FILE)
    }

    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        Drawn::unmapped(self.body_lines(app, width, height))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::keybindings::ConfirmDialog as ConfirmKeys;
    use crate::testing::screen_reader::Screen;
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// Bksp on the Notes page asks "Delete all of the notes?", starting on NO; YES clears them.
    #[test]
    fn clearing_the_notes_asks_first() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/grab_into_a_circle.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let mut tracker = Tracker::new(crate::document::Document::new(
            Setlist::read_text(&text).expect(words::VALID),
            None,
        ));
        let page = NotesPage::new(&tracker.app, false);
        tracker.app.show_page(Box::new(page));
        tracker.settle();
        tracker.press(first_key(&Keys::CLEAR));
        let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
        assert!(title.contains(messages::MSG_CLEAR_NOTES_TITLE), "{title}");
        assert!(
            !stored_text(&tracker.app).is_empty(),
            "nothing cleared before the answer"
        );
        tracker.press(first_key(&ConfirmKeys::SELECT));
        tracker.press(first_key(&ConfirmKeys::ANSWER));
        assert!(stored_text(&tracker.app).is_empty());
    }
}
