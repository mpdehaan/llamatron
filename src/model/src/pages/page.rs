// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one of the set's objects, declared as data for every front end: its stripe, what stands above its tabs,
//! and where its tabs come from, in order; and the tabs it gives for an object as it stands.

use llamatron_core::editing::tab_name::TabName;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::{GeneratorOwner, GlobalRef, SongRef};
use crate::objects::global::GlobalSettings;
use crate::objects::song::settings::SongContext;
use crate::objects::song::Song;
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageList, PageTab, TabHead};
use crate::pages::sound_tabs::mixer_tabs;
use crate::pages::{
    CLIP_PAGE, DRAW_PAGE, GENERATOR_PAGE, GROOVE_PAGE, MIXERS_PAGE, PATTERN_PAGE, SCALE_PAGE,
    SCENE_PAGE, SET_PAGE, TRACK_PAGE,
};

/// A page: its stripe, what stands above its tabs, its sides where it has them, each a row of tabs of its own under a
/// stripe of its own, the first the one its tabs are on, and the sources of its tabs in order.
pub struct Page {
    stripe: PageStripe,
    head: PageHead,
    sides: &'static [PageSide],
    tabs: &'static [TabSource],
}

impl Page {
    pub const fn new(stripe: PageStripe, head: PageHead, tabs: &'static [TabSource]) -> Page {
        Page { stripe, head, sides: &[], tabs }
    }

    /// The page with sides, its tabs on the first.
    pub const fn with_sides(self, sides: &'static [PageSide]) -> Page {
        Page { sides, ..self }
    }

    /// The page that shows an object, from the registry.
    pub fn of(object: &PageObject) -> &'static Page {
        match object {
            PageObject::Holder(GeneratorOwner::Track(_)) => &TRACK_PAGE,
            PageObject::Holder(GeneratorOwner::Scene(_)) => &SCENE_PAGE,
            PageObject::Holder(GeneratorOwner::Clip(_)) => &CLIP_PAGE,
            PageObject::Generator(_) => &GENERATOR_PAGE,
            PageObject::Scale(_) => &SCALE_PAGE,
            PageObject::Draw(_) => &DRAW_PAGE,
            PageObject::Pattern(_) => &PATTERN_PAGE,
            PageObject::Groove(_) => &GROOVE_PAGE,
            PageObject::Mixers => &MIXERS_PAGE,
            PageObject::Set => &SET_PAGE,
        }
    }

    /// Its sides, none for a page of one row of tabs.
    pub fn sides(&self) -> &'static [PageSide] {
        self.sides
    }

    /// The stripe over the page on its side of a name, else over the page.
    pub fn stripe(&self, side: Option<TabName>) -> &PageStripe {
        let side = self.sides.iter().find(|shown| Some(shown.name) == side);
        side.map_or(&self.stripe, |side| &side.stripe)
    }

    /// The names of the page's tabs for an object as it stands, in order, a generator's and a list's read without
    /// building their rows.
    pub fn tab_names(&self, object: &PageObject, scope: ReadScope<'_>) -> Vec<TabName> {
        let later: Vec<TabName> = self.tabs.iter().filter_map(TabSource::own_tab_name).collect();
        self.tabs.iter().flat_map(|source| source.tab_names(object, scope, &later)).collect()
    }

    /// The page's tabs for an object as it stands, in order, its name above the first tab that is not a drawing of it
    /// where the page shows it there.
    pub fn tabs(&self, object: &PageObject, scope: ReadScope<'_>) -> Vec<PageTab> {
        let later: Vec<TabName> = self.tabs.iter().filter_map(TabSource::own_tab_name).collect();
        let mut tabs = Vec::new();
        let mut first_shown = None;
        for source in self.tabs {
            if first_shown.is_none() && !matches!(source, TabSource::Drawings(_)) {
                first_shown = Some(tabs.len());
            }
            tabs.extend(source.tabs(object, scope, &later));
        }
        let first_shown = first_shown.and_then(|place| tabs.get_mut(place));
        if let (PageHead::Name, Some(first)) = (self.head, first_shown) {
            first.head = object.own_name(scope).map(TabHead::Name);
        }
        tabs
    }
}

/// A side of a page: its name, and the stripe over the page while it is shown.
pub struct PageSide {
    pub name: TabName,
    pub stripe: PageStripe,
}

/// The stripe over a page: the group the page is of, and its caption.
#[derive(Clone, Copy)]
pub struct PageStripe {
    pub group: PageGroup,
    pub caption: PageCaption,
}

impl PageStripe {
    /// The caption of the page of an object as it stands; None for an object of another page.
    pub fn caption(&self, object: &PageObject, scope: ReadScope<'_>) -> Option<Caption> {
        match self.caption {
            PageCaption::Text(text) => Some(Caption::from_text(text)),
            PageCaption::Named(label) => Some(Caption::new(label, object.shown_name(scope)?)),
            PageCaption::Filled(caption) => caption(object, scope),
        }
    }
}

/// A page's caption: a text alone; a label before the name its object is shown by; or one worked out from its
/// object, as it stands.
#[derive(Clone, Copy)]
pub enum PageCaption {
    Text(&'static str),
    Named(&'static str),
    Filled(fn(&PageObject, ReadScope<'_>) -> Option<Caption>),
}

/// A page's caption as it stands: the words before the name the page is called by, that name, and the words after
/// it, each empty where there are none, as "DRUM KIT PATTERN:", "beat" and "8 VOICES".
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct Caption {
    pub label: String,
    pub name: String,
    pub after: String,
}

impl Caption {
    /// A caption of a label before a name.
    pub fn new(label: &str, name: String) -> Caption {
        Caption { label: label.to_string(), name, after: String::new() }
    }

    /// A caption that is a text alone, the text being its name.
    pub fn from_text(text: &str) -> Caption {
        Caption::new("", text.to_string())
    }

    /// The caption with words after its name.
    pub fn with_after(self, after: String) -> Caption {
        Caption { after, ..self }
    }
}

/// The group a page is of, which a front end may show by a color of its own: the song's arrangement and what plays in
/// it, the patterns, the generators, the scales, the grooves, the mixers, the instruments, the draws, or the set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum PageGroup {
    Arrange,
    Patterns,
    Generators,
    Scales,
    Grooves,
    Mixers,
    Instruments,
    Draws,
    Set,
}

/// What stands above a page's first tab that is not a drawing of its object: nothing, or the object's own name, typed in
/// a field of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHead {
    Nothing,
    Name,
}

/// Where some of a page's tabs come from: the object's own tabs of its rows, as its type's layout places them, but
/// those another source of the page places on their own; one of those tabs, where its source stands; the global
/// settings' tabs; the current song's tabs, the choice of the current song above the first; a tab for each generator the object holds
/// itself, the first starting a group of tabs or not; a tab that is a list of the object's; the tabs a front end draws
/// the object on, as it stands; or a tab for each of the current song's mixers.
#[derive(Clone, Copy)]
pub enum TabSource {
    Own(fn(&SharedRows) -> Vec<PageTab>),
    OwnTab(OwnTab),
    Global,
    CurrentSong,
    Mixers,
    Generators { is_group_start: bool },
    List(TabList),
    Drawings(TabDrawings),
}

/// The tabs a front end draws an object on: their names, as the object stands, and the lines of fields each shows over
/// its drawing.
#[derive(Clone, Copy)]
pub struct TabDrawings {
    pub names: fn(&PageObject, ReadScope<'_>) -> &'static [TabName],
    pub lines: fn(&PageObject, ReadScope<'_>) -> Vec<Vec<PageField>>,
}

/// One of the object's own tabs, placed where its source stands among the page's: the tabs its type's layout places,
/// and the tab's name.
#[derive(Clone, Copy)]
pub struct OwnTab {
    pub placed: fn(&SharedRows) -> Vec<PageTab>,
    pub name: TabName,
}

impl TabSource {
    /// The name of the own tab the source places on its own; none for another source.
    fn own_tab_name(&self) -> Option<TabName> {
        let TabSource::OwnTab(own_tab) = self else { return None };
        Some(own_tab.name)
    }

    /// The names of the tabs the source gives for an object as it stands: a generator's from its kind's layout and a
    /// list's its own, neither building rows; any other's from its tabs.
    fn tab_names(
        &self,
        object: &PageObject,
        scope: ReadScope<'_>,
        later: &[TabName],
    ) -> Vec<TabName> {
        match self {
            TabSource::Generators { .. } => {
                object.generators(scope).iter().filter_map(|each| each.tab_name(scope)).collect()
            }
            TabSource::List(list) => vec![list.name],
            _ => self.tabs(object, scope, later).into_iter().map(|tab| tab.name).collect(),
        }
    }

    /// The tabs the source gives for an object as it stands, those placed on settings on the rows of the settings' own
    /// object.
    fn tabs(&self, object: &PageObject, scope: ReadScope<'_>, later: &[TabName]) -> Vec<PageTab> {
        let own = |placed: fn(&SharedRows) -> Vec<PageTab>| {
            object.rows().map_or_else(Vec::new, |rows| placed(&rows))
        };
        match self {
            TabSource::Own(placed) => {
                own(*placed).into_iter().filter(|tab| !later.contains(&tab.name)).collect()
            }
            TabSource::OwnTab(own_tab) => {
                own(own_tab.placed).into_iter().filter(|tab| tab.name == own_tab.name).collect()
            }
            TabSource::Mixers => mixer_tabs(scope),
            TabSource::Global => PageTab::all_placed::<GlobalSettings, ()>(&GlobalRef.shared()),
            TabSource::CurrentSong => {
                let mut tabs = PageTab::all_placed::<Song, SongContext<'_>>(&SongRef.shared());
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
            TabSource::Drawings(drawings) => {
                let lines = (drawings.lines)(object, scope);
                let tab = |name: &TabName| PageTab { lines: lines.clone(), ..PageTab::new(*name) };
                (drawings.names)(object, scope).iter().map(tab).collect()
            }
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
