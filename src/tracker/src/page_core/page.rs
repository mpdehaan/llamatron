// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits that pages and dialogs implement, and how a page is drawn on the screen.

use crate::dialogs::DialogAnswer;
use crate::document::history::Renames;
use crate::document::named::is_factory_groove;
use crate::keybindings::KeyClass;
use crate::keys::shown::{arrows_joined, in_order, KeyItem};
use crate::prelude::*;
use crate::screen::drawing::Styles;
use crate::screen::themes::Color;
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Size, WidgetArea};
use crate::widgets::map::{Map, PageRegions};
use crate::widgets::panels::frame::Frame;
use crate::widgets::panels::header::{Header, Stripe};
use crate::widgets::panels::legend::Legend;
use crate::widgets::panels::status_line::StatusLine;

pub enum ReportedTime {
    Nothing,
    Seconds(Option<f64>),
    Clock(String),
}

pub trait HasKeyClass {
    fn name(&self) -> &'static str;

    fn class(&self) -> &'static KeyClass;
}

pub trait Identity: HasKeyClass {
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
        crumbs.last().map(|crumb| crumb.to_uppercase()).unwrap_or_default()
    }
    fn duration(&self, _app: &App) -> ReportedTime {
        ReportedTime::Nothing
    }
    fn follow_renames(&mut self, _renames: &Renames) {}
    fn still_exists(&self, _app: &App) -> bool {
        true
    }
}

#[derive(Default)]
pub struct PageImage {
    pub lines: Vec<Text>,
    pub map: Map,
}

impl PageImage {
    pub(crate) fn unmapped(lines: Vec<Text>) -> PageImage {
        PageImage { lines, map: Map::default() }
    }
}

pub trait Keyed: HasKeyClass {
    fn keys(&self, app: &App) -> Vec<KeyItem>;

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str);

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        in_order(self.class(), self.keys(app))
    }

    fn takes_text(&self) -> bool {
        false
    }

    fn type_text(&mut self, _app: &mut App, _character: char) {}

    fn answered(&mut self, _app: &mut App, _answer: DialogAnswer) {}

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

pub(crate) enum Layer {
    Page(Box<dyn Page>),
    Dialog(Box<dyn Dialog>),
}

impl Layer {
    pub(crate) fn keyed(&self) -> &dyn Keyed {
        match self {
            Layer::Page(page) => page.as_ref(),
            Layer::Dialog(dialog) => dialog.as_ref(),
        }
    }

    pub(crate) fn keyed_mut(&mut self) -> &mut dyn Keyed {
        match self {
            Layer::Page(page) => page.as_mut(),
            Layer::Dialog(dialog) => dialog.as_mut(),
        }
    }

    pub(crate) fn page(&self) -> Option<&dyn Page> {
        match self {
            Layer::Page(page) => Some(page.as_ref()),
            Layer::Dialog(_) => None,
        }
    }

    pub(crate) fn page_mut(&mut self) -> Option<&mut Box<dyn Page>> {
        match self {
            Layer::Page(page) => Some(page),
            Layer::Dialog(_) => None,
        }
    }

    pub(crate) fn dialog(&self) -> Option<&dyn Dialog> {
        match self {
            Layer::Dialog(dialog) => Some(dialog.as_ref()),
            Layer::Page(_) => None,
        }
    }

    pub(crate) fn is_dialog(&self) -> bool {
        matches!(self, Layer::Dialog(_))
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
    fn drawn(&self, app: &App, width: usize, height: usize) -> PageImage;

    fn identity(&self) -> &dyn Identity;

    fn identity_mut(&mut self) -> &mut dyn Identity;

    fn shown_keys(&self, app: &App) -> Vec<KeyItem> {
        self.page_key_table(app).into_iter().filter(|item| item.shown).collect()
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

    /// The lines the page keeps for its legend however few the keys where the cursor stands take, so that nothing
    /// above the legend moves as the cursor does.
    fn reserved_legend_lines(&self) -> usize {
        0
    }

    fn over_screen(&self, _app: &App, screen: Vec<Text>, _size: Size) -> Vec<Text> {
        screen
    }
}

pub(crate) fn clock(seconds: Option<f64>) -> String {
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
pub(crate) fn clock_from_rational(seconds: Rational) -> String {
    let total = seconds.round();
    named(
        marks::MSG_CLOCK,
        &[
            (fill::MINUTES, ((total / SECONDS_A_MINUTE as i128) as i64).into()),
            (fill::SECONDS, ((total % SECONDS_A_MINUTE as i128) as i64).into()),
        ],
    )
}

/// The lines a page's legend takes with the cursor where it stands.
pub(crate) fn legend_lines(page: &dyn Page, app: &App, width: usize) -> usize {
    Legend { keys: &arrows_joined(page.shown_keys(app)) }.lines(width).len()
}

/// What the most lines a page's legend takes depend on: the screen's width, the set as edited, and how many places the
/// cursor can stand at, which opening a section or adding a row changes. A page counts the lines again only when it
/// changes, since counting reads the keys at every place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct LegendCount {
    pub(crate) width: usize,
    pub(crate) revision: u64,
    pub(crate) places: usize,
}

/// The lines a page's legend is drawn in: as many as it takes, or more where the page reserves more.
fn legend_height(page: &dyn Page, app: &App, width: usize) -> usize {
    legend_lines(page, app, width).max(page.reserved_legend_lines())
}

pub fn body_room(page: &dyn Page, app: &App, width: usize, height: usize) -> usize {
    let legend_lines = legend_height(page, app, width);
    let rule_lines = usize::from(legend_lines > 0);
    let status_lines = 1;
    let used_lines = header_lines(page, height) + rule_lines + legend_lines + status_lines;
    height.saturating_sub(used_lines).max(1)
}

pub fn page_lines(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    page_drawn(page, app, width, height).lines
}

pub(crate) fn page_drawn(page: &dyn Page, app: &App, width: usize, height: usize) -> PageImage {
    let top = header(page, app, width, height);
    let legend = Legend { keys: &arrows_joined(page.shown_keys(app)) };
    let bottom = legend.padded_lines(width, legend_height(page, app, width));
    let rule = if bottom.is_empty() {
        Vec::new()
    } else {
        vec![Text::styled(&Frame::new(Weight::Light).run(width), Styles::DIM)]
    };
    let message = app.status.text();
    let resting;
    let shown = if message.is_empty() {
        resting = page.resting_status(app);
        resting.as_str()
    } else {
        message
    };
    let status = StatusLine { message: shown, is_refusal: app.status.is_refusal() }.line(width);
    let room = body_room(page, app, width, height);
    let PageImage { mut lines, map } = page.drawn(app, width, room);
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
    PageImage { lines: screen, map }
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
    fn regions(&self, width: usize) -> PageRegions {
        let part = |top: usize, height: usize| {
            Some(WidgetArea { left: 0, top, size: Size { width, height } })
        };
        let body_top = self.header;
        let status_top = body_top + self.body;
        let legend_top = status_top + self.status + self.rule;
        PageRegions {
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
        ReportedTime::Nothing => String::new(),
        ReportedTime::Seconds(seconds) => clock(seconds),
        ReportedTime::Clock(text) => text,
    }
}

pub(crate) fn header(page: &dyn Page, app: &App, width: usize, height: usize) -> Vec<Text> {
    let length = time_text(page, app);
    let file = app.document.file_name().unwrap_or_else(|| labels::MSG_NO_FILE_CRUMB.to_string());
    let song = app.document.current_song_name();
    let song = if song.is_empty() { marks::MSG_NONE_SHOWN } else { song };
    let set = named(labels::MSG_SET_CRUMB, &[(fill::FILE, file.as_str().into())]);
    let song = named(labels::MSG_SONG_CRUMB, &[(fill::SONG, song.into())]);
    let identity = page.identity();
    let caption = identity.caption_text(app);
    let stripe = identity.theme().map(|theme| Stripe { theme, caption: &caption });
    let shown =
        Header { set: &set, song: &song, save_mark: save_mark(app), length: &length, stripe };
    shown.lines(Size { width, height })
}

pub fn header_lines(page: &dyn Page, height: usize) -> usize {
    Header::height(page.identity().theme().is_some(), height)
}

use llamatron_math::constants::units::SECONDS_A_MINUTE;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;

pub(crate) fn editing_caption(what: &str, name: &str) -> String {
    let words = [(fill::WHAT, what.into()), (fill::NAME, name.into())];
    named(labels::MSG_EDITING_CAPTION, &words)
}

pub(crate) fn item_crumb(name: &str) -> String {
    named(labels::MSG_ITEM_CRUMB, &[(fill::NAME, name.into())])
}

pub(crate) fn follow_name(name: &mut String, section: &str, renames: &Renames) {
    if let Some(new) = renames.new_name(section, name) {
        *name = new.to_string();
    }
}

pub(crate) fn named_exists(app: &App, section: &str, name: &str) -> bool {
    use file_format::SetSectionWords;
    if section == SetSectionWords::TRACKS {
        return app.document.song().track(name).is_some();
    }
    if section == SetSectionWords::GROOVES && is_factory_groove(name) {
        return true;
    }
    app.document.setlist().item(section, name).is_some()
}
