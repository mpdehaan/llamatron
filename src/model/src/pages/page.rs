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
use crate::pages::generator_tab::GeneratorTab;
use crate::pages::page_kind::PageKind;
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageRow, PageTab};
use crate::pages::sound_tabs::add_sound_tabs;
use crate::pages::tab_builder::{TabBuilder, WantedTabs};
use crate::pages::{
    CHORD_PAGE, CLIP_PAGE, DRAW_PAGE, GLOBAL_PAGE, GROOVE_PAGE, MIXER_PAGE, PATTERN_PAGE,
    SCALE_PAGE, SCENE_PAGE, SET_PAGE, SONG_ARTWORK, TAB_WINDOW, TRACK_PAGE,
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

/// A page: the kind of thing it shows, where the context bar has a place for it; what is above its tabs, where
/// its tabs come from and the groups they are in, and the picture printed under its glass, where it has one.
pub struct Page {
    kind: Option<&'static PageKind>,
    head: PageHead,
    tabs: PageTabs,
    artwork: Option<PageArtwork>,
}

/// Where a page's tabs come from, in order, and the groups they are in, each group by the names of its tabs, a small
/// gap drawn before each group but the first; a tab no group names is in the group of the tab before it. The page opens
/// on the tab it names, else on its first. The tabs that it names as windows are not in the row of tabs: each is shown
/// in a window of settings over the page.
#[derive(Clone, Copy)]
pub struct PageTabs {
    sources: &'static [TabSource],
    groups: &'static [&'static [TabName]],
    buttons: &'static [&'static Bar],
    tab_row_buttons: Option<&'static Bar>,
    opens_on: Option<TabName>,
    windows: &'static [TabName],
    header: Option<fn(&PageObject, ReadScope<'_>) -> Vec<PageRow>>,
    panel_height: PanelHeight,
}

/// How tall the panel under a page's tiles is: as tall as the room that is left on the page, or only as the settings in
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum PanelHeight {
    Room,
    Settings,
}

impl PageTabs {
    /// Tabs from their sources, in no groups, over the buttons of an item's page, none of them in a window.
    pub const fn new(sources: &'static [TabSource]) -> PageTabs {
        PageTabs {
            sources,
            groups: &[],
            buttons: &PAGE_BUTTONS,
            tab_row_buttons: None,
            opens_on: None,
            windows: &[],
            header: None,
            panel_height: PanelHeight::Room,
        }
    }

    /// The tiles of a page over a panel of another height.
    pub const fn with_panel_height(self, panel_height: PanelHeight) -> PageTabs {
        PageTabs { panel_height, ..self }
    }

    /// The tabs under a line of fields at the top of the page.
    pub const fn with_header(
        self,
        header: fn(&PageObject, ReadScope<'_>) -> Vec<PageRow>,
    ) -> PageTabs {
        PageTabs { header: Some(header), ..self }
    }

    pub const fn with_windows(self, windows: &'static [TabName]) -> PageTabs {
        PageTabs { windows, ..self }
    }

    pub const fn with_tab_row_buttons(self, bar: &'static Bar) -> PageTabs {
        PageTabs { tab_row_buttons: Some(bar), ..self }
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

    /// The windows of tabs that the page offers for an object as it is now, in the order that the page names them.
    pub fn tab_windows(&self, object: &PageObject, scope: ReadScope<'_>) -> Vec<TabWindow> {
        if self.tabs.windows.is_empty() {
            return Vec::new();
        }
        let owner = TabOwner { in_windows: &[], ..self.owner(object, scope) };
        let names: Vec<TabName> =
            self.tabs.sources.iter().flat_map(|source| source.tab_names(owner)).collect();
        let generator_tabs = GeneratorTab::all_of(object, scope);
        let is_on = |name| generator_tabs.iter().any(|tab| tab.name == name && tab.is_on(scope));
        let offered = self.tabs.windows.iter().filter(|name| names.contains(name));
        offered.map(|name| TabWindow { name: *name, is_on: is_on(*name) }).collect()
    }

    /// The tab that the page shows in a window under a name; none where the page has no such window for the object as it
    /// is now.
    fn window_tab(
        &self,
        object: &PageObject,
        scope: ReadScope<'_>,
        name: TabName,
    ) -> Option<PageTab> {
        if !self.tabs.windows.contains(&name) {
            return None;
        }
        let mut tabs = TabBuilder::new(WantedTabs::Named(name));
        for source in self.tabs.sources {
            source.add_tabs(&mut tabs, TabOwner { in_windows: &[], ..self.owner(object, scope) });
        }
        tabs.into_tabs().pop()
    }

    fn owner<'a>(&self, object: &'a PageObject, scope: ReadScope<'a>) -> TabOwner<'a> {
        TabOwner { object, scope, head: self.head, in_windows: self.tabs.windows }
    }

    /// The bars of buttons under the page.
    pub fn bars(&self) -> &'static [&'static Bar] {
        self.tabs.buttons
    }

    /// How tall the panel under the page's tiles is.
    pub fn panel_height(&self) -> PanelHeight {
        self.tabs.panel_height
    }

    /// The buttons at the right of the row of tabs, or of the fields above the tabs where the page has any, which every
    /// tab shows.
    pub fn tab_row_buttons(&self) -> Option<&'static Bar> {
        self.tabs.tab_row_buttons
    }

    /// The kind of thing the page shows; none for a page for which the context bar has no place.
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

    /// The tabs wanted of the page's for an object as it is now, in order, each with the page's header and with the
    /// picture of its source, else the page's.
    fn built_tabs(
        &self,
        object: &PageObject,
        scope: ReadScope<'_>,
        wanted: WantedTabs,
    ) -> Vec<PageTab> {
        let mut tabs = TabBuilder::new(wanted);
        let header = self.tabs.header.map_or_else(Vec::new, |header| header(object, scope));
        for source in self.tabs.sources {
            let artwork = source.artwork().or_else(|| self.artwork.clone());
            tabs.change_added(
                |tabs| source.add_tabs(tabs, self.owner(object, scope)),
                |tab| {
                    tab.artwork.clone_from(&artwork);
                    tab.header.clone_from(&header);
                },
            );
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
        let owner = self.owner(object, scope);
        self.tabs.sources.iter().flat_map(move |source| source.tab_names(owner))
    }
}

/// What is above the first tab of the object's own settings: nothing; the object's own name, typed in a field of its own;
/// or the title of the window of settings that the page is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHead {
    Nothing,
    Name,
    WindowTitle(&'static str),
}

/// A tab that a page shows in a window of settings, and whether what the tab is of is on, as a generator with a switch
/// on is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabWindow {
    pub name: TabName,
    pub is_on: bool,
}

/// Where some of a page's tabs come from: the object's own tabs of its rows, as its type's layout places them; the one
/// tab that a window of settings shows; the current song's tabs, the song's name above the first; the tabs of the parts
/// of the object's sound, that of the instrument a track plays or a mixer's; a tab for each generator built into the
/// object; or the tabs a front end draws the object on, as it is now.
#[derive(Clone, Copy)]
pub enum TabSource {
    Own(fn(&SharedRows) -> Vec<PageTab>),
    OfWindow,
    CurrentSong,
    Sound,
    Generators,
    Drawings(TabDrawings),
}

/// The tabs a front end draws an object on: their names, as the object stands, and the lines of fields each shows over
/// its drawing.
#[derive(Clone, Copy)]
pub struct TabDrawings {
    pub names: fn(&PageObject, ReadScope<'_>) -> &'static [TabName],
    pub lines: fn(&PageObject, ReadScope<'_>) -> Vec<Vec<PageField>>,
}

/// The object whose tabs a source of its page gives, in the set as it is now, with what the page has above the object's
/// own tabs and the names of the tabs that it shows each in a window.
#[derive(Clone, Copy)]
struct TabOwner<'a> {
    object: &'a PageObject,
    scope: ReadScope<'a>,
    head: PageHead,
    in_windows: &'static [TabName],
}

impl TabSource {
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
    /// own object, without those that the page shows each in a window.
    fn add_tabs(&self, tabs: &mut TabBuilder, owner: TabOwner<'_>) {
        let TabOwner { object, scope, head, in_windows } = owner;
        let without_windows = |mut placed: Vec<PageTab>| {
            placed.retain(|tab| !in_windows.contains(&tab.name));
            placed
        };
        match self {
            TabSource::Own(placed) => {
                let mut placed = object.rows().map_or_else(Vec::new, |rows| placed(&rows));
                if let (PageHead::Name, Some(first)) = (head, placed.first_mut()) {
                    first.top.splice(0..0, object.own_name(scope).map(PageRow::Name));
                }
                tabs.add_built(without_windows(placed));
            }
            TabSource::OfWindow => {
                if let PageObject::Window { of, name } = object {
                    let shown = Page::of(of).window_tab(of, scope, *name);
                    tabs.add_built(shown.into_iter().collect());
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
                    first.top.insert(0, PageRow::Name(scope.song_name().to_string()));
                }
                tabs.add_built(placed);
            }
            TabSource::Generators => {
                for tab in GeneratorTab::all_of(object, scope) {
                    if !in_windows.contains(&tab.name) {
                        tabs.add(tab.name, || tab.page_tab(scope));
                    }
                }
            }
            TabSource::Drawings(drawings) => {
                for name in (drawings.names)(object, scope) {
                    let lines = || (drawings.lines)(object, scope);
                    tabs.add(*name, || PageTab { lines: lines(), ..PageTab::new(*name) });
                }
            }
        }
    }
}
