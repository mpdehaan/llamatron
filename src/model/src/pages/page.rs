// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one of the set's objects, declared as data for every front end: what stands above its tabs, and where its
//! tabs come from, in order; and the tabs it gives for an object as it stands.

use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::tab_name::TabName;

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::{GeneratorOwner, SongRef};
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageList, PageTab, TabHead};
use crate::pages::{CLIP_PAGE, GENERATOR_PAGE, SCENE_PAGE, SET_PAGE, TRACK_PAGE};

/// A page: what stands above its tabs, its sides where it has them, each a row of tabs of its own, the first the one
/// its tabs are on, and the sources of its tabs in order.
pub struct Page {
    head: PageHead,
    sides: &'static [TabName],
    tabs: &'static [TabSource],
}

impl Page {
    pub const fn new(head: PageHead, tabs: &'static [TabSource]) -> Page {
        Page { head, sides: &[], tabs }
    }

    /// The page with sides, its tabs on the first.
    pub const fn with_sides(self, sides: &'static [TabName]) -> Page {
        Page { sides, ..self }
    }

    /// The page that shows an object, from the registry.
    pub fn of(object: &PageObject) -> &'static Page {
        match object {
            PageObject::Holder(GeneratorOwner::Track(_)) => &TRACK_PAGE,
            PageObject::Holder(GeneratorOwner::Scene(_)) => &SCENE_PAGE,
            PageObject::Holder(GeneratorOwner::Clip(_)) => &CLIP_PAGE,
            PageObject::Generator(_) => &GENERATOR_PAGE,
            PageObject::Set => &SET_PAGE,
        }
    }

    /// Its sides, none for a page of one row of tabs.
    pub fn sides(&self) -> &'static [TabName] {
        self.sides
    }

    /// The page's tabs for an object as it stands, in order, its name above the first where the page shows it there.
    pub fn tabs(&self, object: &PageObject, scope: ReadScope<'_>) -> Vec<PageTab> {
        let mut tabs: Vec<PageTab> =
            self.tabs.iter().flat_map(|source| source.tabs(object, scope)).collect();
        if let (PageHead::Name, Some(first)) = (self.head, tabs.first_mut()) {
            first.head = object.own_name(scope).map(TabHead::Name);
        }
        tabs
    }
}

/// What stands above a page's first tab: nothing, or the object's own name, typed in a field of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHead {
    Nothing,
    Name,
}

/// Where some of a page's tabs come from: the object's own tabs as its layout places them; the current song's tabs, the
/// choice of the current song above the first; a tab for each generator the object holds itself, the first starting a
/// group of tabs or not; or a tab that is a list of the object's.
#[derive(Clone, Copy)]
pub enum TabSource {
    Own(fn() -> Vec<SettingsTab>),
    CurrentSong(fn() -> Vec<SettingsTab>),
    Generators { is_group_start: bool },
    List(TabList),
}

impl TabSource {
    /// The tabs the source gives for an object as it stands, those placed on settings on the rows of the settings' own
    /// object.
    fn tabs(&self, object: &PageObject, scope: ReadScope<'_>) -> Vec<PageTab> {
        match self {
            TabSource::Own(placed) => PageTab::all_placed(*placed, &object.rows()),
            TabSource::CurrentSong(placed) => {
                let mut tabs = PageTab::all_placed(*placed, &SongRef.shared());
                if let Some(first) = tabs.first_mut() {
                    first.head = Some(TabHead::CurrentSong(scope.song_name().to_string()));
                }
                tabs
            }
            TabSource::Generators { is_group_start } => {
                let tab = |(place, generator): (usize, GeneratorAddress)| {
                    let tab = generator.tab(scope)?;
                    Some(PageTab { is_group_start: *is_group_start && place == 0, ..tab })
                };
                object.generators(scope).into_iter().enumerate().filter_map(tab).collect()
            }
            TabSource::List(list) => vec![list.tab(object, scope)],
        }
    }
}

/// A tab that is a list of an object's: its name, its list's heading, the words naming each item the object lists,
/// and whether the list scrolls in a box of its own.
#[derive(Clone, Copy)]
pub struct TabList {
    pub name: TabName,
    pub heading: &'static str,
    pub rows: fn(&PageObject, ReadScope<'_>) -> Vec<String>,
    pub is_scrolled: bool,
}

impl TabList {
    /// The tab of the list as the object holds it.
    fn tab(&self, object: &PageObject, scope: ReadScope<'_>) -> PageTab {
        let rows = (self.rows)(object, scope);
        let list = PageList { heading: self.heading, rows, is_scrolled: self.is_scrolled };
        PageTab { list: Some(list), ..PageTab::new(self.name) }
    }
}
