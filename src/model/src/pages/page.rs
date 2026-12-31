// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one of the set's objects, declared as data for every front end: the kind of thing it shows, what is above
//! its tabs, where its tabs come from, in order, and the groups they are in; and the tabs it gives for an object as it is
//! now.

#[cfg(any(test, feature = "testing"))]
use std::cell::Cell;

use llamatron_core::editing::tab_name::TabName;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::scope::ReadScope;
use crate::addresses::{GeneratorOwner, SongRef};
use crate::commands::bars::{Bar, PAGE_BUTTONS};
use crate::objects::song::settings::SongContext;
use crate::objects::song::Song;
use crate::pages::artwork::PageArtwork;
use crate::pages::page_kind::PageKind;
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageList, PageTab};
use crate::pages::sound_tabs::add_sound_tabs;
use crate::pages::tab_builder::{TabBuilder, WantedTabs};
use crate::pages::{
    CHORD_PAGE, CLIP_PAGE, DRAW_PAGE, GLOBAL_PAGE, GROOVE_PAGE, INSTRUMENT_PAGE, MIXER_PAGE,
    PATTERN_PAGE, SCALE_PAGE, SCENE_PAGE, SET_PAGE, SONG_ARTWORK, TAB_WINDOW, TRACK_PAGE,
};

#[cfg(any(test, feature = "testing"))]
std::thread_local! {
    /// How many times this thread worked out the tabs of a page.
    static TIMES_TABS_BUILT: Cell<usize> = const { Cell::new(0) };
}

/// How many times this thread worked out the tabs of a page, for a test that a key works out no more than it shows.
#[cfg(any(test, feature = "testing"))]
pub fn times_tabs_built() -> usize {
    TIMES_TABS_BUILT.get()
}

/// A page: the kind of thing it shows, where the line over the page has a place for it; what is above its tabs, where
/// its tabs come from and the groups they are in, and the picture printed under its glass, where it has one.
pub struct Page {
    kind: Option<&'static PageKind>,
    head: PageHead,
    tabs: PageTabs,
    artwork: Option<PageArtwork>,
}

/// Where a page's tabs come from, in order, and the groups they are in, each group by the names of its tabs, a small
/// gap drawn before each group but the first; a tab no group names is in the group of the tab before it. The bars of
/// buttons are under every tab. The page opens on the tab it names, else on its first. The tabs of the object's own that
/// it names as windows are not among the page's: each is shown in a window of settings over the page.
#[derive(Clone, Copy)]
pub struct PageTabs {
    sources: &'static [TabSource],
    groups: &'static [&'static [TabName]],
    buttons: &'static [&'static Bar],
    opens_on: Option<TabName>,
    windows: &'static [TabName],
}

impl PageTabs {
    /// Tabs from their sources, in no groups, over the buttons of an item's page, none of them in a window.
    pub const fn new(sources: &'static [TabSource]) -> PageTabs {
        PageTabs { sources, groups: &[], buttons: &PAGE_BUTTONS, opens_on: None, windows: &[] }
    }

    /// The tabs, those of the object's own of some names each in a window of settings of its own.
    pub const fn with_windows(self, windows: &'static [TabName]) -> PageTabs {
        PageTabs { windows, ..self }
    }

    /// The tabs of a page that opens on the one named.
    pub const fn with_opens_on(self, tab: TabName) -> PageTabs {
        PageTabs { opens_on: Some(tab), ..self }
    }

    /// The tabs in groups, each by the names of its tabs.
    pub const fn with_groups(self, groups: &'static [&'static [TabName]]) -> PageTabs {
        PageTabs { groups, ..self }
    }

    /// The tabs over other bars of buttons.
    pub const fn with_buttons(self, buttons: &'static [&'static Bar]) -> PageTabs {
        PageTabs { buttons, ..self }
    }

    /// The place among the groups of the group that names a tab; none where no group names it.
    fn group(&self, name: TabName) -> Option<usize> {
        self.groups.iter().position(|group| group.contains(&name))
    }

    /// Each tab built marked where it starts a group: where it is in a group other than the tab added before it.
    fn mark_group_starts(&self, tabs: &mut TabBuilder) {
        let mut group_before = None;
        for name in tabs.names().to_vec() {
            let group = self.group(name).or(group_before);
            if let Some(tab) = tabs.tab_mut(name) {
                tab.is_group_start = group.is_some() && group != group_before;
            }
            group_before = group;
        }
    }
}

impl Page {
    pub const fn new(
        kind: Option<&'static PageKind>,
        head: PageHead,
        tabs: PageTabs,
        artwork: Option<PageArtwork>,
    ) -> Page {
        Page { kind, head, tabs, artwork }
    }

    /// The page that shows an object, from the registry.
    pub fn of(object: &PageObject) -> &'static Page {
        match object {
            PageObject::Holder(GeneratorOwner::Track(_)) => &TRACK_PAGE,
            PageObject::Instrument(_) => &INSTRUMENT_PAGE,
            PageObject::Scene(_) => &SCENE_PAGE,
            PageObject::Holder(GeneratorOwner::Clip(_)) => &CLIP_PAGE,
            PageObject::Scale(_) => &SCALE_PAGE,
            PageObject::Draw(_) => &DRAW_PAGE,
            PageObject::Pattern(_) => &PATTERN_PAGE,
            PageObject::Groove(_) => &GROOVE_PAGE,
            PageObject::Mixer(_) => &MIXER_PAGE,
            PageObject::Set => &SET_PAGE,
            PageObject::Global => &GLOBAL_PAGE,
            PageObject::Chord(_) => &CHORD_PAGE,
            PageObject::Window { .. } => &TAB_WINDOW,
        }
    }

    /// The title of the window of settings that an object's page is shown in, over another page; none for an object whose
    /// page is on the glass.
    pub fn window_title(object: &PageObject) -> Option<String> {
        match (Page::of(object).head, object) {
            (PageHead::WindowTitle(title), _) => Some(title.to_string()),
            (_, PageObject::Window { name, .. }) => Some(name.label()),
            _ => None,
        }
    }

    /// The tabs of its object that the page shows each in a window of settings of its own.
    pub fn windows(&self) -> &'static [TabName] {
        self.tabs.windows
    }

    /// Every tab of the object's own that the page places, on the page or in a window, by the object's rows.
    fn own_tabs(&self, object: &PageObject) -> Vec<PageTab> {
        let Some(rows) = object.rows() else { return Vec::new() };
        let own = self.tabs.sources.iter().filter_map(|source| match source {
            TabSource::Own(placed) => Some(placed(&rows)),
            _ => None,
        });
        own.flatten().collect()
    }

    /// The bars of buttons under the page.
    pub fn bars(&self) -> &'static [&'static Bar] {
        self.tabs.buttons
    }

    /// The kind of thing the page shows; none for a page for which the line over the page has no place.
    pub fn kind(&self) -> Option<&'static PageKind> {
        self.kind
    }

    /// The picture printed under the page's glass, where it has one.
    pub fn artwork(&self) -> Option<&PageArtwork> {
        self.artwork.as_ref()
    }

    /// The page's tabs for an object as it is now, in order.
    pub fn tabs(&self, object: &PageObject, scope: ReadScope<'_>) -> Vec<PageTab> {
        #[cfg(any(test, feature = "testing"))]
        TIMES_TABS_BUILT.set(TIMES_TABS_BUILT.get() + 1);
        self.built_tabs(object, scope, WantedTabs::Every)
    }

    /// The page's tab of a name for an object as it is now, the one it opens on where none is named; none where the page
    /// has no such tab.
    pub fn tab(
        &self,
        object: &PageObject,
        scope: ReadScope<'_>,
        name: Option<TabName>,
    ) -> Option<PageTab> {
        let wanted = name.or(self.tabs.opens_on).map_or(WantedTabs::First, WantedTabs::Named);
        self.built_tabs(object, scope, wanted).into_iter().next()
    }

    /// The tabs wanted of the page's for an object as it is now, in order, its name above the first tab that is not a
    /// drawing of it where the page shows it there; each tab has the picture of its source, else the page's.
    fn built_tabs(
        &self,
        object: &PageObject,
        scope: ReadScope<'_>,
        wanted: WantedTabs,
    ) -> Vec<PageTab> {
        let in_windows = self.windows();
        let mut tabs = TabBuilder::new(wanted);
        let mut first_shown = None;
        for source in self.tabs.sources {
            if source.joins(&mut tabs, object, scope) {
                continue;
            }
            if first_shown.is_none() && !matches!(source, TabSource::Drawings(_)) {
                first_shown = Some(tabs.names().len());
            }
            let artwork = source.artwork().or_else(|| self.artwork.clone());
            tabs.change_added(
                |tabs| source.add_tabs(tabs, TabOwner { object, scope, in_windows }),
                |tab| tab.artwork.clone_from(&artwork),
            );
        }
        let first_shown = first_shown.and_then(|place| tabs.names().get(place).copied());
        let first_shown = first_shown.and_then(|name| tabs.tab_mut(name));
        if let (PageHead::Name, Some(first)) = (self.head, first_shown) {
            first.typed_name = object.own_name(scope);
        }
        self.tabs.mark_group_starts(&mut tabs);
        tabs.into_tabs()
    }

    /// The name of the tab the page shows for an object as it is now: the one chosen, else the one the page opens on,
    /// where the page has it; else, where that was one of the tabs of a part whose type now has fewer, the part's first;
    /// else the page's first; none for a page of no tabs.
    pub fn shown_tab(
        &self,
        object: &PageObject,
        scope: ReadScope<'_>,
        chosen: Option<TabName>,
    ) -> Option<TabName> {
        let mut names = self.tab_names(object, scope);
        let first = names.next()?;
        let wanted = chosen.or(self.tabs.opens_on).filter(|wanted| *wanted != first);
        let Some(wanted) = wanted else { return Some(first) };
        let first_of_part = wanted.with_index_in_part(0);
        let near: Vec<TabName> =
            names.filter(|name| *name == wanted || *name == first_of_part).collect();
        near.iter().find(|name| **name == wanted).or(near.first()).copied().or(Some(first))
    }

    /// The names of the page's tabs for an object as it is now, in order, each source asked only once a name of it is.
    fn tab_names<'p>(
        &'p self,
        object: &'p PageObject,
        scope: ReadScope<'p>,
    ) -> impl Iterator<Item = TabName> + 'p {
        let in_windows = self.windows();
        let names =
            move |source: &TabSource| source.tab_names(TabOwner { object, scope, in_windows });
        self.tabs.sources.iter().flat_map(names)
    }
}

/// What is above a page's first tab that is not a drawing of its object: nothing; the object's own name, typed in a
/// field of its own; or the title of the window of settings the page is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHead {
    Nothing,
    Name,
    WindowTitle(&'static str),
}

/// Where some of a page's tabs come from: the object's own tabs of its rows, as its type's layout places them, but
/// those that its page shows each in a window; the one of them that a window of settings shows; the current song's tabs,
/// the song's name above the first; the tabs of the parts of the sound that the object is, an instrument's or a mixer's;
/// a tab for each generator built into the object; a list of the object's, on a tab of its own or joining an earlier one;
/// or the tabs a front end draws the object on, as it is now.
#[derive(Clone, Copy)]
pub enum TabSource {
    Own(fn(&SharedRows) -> Vec<PageTab>),
    OfWindow,
    CurrentSong,
    Sound,
    Generators,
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

/// The tabs of the generators built into an object; generators whose tabs have the same name share one tab.
fn generator_tabs(object: &PageObject, scope: ReadScope<'_>) -> Vec<PageTab> {
    let mut tabs: Vec<PageTab> = Vec::new();
    for tab in object.generators(scope).iter().filter_map(|generator| generator.tab(scope)) {
        match tabs.iter_mut().find(|shared| shared.name == tab.name) {
            Some(shared) => shared.join(tab),
            None => tabs.push(tab),
        }
    }
    tabs
}

/// The object whose tabs a source of its page gives, in the set as it is now, with the names of the object's own tabs that
/// the page shows each in a window.
#[derive(Clone, Copy)]
struct TabOwner<'a> {
    object: &'a PageObject,
    scope: ReadScope<'a>,
    in_windows: &'static [TabName],
}

impl TabSource {
    /// Whether the source is a list that joins a tab of its name among the tabs given so far, which it then does.
    fn joins(&self, tabs: &mut TabBuilder, object: &PageObject, scope: ReadScope<'_>) -> bool {
        let TabSource::List(list) = self else { return false };
        list.joins(tabs, object, scope)
    }

    /// The picture the source's tabs carry wherever they stand, rather than their page's: the current song's, the
    /// song's own; none for another source.
    fn artwork(&self) -> Option<PageArtwork> {
        matches!(self, TabSource::CurrentSong).then_some(SONG_ARTWORK)
    }

    /// The names of the tabs the source gives for an object as it is now.
    fn tab_names(&self, owner: TabOwner<'_>) -> Vec<TabName> {
        let mut tabs = TabBuilder::new(WantedTabs::NamesAlone);
        self.add_tabs(&mut tabs, owner);
        tabs.names().to_vec()
    }

    /// Adds the tabs the source gives for an object as it is now, those placed on settings on the rows of the settings'
    /// own object, without the own tabs that the page shows each in a window.
    fn add_tabs(&self, tabs: &mut TabBuilder, owner: TabOwner<'_>) {
        let TabOwner { object, scope, in_windows } = owner;
        match self {
            TabSource::Own(placed) => {
                let mut placed = object.rows().map_or_else(Vec::new, |rows| placed(&rows));
                placed.retain(|tab| !in_windows.contains(&tab.name));
                tabs.add_built(placed);
            }
            TabSource::OfWindow => {
                if let PageObject::Window { of, name } = object {
                    let mut placed = Page::of(of).own_tabs(of);
                    placed.retain(|tab| tab.name == *name);
                    tabs.add_built(placed);
                }
            }
            TabSource::Sound => {
                if let Some(owner) = object.sound_owner(scope) {
                    add_sound_tabs(tabs, scope, owner);
                }
            }
            TabSource::CurrentSong => {
                let mut placed = PageTab::all_placed::<Song, SongContext<'_>>(&SongRef.shared());
                if let Some(first) = placed.first_mut() {
                    first.typed_name = Some(scope.song_name().to_string());
                }
                tabs.add_built(placed);
            }
            TabSource::Generators => tabs.add_built(generator_tabs(object, scope)),
            TabSource::List(list) => tabs.add(list.name, || list.tab(object, scope)),
            TabSource::Drawings(drawings) => {
                for name in (drawings.names)(object, scope) {
                    let lines = || (drawings.lines)(object, scope);
                    tabs.add(*name, || PageTab { lines: lines(), ..PageTab::new(*name) });
                }
            }
        }
    }
}

/// A list of an object's on a tab: the tab's name, a tab of its own unless an earlier source of the page gives a tab of
/// that name, which the list then joins as its first column (a clip's patterns on its Settings); its heading; and the
/// words naming each item the object lists.
#[derive(Clone, Copy)]
pub struct TabList {
    pub name: TabName,
    pub heading: &'static str,
    pub rows: fn(&PageObject, ReadScope<'_>) -> Vec<String>,
}

impl TabList {
    /// The tab of the list as the object holds it.
    fn tab(&self, object: &PageObject, scope: ReadScope<'_>) -> PageTab {
        PageTab { list: Some(self.list(object, scope)), ..PageTab::new(self.name) }
    }

    /// The list as the object holds it.
    fn list(&self, object: &PageObject, scope: ReadScope<'_>) -> PageList {
        PageList { heading: self.heading, rows: (self.rows)(object, scope) }
    }

    /// Whether the list joins a tab of its name among the tabs given so far, as its list, which it then does where that
    /// tab is built.
    fn joins(&self, tabs: &mut TabBuilder, object: &PageObject, scope: ReadScope<'_>) -> bool {
        if let Some(tab) = tabs.tab_mut(self.name) {
            tab.list = Some(self.list(object, scope));
        }
        tabs.names().contains(&self.name)
    }
}
