// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a program gives the reader: what it drew, where its cursor and regions are, the marks it draws with, and a way
//! to press a key.

/// A rectangle of the screen, in terminal cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
}

/// Where the screen's header, status line, legend and open dialog are drawn, each where the screen has one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Regions {
    pub header: Option<Area>,
    pub status: Option<Area>,
    pub legend: Option<Area>,
    pub dialog: Option<Area>,
}

/// One drawing of the screen: its lines as a person reads them, where its cursor is, and its regions.
pub struct ScreenImage {
    pub lines: Vec<String>,
    pub cursor: Option<Area>,
    pub regions: Regions,
}

/// The marks the reader looks for: the cursor's mark beside a row, and the box characters of a tab's edge, a
/// double-lined box and a dialog's frame.
#[derive(Clone, Copy)]
pub struct Marks {
    pub cursor: &'static str,
    pub bottom_left: &'static str,
    pub double_top_left: &'static str,
    pub double_top_right: &'static str,
    pub double_bottom_left: &'static str,
    pub bar: &'static str,
    pub double_bar: &'static str,
    pub heavy_bar: &'static str,
}

/// An arrow key, named by its direction.
#[derive(Clone, Copy)]
pub enum Arrow {
    Up,
    Down,
    Left,
    Right,
}

/// A program whose screen the reader reads and whose keys it presses.
pub trait Screenable {
    /// The screen as it is now drawn.
    fn drawn(&self) -> ScreenImage;
    /// Press a key as a person does.
    fn press_key(&mut self, key: &str);
    /// The key a direction's arrow is pressed as.
    fn arrow_key(&self, arrow: Arrow) -> &'static str;
    /// The marks the program draws with.
    fn marks(&self) -> Marks;
}

/// A key as a page's legend shows it: its label, the word for what it does, and the key that presses it.
pub trait LegendKey {
    fn label(&self) -> &'static str;
    fn what(&self) -> &'static str;
    fn first_key(&self) -> &'static str;
}
