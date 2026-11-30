// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page: a full screen drawn as lines of styled text, the header, the page's body, the
//! status line, a rule and the legend; and what every page answers, its keys, what a key does, and its crumbs and theme.

use llamatron_names::characters;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::{labels, marks, named};

use crate::app::App;
use crate::drawing::{self, fit, Style};
use crate::keybindings::KeyClass;
use crate::keys::{arrows_joined, in_order, KeyItem};
use crate::screens::dialogs::Answer;
use crate::screens::set::grooves_page::is_factory;
use crate::style::Style as RichStyle;
use crate::text::{cell_width, Text};
use crate::themes::{self, Color};
use crate::widgets::boxes::Weight;
use crate::widgets::frame::Frame;
use crate::widgets::geometry::Size;
use crate::widgets::legend::Legend;
use crate::widgets::status_line::StatusLine;

/// The spaces either side of a page's caption on its stripe.
const CAPTION_SPACES: usize = 2;

/// The header's two lines and its rule or stripe.
const HEADER_LINES: usize = 3;
/// A screen at least this tall has a blank line under a theme's stripe.
const ROOM_FOR_THE_GAP: usize = 30;
/// The space between the set's and song's names and the marks at the header's right.
const HEADER_GAP: &str = "  ";
/// The halves either side of the header's centered title.
const HALVES: usize = 2;

/// What the header's right shows of time: nothing, or a clock of seconds, None where they aren't known.
pub enum Duration {
    Nothing,
    Seconds(Option<f64>),
    /// A clock worked out exactly, as a pattern's length is.
    Clock(String),
}

pub trait Page {
    /// The page's name, as the frozen screens' tour records it at each stop.
    fn name(&self) -> &'static str;

    /// What kind of place the cursor is on, such as a clip on Arrange or a button on a settings page, as a walk of the program
    /// tells one place on a page from another; nothing where the page has one kind of place.
    fn place_kind(&self, _app: &App) -> String {
        String::new()
    }

    /// The page's name in a stack of pages: its Python class's, which a page not ported yet keeps of the page it stands for.
    fn stack_name(&self) -> &str {
        self.name()
    }

    /// Whether the page stands for one not ported yet.
    fn is_ported(&self) -> bool {
        true
    }

    /// The class of keybindings the page binds from.
    fn class(&self) -> &'static KeyClass;

    /// The page's own keys where its cursor is now.
    fn keys(&self, app: &App) -> Vec<KeyItem>;

    /// Do what a key of the page's own does.
    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str);

    /// The lines between the header and the status line.
    fn body(&self, app: &App, width: usize, height: usize) -> Vec<Text>;

    /// The crumbs after the file's.
    fn crumbs(&self, app: &App) -> Vec<String>;

    /// The page's theme color, or None for the plain rule.
    fn theme(&self) -> Option<Color> {
        None
    }

    /// What the theme's stripe says the page is doing: its own crumb, in capitals.
    fn caption(&self, app: &App) -> String {
        self.crumbs(app)
            .last()
            .map(|crumb| crumb.to_uppercase())
            .unwrap_or_default()
    }

    fn duration(&self, _app: &App) -> Duration {
        Duration::Nothing
    }

    /// The page's keys as the F1 dialog lists them.
    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        in_order(self.class(), self.keys(app))
    }

    /// The keys the footer shows.
    fn shown_keys(&self, app: &App) -> Vec<KeyItem> {
        self.page_key_table(app)
            .into_iter()
            .filter(|item| item.shown)
            .collect()
    }

    fn shows_legend(&self) -> bool {
        true
    }

    /// Put the cursor on a row by its key, where the page has rows.
    fn go_to_row(&mut self, _app: &App, _row: &str) {}

    /// Keep showing the same thing after a step renamed it, an undo, a redo or the page's own rename.
    fn follow_renames(&mut self, _renames: &crate::history::Renames) {}

    /// Whether the thing the page shows is still in the set, which an undo or redo can take away.
    fn still_exists(&self, _app: &App) -> bool {
        true
    }

    /// What the status line says while nothing else is said.
    fn resting_status(&self, _app: &App) -> String {
        String::new()
    }

    /// Whether typed characters go into text here rather than acting as the page's keys.
    fn takes_text(&self) -> bool {
        false
    }

    /// Type a character into the text, where the page takes text.
    fn type_text(&mut self, _app: &mut App, _character: char) {}

    /// Whether the page is a dialog, drawn in a box over the page beneath it.
    /// The whole screen with whatever the page draws over all of it, such as an Inset Window, or the screen as it is.
    /// Show a visualizer mode by its name in a set file, as the command line's --visualizer asks of Arrange; a page with no
    /// visualizer does nothing.
    fn launch_visualizer(&self, _app: &App, _mode: &str) {}

    /// How often the page wants its screen drawn again while nothing is pressed, such as a visualizer's frames; None for a
    /// page drawn only when something changes.
    fn frame_interval(&self) -> Option<std::time::Duration> {
        None
    }

    /// The screen with anything the page lays over its whole height drawn over it, such as an Inset Window.
    fn over_screen(&self, _app: &App, screen: Vec<Text>, _size: Size) -> Vec<Text> {
        screen
    }

    fn is_dialog(&self) -> bool {
        false
    }

    /// A dialog's box, at the screen's width.
    fn dialog_lines(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// How far a dialog's flyout reaches past its box, down and to the right, so that the dialog is placed by its own box.
    fn dialog_shift(&self) -> usize {
        0
    }

    /// Take a dialog's answer, which the dialog the page opened hands back as it closes.
    fn answered(&mut self, _app: &mut App, _answer: Answer) {}
}

/// Seconds as minutes and seconds, like 3:05, or dashes if they aren't known.
pub fn clock(seconds: Option<f64>) -> String {
    match seconds {
        None => marks::MSG_NO_TIME.to_string(),
        Some(seconds) => {
            let total = seconds.round_ties_even() as i64;
            named(
                marks::MSG_CLOCK,
                &[
                    (fill::MINUTES, (total / SECONDS_A_MINUTE).into()),
                    (fill::SECONDS, (total % SECONDS_A_MINUTE).into()),
                ],
            )
        }
    }
}

/// An exact length of time in seconds as minutes and seconds, rounded half to even as Python rounds a fraction.
pub fn clock_exact(seconds: llamatron_math::Rational) -> String {
    // A fraction rounds half to even, as Python rounds one.
    let total = seconds.round();
    named(
        marks::MSG_CLOCK,
        &[
            (
                fill::MINUTES,
                ((total / SECONDS_A_MINUTE as i128) as i64).into(),
            ),
            (
                fill::SECONDS,
                ((total % SECONDS_A_MINUTE as i128) as i64).into(),
            ),
        ],
    )
}

/// The whole screen of a page at a size: the header, the body, the status line, the rule and the legend.
pub fn page_lines(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    let top = header(page, app, width, height);
    let bottom = if page.shows_legend() {
        Legend {
            keys: &arrows_joined(page.shown_keys(app)),
        }
        .lines(width)
    } else {
        Vec::new()
    };
    let rule = if bottom.is_empty() {
        Vec::new()
    } else {
        vec![Text::styled(
            &Frame::of(Weight::Light).run(width),
            Style::DIM,
        )]
    };
    let said = app.status.text();
    let resting;
    let shown = if said.is_empty() {
        resting = page.resting_status(app);
        resting.as_str()
    } else {
        said
    };
    let status = StatusLine {
        said: shown,
        refusal: app.status.is_refusal(),
    }
    .line(width);
    let room = height
        .saturating_sub(top.len() + rule.len() + bottom.len() + 1)
        .max(1);
    let mut lines = page.body(app, width, room);
    lines.truncate(room);
    while lines.len() < room {
        lines.push(Text::default());
    }
    for line in &mut lines {
        line.truncate(width);
    }
    let mut screen = top;
    screen.extend(lines);
    screen.push(status);
    screen.extend(rule);
    screen.extend(bottom);
    screen
}

/// The mark at the header's right: unsaved for a set with no file yet, unsaved changes for one changed since, else saved;
/// none during a recording, which never saves.
fn save_mark(app: &App) -> &'static str {
    if app.session.recording {
        return "";
    }
    let document = &app.document;
    if document.get_path().is_none() {
        return marks::MSG_UNSAVED_MARK;
    }
    if document.is_dirty() {
        marks::MSG_UNSAVED_CHANGES_MARK
    } else {
        marks::MSG_SAVED_MARK
    }
}

fn time_text(page: &dyn Page, app: &App) -> String {
    match page.duration(app) {
        Duration::Nothing => String::new(),
        Duration::Seconds(seconds) => clock(seconds),
        Duration::Clock(text) => text,
    }
}

/// The header's lines: the crumbs, llamatron centered, the set and the save mark; the song and its length; then the rule or
/// the theme's stripe with the page's caption, and a blank line under the stripe where the screen has room.
pub fn header(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    let marks = [save_mark(app).to_string(), time_text(page, app)];
    let file = app
        .document
        .file_name()
        .unwrap_or_else(|| labels::MSG_NO_FILE_CRUMB.to_string());
    let song = app.document.get_current_song_name();
    let song = if song.is_empty() {
        marks::MSG_NONE_SHOWN
    } else {
        song
    };
    let names = [
        named(labels::MSG_SET_CRUMB, &[(fill::FILE, file.as_str().into())]),
        named(labels::MSG_SONG_CRUMB, &[(fill::SONG, song.into())]),
    ];
    let marks_width = marks.iter().map(|mark| cell_width(mark)).max().unwrap_or(0);
    let names_width = names.iter().map(|name| cell_width(name)).max().unwrap_or(0);
    let names_start =
        (width as i64 - 1 - marks_width as i64 - HEADER_GAP.len() as i64 - names_width as i64)
            .max(1) as usize;
    let crumbs = page.crumbs(app).join(marks::MSG_CRUMB_SEPARATOR);
    let first = header_line(
        width,
        &crumbs,
        &names[0],
        names_start,
        &marks[0],
        Some(file_format::OctaveLabels::LLAMATRON),
    );
    let second = header_line(width, "", &names[1], names_start, &marks[1], None);
    let Some(theme) = page.theme() else {
        return vec![
            first,
            second,
            Text::plain(&Frame::of(Weight::Heavy).run(width)),
        ];
    };
    let caption = fit(
        &page.caption(app),
        width.saturating_sub(CAPTION_SPACES).max(1),
    );
    let caption = caption.trim_end();
    let stripe: String = format!("{:<width$}", format!(" {caption}"), width = width)
        .chars()
        .take(width)
        .collect();
    let (red, green, blue) = themes::caption_color(theme);
    let style = RichStyle::parse(&RichStyle::words_of(&[
        words::BOLD,
        &RichStyle::rgb((red, green, blue)),
        words::ON,
        &RichStyle::rgb(theme),
    ]));
    let mut lines = vec![first, second, Text::with_style(&stripe, style)];
    if height >= ROOM_FOR_THE_GAP {
        lines.push(Text::default());
    }
    lines
}

/// How many lines the header takes.
pub fn header_lines(page: &dyn Page, height: usize) -> usize {
    HEADER_LINES + usize::from(page.theme().is_some() && height >= ROOM_FOR_THE_GAP)
}

/// One bold header line: the left text in the left corner, the names from names_start, the mark in the right corner, and the
/// center text exactly in the middle where the rest leave it room.
fn header_line(
    width: usize,
    left: &str,
    names: &str,
    names_start: usize,
    mark: &str,
    center: Option<&str>,
) -> Text {
    let mut characters = vec![characters::SPACE; width];
    let put = |characters: &mut Vec<char>, start: usize, text: &str| {
        for (offset, character) in text.chars().enumerate() {
            if start + offset < characters.len() {
                characters[start + offset] = character;
            }
        }
    };
    let mark_length = cell_width(mark);
    let mark_start = width.saturating_sub(mark_length + 1);
    let mut left_end = names_start as i64 - HEADER_GAP.len() as i64;
    let center_text = center.unwrap_or("");
    let center_length = cell_width(center_text);
    let center_start = width.saturating_sub(center_length) / HALVES;
    let left_length = cell_width(left);
    if center.is_some_and(|text| !text.is_empty())
        && left_length + HEADER_GAP.len() <= center_start
        && center_start + center_length + HEADER_GAP.len() <= names_start
    {
        put(&mut characters, center_start, center_text);
        left_end = left_end.min(center_start as i64 - 1);
    }
    if !left.is_empty() {
        let shown = fit(left, (left_end - 1).max(1) as usize);
        put(&mut characters, 1, shown.trim_end());
    }
    let room = (mark_start as i64 - HEADER_GAP.len() as i64 - names_start as i64).max(0) as usize;
    let shown_names: String = names.chars().take(room).collect();
    put(&mut characters, names_start, &shown_names);
    put(&mut characters, mark_start, mark);
    let line: String = characters.into_iter().take(width).collect();
    Text::styled(&line, Style::BOLD)
}

pub use drawing::cursor_mark;
use llamatron_names::units::SECONDS_A_MINUTE;

/// Follow a rename of the one named thing a page shows, a thing of a section of the set or the current song's tracks.
pub fn follow_name(name: &mut String, section: &str, renames: &crate::history::Renames) {
    if let Some(new) = renames.new_name(section, name) {
        *name = new.to_string();
    }
}

/// Whether a named thing of a section of the set is still there, the current song's tracks under "tracks" and the
/// factory grooves always.
pub fn named_exists(app: &App, section: &str, name: &str) -> bool {
    use llamatron_model::schema::tables::file_format::Section;
    if section == Section::TRACKS {
        return app.document.song().get_track(name).is_some();
    }
    if section == Section::GROOVES && is_factory(name) {
        return true;
    }
    app.document.get_setlist().get_item(section, name).is_some()
}
