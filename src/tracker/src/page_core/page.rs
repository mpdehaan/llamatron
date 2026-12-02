// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page: a full screen drawn as lines of styled text, the header, the page's body, the
//! status line, a rule and the legend; and what every page answers, its keys, what a key does, and its crumbs and theme.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::dialogs::Answer;
use crate::document::history::Renames;
use crate::document::named::is_factory_groove;
use crate::keybindings::KeyClass;
use crate::keys::shown::{arrows_joined, in_order, KeyItem};
use crate::page_core::app::App;
use crate::pages::not_ported::NotPorted;
use crate::screen::drawing::{self, Style};
use crate::screen::text::Text;
use crate::screen::themes::Color;
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::{Map, Regions};
use crate::widgets::panels::frame::Frame;
use crate::widgets::panels::header::{Header, Stripe};
use crate::widgets::panels::legend::Legend;
use crate::widgets::panels::status_line::StatusLine;

/// What the header's right shows of time: nothing, or a clock of seconds, None where they aren't known.
pub enum Duration {
    Nothing,
    Seconds(Option<f64>),
    /// A clock worked out exactly, as a pattern's length is.
    Clock(String),
}

/// What every layer of the stack is known by, a page or a dialog, said once for each.
pub trait Named {
    /// The layer's name, as a walk of the program and the key map name it.
    fn name(&self) -> &'static str;

    /// The class of keybindings the layer binds from.
    fn class(&self) -> &'static KeyClass;
}

/// What names and places a page, said once whatever kind of page it is: the crumbs after the file's, its theme color
/// or None for the plain rule, what its stripe says where that is more than its own crumb in capitals, the time its
/// header shows, and whether what it shows is still in the set, following a rename of it.
pub trait Identity: Named {
    fn crumbs(&self, app: &App) -> Vec<String>;
    fn theme(&self) -> Option<Color> {
        None
    }
    fn caption(&self, _app: &App) -> Option<String> {
        None
    }
    /// What the theme's stripe says the page is doing: its caption, or its own crumb in capitals.
    fn shown_caption(&self, app: &App) -> String {
        if let Some(caption) = self.caption(app) {
            return caption;
        }
        let crumbs = self.crumbs(app);
        crumbs
            .last()
            .map(|crumb| crumb.to_uppercase())
            .unwrap_or_default()
    }
    fn duration(&self, _app: &App) -> Duration {
        Duration::Nothing
    }
    /// Keep showing the same thing after a step renamed it.
    fn follow_renames(&mut self, _renames: &Renames) {}
    fn still_exists(&self, _app: &App) -> bool {
        true
    }
}

/// Lines drawn, with the map of what their widgets drew where.
#[derive(Default)]
pub struct Drawn {
    pub lines: Vec<Text>,
    pub map: Map,
}

impl Drawn {
    /// Lines drawn by widgets that report nothing of where they drew.
    pub fn unmapped(lines: Vec<Text>) -> Drawn {
        Drawn {
            lines,
            map: Map::default(),
        }
    }
}

/// What every layer of the stack answers, a page or a dialog over it: its keys where its cursor is, what a key does, and
/// text typed into it.
pub trait Keyed: Named {
    /// The layer's own keys where its cursor is now.
    fn keys(&self, app: &App) -> Vec<KeyItem>;

    /// Do what a key of the layer's own does.
    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str);

    /// The layer's keys as the F1 dialog lists them.
    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        in_order(self.class(), self.keys(app))
    }

    /// Whether typed characters go into text here rather than acting as the layer's keys.
    fn takes_text(&self) -> bool {
        false
    }

    /// Type a character into the text, where the layer takes text.
    fn type_text(&mut self, _app: &mut App, _character: char) {}

    /// Take a dialog's answer, which the dialog the layer opened hands back as it closes.
    fn answered(&mut self, _app: &mut App, _answer: Answer) {}

    /// Work out where the cursor and the scroll stand at a screen's size, before the layer is drawn and before each
    /// key, so that drawing and listing keys change nothing.
    fn lay_out(&mut self, _app: &App, _screen: Size) {}
}

/// A dialog: a box laid over the page beneath it, asking one thing (`UX.md`'s `DG1`).
pub trait Dialog: Keyed {
    /// The dialog's box, at the screen's width.
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text>;

    /// How far a dialog's flyout reaches past its box, down and to the right, so that the dialog is placed by its own box.
    fn shift(&self) -> usize {
        0
    }
}

/// A layer of the stack over the main screen: a page, a dialog over the pages under it, or the page standing for one
/// not ported yet, which a walk of the program opens where the frozen screens went to a page llamatron lacks.
pub enum Layer {
    Page(Box<dyn Page>),
    Dialog(Box<dyn Dialog>),
    NotPorted(NotPorted),
}

impl Layer {
    /// The layer as what answers keys, whichever it is.
    pub fn keyed(&self) -> &dyn Keyed {
        match self {
            Layer::Page(page) => page.as_ref(),
            Layer::Dialog(dialog) => dialog.as_ref(),
            Layer::NotPorted(page) => page,
        }
    }

    /// The layer as what answers keys, to press a key into it.
    pub fn keyed_mut(&mut self) -> &mut dyn Keyed {
        match self {
            Layer::Page(page) => page.as_mut(),
            Layer::Dialog(dialog) => dialog.as_mut(),
            Layer::NotPorted(page) => page,
        }
    }

    /// The layer's page, where it is one, to draw.
    pub fn page(&self) -> Option<&dyn Page> {
        match self {
            Layer::Page(page) => Some(page.as_ref()),
            Layer::Dialog(_) => None,
            Layer::NotPorted(page) => Some(page),
        }
    }

    /// The layer's page, where it is a ported one, to change, such as to follow a rename.
    pub fn page_mut(&mut self) -> Option<&mut Box<dyn Page>> {
        match self {
            Layer::Page(page) => Some(page),
            Layer::Dialog(_) | Layer::NotPorted(_) => None,
        }
    }

    /// The layer's dialog, where it is one.
    pub fn dialog(&self) -> Option<&dyn Dialog> {
        match self {
            Layer::Dialog(dialog) => Some(dialog.as_ref()),
            Layer::Page(_) | Layer::NotPorted(_) => None,
        }
    }

    /// Whether the layer is a dialog, drawn over the page under it rather than in place of it.
    pub fn is_dialog(&self) -> bool {
        matches!(self, Layer::Dialog(_))
    }

    /// Whether the layer stands for a page not ported yet.
    pub fn is_not_ported(&self) -> bool {
        matches!(self, Layer::NotPorted(_))
    }

    /// The layer's name in the stack, as the frozen screens record it: the name of the page a page not ported yet
    /// stands for, and every other layer's own.
    pub fn stack_name(&self) -> &str {
        match self {
            Layer::NotPorted(page) => &page.name,
            Layer::Page(_) | Layer::Dialog(_) => self.keyed().name(),
        }
    }
}

/// What only a page that animates does, such as Arrange under a visualizer.
pub trait Animated {
    /// How often the page wants its screen drawn again while nothing is pressed, or None while nothing on it moves.
    fn frame_interval(&self) -> Option<std::time::Duration>;

    /// Show a visualizer mode by its name in a set file, as the command line's --visualizer asks.
    fn launch_visualizer(&self, app: &App, mode: &str);
}

/// A page: a full screen, its header, its body, the status line and the legend.
pub trait Page: Keyed {
    /// The lines between the header and the status line, with the map of what its widgets drew where, the cursor's area
    /// among it, its lines counted from the body's first.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn;

    /// What names and places the page: its crumbs, its theme, its caption, the time its header shows, and whether what
    /// it shows is still in the set.
    fn identity(&self) -> &dyn Identity;

    /// The page's identity, to follow a rename of what it shows.
    fn identity_mut(&mut self) -> &mut dyn Identity;

    /// The keys the footer shows.
    fn shown_keys(&self, app: &App) -> Vec<KeyItem> {
        self.page_key_table(app)
            .into_iter()
            .filter(|item| item.shown)
            .collect()
    }

    /// Put the cursor on a row by its key, where the page has rows.
    fn go_to_row(&mut self, _app: &App, _row: &str) {}

    /// What the status line says while nothing else is said.
    fn resting_status(&self, _app: &App) -> String {
        String::new()
    }

    /// What the page does as one that animates, or None for a page drawn only when something changes.
    fn animated(&self) -> Option<&dyn Animated> {
        None
    }

    /// The screen with anything the page lays over its whole height drawn over it, such as an Inset Window.
    fn over_screen(&self, _app: &App, screen: Vec<Text>, _size: Size) -> Vec<Text> {
        screen
    }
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
pub fn clock_exact(seconds: Rational) -> String {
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

/// The lines a page's body has on a screen of a size: what the header, the status line, and the rule and the legend
/// under it leave, at least one.
pub fn body_room(page: &dyn Page, app: &App, width: usize, height: usize) -> usize {
    let legend = Legend {
        keys: &arrows_joined(page.shown_keys(app)),
    };
    let legend_lines = legend.lines(width).len();
    let rule_lines = usize::from(legend_lines > 0);
    let status_lines = 1;
    let taken = header_lines(page, height) + rule_lines + legend_lines + status_lines;
    height.saturating_sub(taken).max(1)
}

/// The whole screen of a page at a size: the header, the body, the status line, the rule and the legend.
pub fn page_lines(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    page_drawn(page, app, width, height).lines
}

/// The whole screen of a page at a size, with the map of what the body's widgets drew where, its lines counted from the
/// screen's top.
pub fn page_drawn(page: &dyn Page, app: &App, width: usize, height: usize) -> Drawn {
    let top = header(page, app, width, height);
    let legend = Legend {
        keys: &arrows_joined(page.shown_keys(app)),
    };
    let bottom = legend.lines(width);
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
    let room = body_room(page, app, width, height);
    let Drawn { mut lines, map } = page.drawn(app, width, room);
    lines.truncate(room);
    while lines.len() < room {
        lines.push(Text::default());
    }
    for line in &mut lines {
        line.truncate(width);
    }
    let mut map = map.below(top.len());
    let status_lines = 1;
    let heights = PartHeights {
        header: top.len(),
        body: lines.len(),
        status: status_lines,
        rule: rule.len(),
        legend: bottom.len(),
    };
    map.regions = heights.regions(width);
    let mut screen = top;
    screen.extend(lines);
    screen.push(status);
    screen.extend(rule);
    screen.extend(bottom);
    Drawn { lines: screen, map }
}

/// How many lines each part of a page's screen takes, top to bottom.
struct PartHeights {
    header: usize,
    body: usize,
    status: usize,
    rule: usize,
    legend: usize,
}

impl PartHeights {
    /// Where each part stands on a screen of a width, the rule between the status line and the legend part of neither.
    fn regions(&self, width: usize) -> Regions {
        let part = |top: usize, height: usize| {
            Some(Area {
                left: 0,
                top,
                size: Size { width, height },
            })
        };
        let body_top = self.header;
        let status_top = body_top + self.body;
        let legend_top = status_top + self.status + self.rule;
        Regions {
            header: part(0, self.header),
            body: part(body_top, self.body),
            status: part(status_top, self.status),
            legend: part(legend_top, self.legend),
            dialog: None,
        }
    }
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
    match page.identity().duration(app) {
        Duration::Nothing => String::new(),
        Duration::Seconds(seconds) => clock(seconds),
        Duration::Clock(text) => text,
    }
}

/// The header's lines: the crumbs, llamatron centered, the set and the save mark; the song and its length; then the rule or
/// the theme's stripe with the page's caption, and a blank line under the stripe where the screen has room.
pub fn header(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    let length = time_text(page, app);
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
    let set = named(labels::MSG_SET_CRUMB, &[(fill::FILE, file.as_str().into())]);
    let song = named(labels::MSG_SONG_CRUMB, &[(fill::SONG, song.into())]);
    let identity = page.identity();
    let crumbs = identity.crumbs(app).join(marks::MSG_CRUMB_SEPARATOR);
    let caption = identity.shown_caption(app);
    let stripe = identity.theme().map(|theme| Stripe {
        theme,
        caption: &caption,
    });
    let shown = Header {
        crumbs: &crumbs,
        set: &set,
        song: &song,
        save_mark: save_mark(app),
        length: &length,
        stripe,
    };
    shown.lines(Size { width, height })
}

/// How many lines the header takes.
pub fn header_lines(page: &dyn Page, height: usize) -> usize {
    Header::height(page.identity().theme().is_some(), height)
}

pub use drawing::cursor_mark;
use llamatron_math::Rational;
use llamatron_names::units::SECONDS_A_MINUTE;

/// A page's caption of what it edits: the kind of thing, in capitals, and its name.
pub fn editing_caption(what: &str, name: &str) -> String {
    let words = [(fill::WHAT, what.into()), (fill::NAME, name.into())];
    named(labels::MSG_EDITING_CAPTION, &words)
}

/// The crumb of a named thing a page shows.
pub fn item_crumb(name: &str) -> String {
    named(labels::MSG_ITEM_CRUMB, &[(fill::NAME, name.into())])
}

/// Follow a rename of the one named thing a page shows, a thing of a section of the set or the current song's tracks.
pub fn follow_name(name: &mut String, section: &str, renames: &Renames) {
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
    if section == Section::GROOVES && is_factory_groove(name) {
        return true;
    }
    app.document.get_setlist().get_item(section, name).is_some()
}
