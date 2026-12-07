// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits that pages and dialogs implement, and how a page is drawn on the screen.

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

pub enum Duration {
    Nothing,
    Seconds(Option<f64>),
    Clock(String),
}

pub trait Named {
    fn name(&self) -> &'static str;

    fn class(&self) -> &'static KeyClass;
}

pub trait Identity: Named {
    fn crumbs(&self, app: &App) -> Vec<String>;
    fn theme(&self) -> Option<Color> {
        None
    }
    fn caption(&self, _app: &App) -> Option<String> {
        None
    }
    fn caption_text(&self, app: &App) -> String {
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
    fn follow_renames(&mut self, _renames: &Renames) {}
    fn still_exists(&self, _app: &App) -> bool {
        true
    }
}

#[derive(Default)]
pub struct Drawn {
    pub lines: Vec<Text>,
    pub map: Map,
}

impl Drawn {
    pub fn unmapped(lines: Vec<Text>) -> Drawn {
        Drawn {
            lines,
            map: Map::default(),
        }
    }
}

pub trait Keyed: Named {
    fn keys(&self, app: &App) -> Vec<KeyItem>;

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str);

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        in_order(self.class(), self.keys(app))
    }

    fn takes_text(&self) -> bool {
        false
    }

    fn type_text(&mut self, _app: &mut App, _character: char) {}

    fn answered(&mut self, _app: &mut App, _answer: Answer) {}

    /// The tracker calls this when the layer above has closed and this one is on top again.
    fn returned_to(&mut self, _app: &mut App) {}

    /// The tracker calls this before drawing and before each key.
    fn lay_out(&mut self, _app: &App, _screen: Size) {}
}

pub trait Dialog: Keyed {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text>;

    fn shift(&self) -> usize {
        0
    }
}

pub enum Layer {
    Page(Box<dyn Page>),
    Dialog(Box<dyn Dialog>),
    NotPorted(NotPorted),
}

impl Layer {
    pub fn keyed(&self) -> &dyn Keyed {
        match self {
            Layer::Page(page) => page.as_ref(),
            Layer::Dialog(dialog) => dialog.as_ref(),
            Layer::NotPorted(page) => page,
        }
    }

    pub fn keyed_mut(&mut self) -> &mut dyn Keyed {
        match self {
            Layer::Page(page) => page.as_mut(),
            Layer::Dialog(dialog) => dialog.as_mut(),
            Layer::NotPorted(page) => page,
        }
    }

    pub fn page(&self) -> Option<&dyn Page> {
        match self {
            Layer::Page(page) => Some(page.as_ref()),
            Layer::Dialog(_) => None,
            Layer::NotPorted(page) => Some(page),
        }
    }

    pub fn page_mut(&mut self) -> Option<&mut Box<dyn Page>> {
        match self {
            Layer::Page(page) => Some(page),
            Layer::Dialog(_) | Layer::NotPorted(_) => None,
        }
    }

    pub fn dialog(&self) -> Option<&dyn Dialog> {
        match self {
            Layer::Dialog(dialog) => Some(dialog.as_ref()),
            Layer::Page(_) | Layer::NotPorted(_) => None,
        }
    }

    pub fn is_dialog(&self) -> bool {
        matches!(self, Layer::Dialog(_))
    }

    pub fn is_not_ported(&self) -> bool {
        matches!(self, Layer::NotPorted(_))
    }

    pub fn stack_name(&self) -> &str {
        match self {
            Layer::NotPorted(page) => &page.name,
            Layer::Page(_) | Layer::Dialog(_) => self.keyed().name(),
        }
    }
}

pub trait Animated {
    fn frame_interval(&self) -> Option<std::time::Duration>;

    fn launch_visualizer(&self, app: &App, mode: &str);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenOwner {
    ThisPage,
    /// The page that opened this one.
    PageUnder,
}

pub trait Page: Keyed {
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn;

    fn identity(&self) -> &dyn Identity;

    fn identity_mut(&mut self) -> &mut dyn Identity;

    fn shown_keys(&self, app: &App) -> Vec<KeyItem> {
        self.page_key_table(app)
            .into_iter()
            .filter(|item| item.shown)
            .collect()
    }

    fn go_to_row(&mut self, _app: &App, _row: &str) {}

    /// The page whose leaving stops a Listen started here.
    fn listen_owner(&self) -> ListenOwner {
        ListenOwner::ThisPage
    }

    fn resting_status(&self, _app: &App) -> String {
        String::new()
    }

    fn animated(&self) -> Option<&dyn Animated> {
        None
    }

    fn over_screen(&self, _app: &App, screen: Vec<Text>, _size: Size) -> Vec<Text> {
        screen
    }
}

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

/// Rounds half to even.
pub fn clock_from_rational(seconds: Rational) -> String {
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

pub fn body_room(page: &dyn Page, app: &App, width: usize, height: usize) -> usize {
    let legend = Legend {
        keys: &arrows_joined(page.shown_keys(app)),
    };
    let legend_lines = legend.lines(width).len();
    let rule_lines = usize::from(legend_lines > 0);
    let status_lines = 1;
    let used_lines = header_lines(page, height) + rule_lines + legend_lines + status_lines;
    height.saturating_sub(used_lines).max(1)
}

pub fn page_lines(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    page_drawn(page, app, width, height).lines
}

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
            &Frame::new(Weight::Light).run(width),
            Style::DIM,
        )]
    };
    let message = app.status.text();
    let resting;
    let shown = if message.is_empty() {
        resting = page.resting_status(app);
        resting.as_str()
    } else {
        message
    };
    let status = StatusLine {
        message: shown,
        is_refusal: app.status.is_refusal(),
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

struct PartHeights {
    header: usize,
    body: usize,
    status: usize,
    rule: usize,
    legend: usize,
}

impl PartHeights {
    /// The line between the status line and the legend is in neither.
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

fn save_mark(app: &App) -> &'static str {
    if app.session.recording {
        return "";
    }
    let document = &app.document;
    if document.path().is_none() {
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

pub fn header(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    let length = time_text(page, app);
    let file = app
        .document
        .file_name()
        .unwrap_or_else(|| labels::MSG_NO_FILE_CRUMB.to_string());
    let song = app.document.current_song_name();
    let song = if song.is_empty() {
        marks::MSG_NONE_SHOWN
    } else {
        song
    };
    let set = named(labels::MSG_SET_CRUMB, &[(fill::FILE, file.as_str().into())]);
    let song = named(labels::MSG_SONG_CRUMB, &[(fill::SONG, song.into())]);
    let identity = page.identity();
    let caption = identity.caption_text(app);
    let stripe = identity.theme().map(|theme| Stripe {
        theme,
        caption: &caption,
    });
    let shown = Header {
        set: &set,
        song: &song,
        save_mark: save_mark(app),
        length: &length,
        stripe,
    };
    shown.lines(Size { width, height })
}

pub fn header_lines(page: &dyn Page, height: usize) -> usize {
    Header::height(page.identity().theme().is_some(), height)
}

pub use drawing::cursor_mark;
use llamatron_math::Rational;
use llamatron_names::units::SECONDS_A_MINUTE;

pub fn editing_caption(what: &str, name: &str) -> String {
    let words = [(fill::WHAT, what.into()), (fill::NAME, name.into())];
    named(labels::MSG_EDITING_CAPTION, &words)
}

pub fn item_crumb(name: &str) -> String {
    named(labels::MSG_ITEM_CRUMB, &[(fill::NAME, name.into())])
}

pub fn follow_name(name: &mut String, section: &str, renames: &Renames) {
    if let Some(new) = renames.new_name(section, name) {
        *name = new.to_string();
    }
}

pub fn named_exists(app: &App, section: &str, name: &str) -> bool {
    use llamatron_names::file_format::Section;
    if section == Section::TRACKS {
        return app.document.song().track(name).is_some();
    }
    if section == Section::GROOVES && is_factory_groove(name) {
        return true;
    }
    app.document.setlist().item(section, name).is_some()
}
