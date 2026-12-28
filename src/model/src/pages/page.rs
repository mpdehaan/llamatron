// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one of the set's objects, declared as data for every front end: its stripe, what stands above its tabs,
//! where its tabs come from, in order, and the groups they stand in; and the tabs it gives for an object as it stands.

#[cfg(any(test, feature = "testing"))]
use std::cell::Cell;

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::utils::pairs::lookup;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::{GeneratorOwner, GlobalRef, SongRef};
use crate::commands::bars::Bar;
use crate::objects::global::GlobalSettings;
use crate::objects::song::settings::SongContext;
use crate::objects::song::Song;
use crate::pages::artwork::PageArtwork;
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageList, PageListKind, PageTab, TabHead};
use crate::pages::sound_tabs::add_sound_tabs;
use crate::pages::tab_builder::{TabBuilder, WantedTabs};
use crate::pages::{
    CLIP_PAGE, DRAW_PAGE, GENERATOR_PAGE, GROOVE_PAGE, INSTRUMENT_PAGE, MIXER_PAGE, PATTERN_PAGE,
    PENDING_PAGE, SCALE_PAGE, SCENE_PAGE, SET_PAGE, SONG_ARTWORK, TRACK_PAGE,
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

/// A page: its stripe, what stands above its tabs, where its tabs come from and the groups they stand in, and the
/// picture printed under its glass, where it has one.
pub struct Page {
    stripe: PageStripe,
    head: PageHead,
    tabs: PageTabs,
    artwork: Option<PageArtwork>,
}

/// Where a page's tabs come from, in order, and the groups they stand in, each group by the names of its tabs, a small
/// gap drawn before each group but the first; a tab no group names is in the group of the tab before it. A tab the
/// page names has buttons of its own under it in place of every page's. The page opens on the tab it names, else on its
/// first.
#[derive(Clone, Copy)]
pub struct PageTabs {
    sources: &'static [TabSource],
    groups: &'static [&'static [TabName]],
    buttons: &'static [(TabName, &'static [&'static Bar])],
    opens_on: Option<TabName>,
}

impl PageTabs {
    /// Tabs from their sources, in no groups.
    pub const fn new(sources: &'static [TabSource]) -> PageTabs {
        PageTabs { sources, groups: &[], buttons: &[], opens_on: None }
    }

    /// The tabs of a page that opens on the one named.
    pub const fn with_opens_on(self, tab: TabName) -> PageTabs {
        PageTabs { opens_on: Some(tab), ..self }
    }

    /// The tabs in groups, each by the names of its tabs.
    pub const fn with_groups(self, groups: &'static [&'static [TabName]]) -> PageTabs {
        PageTabs { groups, ..self }
    }

    /// The buttons of their own some of the tabs have, each by its tab's name.
    pub const fn with_buttons(
        self,
        buttons: &'static [(TabName, &'static [&'static Bar])],
    ) -> PageTabs {
        PageTabs { buttons, ..self }
    }

    /// The names of the object's own tabs that a source of the page places on their own.
    fn names_placed_later(&self) -> Vec<TabName> {
        self.sources.iter().filter_map(TabSource::own_tab_name).collect()
    }

    /// Each tab the page names given the buttons of its own.
    fn give_buttons(&self, tabs: &mut [PageTab]) {
        for tab in tabs {
            if let Some(buttons) = lookup(self.buttons, &tab.name) {
                tab.buttons = *buttons;
            }
        }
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
        stripe: PageStripe,
        head: PageHead,
        tabs: PageTabs,
        artwork: Option<PageArtwork>,
    ) -> Page {
        Page { stripe, head, tabs, artwork }
    }

    /// The page that shows an object, from the registry.
    pub fn of(object: &PageObject) -> &'static Page {
        match object {
            PageObject::Holder(GeneratorOwner::Track(_)) => &TRACK_PAGE,
            PageObject::Instrument(_) => &INSTRUMENT_PAGE,
            PageObject::Holder(GeneratorOwner::Scene(_)) => &SCENE_PAGE,
            PageObject::Holder(GeneratorOwner::Clip(_)) => &CLIP_PAGE,
            PageObject::Generator(_) => &GENERATOR_PAGE,
            PageObject::Scale(_) => &SCALE_PAGE,
            PageObject::Draw(_) => &DRAW_PAGE,
            PageObject::Pattern(_) => &PATTERN_PAGE,
            PageObject::Groove(_) => &GROOVE_PAGE,
            PageObject::Mixer(_) => &MIXER_PAGE,
            PageObject::Set => &SET_PAGE,
            PageObject::Pending(_) => &PENDING_PAGE,
        }
    }

    /// The stripe over the page.
    pub fn stripe(&self) -> &PageStripe {
        &self.stripe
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
        let later = self.tabs.names_placed_later();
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
                |tabs| source.add_tabs(tabs, TabOwner { object, scope, later: &later }),
                |tab| tab.artwork.clone_from(&artwork),
            );
        }
        let first_shown = first_shown.and_then(|place| tabs.names().get(place).copied());
        let first_shown = first_shown.and_then(|name| tabs.tab_mut(name));
        if let (PageHead::Name, Some(first)) = (self.head, first_shown) {
            first.head = object.own_name(scope).map(TabHead::Name);
        }
        self.tabs.mark_group_starts(&mut tabs);
        self.tabs.give_buttons(tabs.tabs_mut());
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
        let later = self.tabs.names_placed_later();
        let names =
            move |source: &TabSource| source.tab_names(TabOwner { object, scope, later: &later });
        self.tabs.sources.iter().flat_map(names)
    }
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

/// What stands between the words of a caption, as the page shows them.
const CAPTION_WORDS_JOIN: &str = " ";

/// A page's caption as it stands: the words before the name the page is called by, that name, and the words after
/// it, each empty where there are none, as "DRUM KIT PATTERN:", "beat" and "8 VOICES"; and the picture shown in place
/// of the name, where there is one, the name then said under the pointer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct Caption {
    pub label: String,
    pub name: String,
    pub after: String,
    pub icon: Option<Icon>,
}

impl Caption {
    /// A caption of a label before a name.
    pub fn new(label: &str, name: String) -> Caption {
        Caption { label: label.to_string(), name, after: String::new(), icon: None }
    }

    /// The caption shown by a picture in place of its name.
    pub fn with_icon(self, icon: Icon) -> Caption {
        Caption { icon: Some(icon), ..self }
    }

    /// A caption that is a text alone, the text being its name.
    pub fn from_text(text: &str) -> Caption {
        Caption::new("", text.to_string())
    }

    /// The caption with words after its name.
    pub fn with_after(self, after: String) -> Caption {
        Caption { after, ..self }
    }

    /// The caption's words as they read: its label, its name and what follows, a space between each.
    pub fn text(&self) -> String {
        let words = [self.label.as_str(), &self.name, &self.after];
        let shown: Vec<&str> = words.into_iter().filter(|words| !words.is_empty()).collect();
        shown.join(CAPTION_WORDS_JOIN)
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
/// settings' tabs; the current song's tabs, the choice of the current song above the first; the tabs of the parts of the
/// sound that the object is, an instrument's or a mixer's; a tab for each generator built into the object; a list of the
/// object's, on a tab of its own or joining an earlier one; the tabs a front end draws the object on, as it is now; or
/// the tabs a pending object places itself.
#[derive(Clone, Copy)]
pub enum TabSource {
    Own(fn(&SharedRows) -> Vec<PageTab>),
    OwnTab(OwnTab),
    Global,
    CurrentSong,
    Sound,
    Generators,
    List(TabList),
    Drawings(TabDrawings),
    Pending,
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

/// The object whose tabs a source of its page gives, in the set as it is now, with the names of the object's own tabs that
/// another source of the page places.
#[derive(Clone, Copy)]
struct TabOwner<'a> {
    object: &'a PageObject,
    scope: ReadScope<'a>,
    later: &'a [TabName],
}

impl TabSource {
    /// The name of the own tab the source places on its own; none for another source.
    fn own_tab_name(&self) -> Option<TabName> {
        let TabSource::OwnTab(own_tab) = self else { return None };
        Some(own_tab.name)
    }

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
    /// own object, without the own tabs of the names that another source of the page places.
    fn add_tabs(&self, tabs: &mut TabBuilder, owner: TabOwner<'_>) {
        let TabOwner { object, scope, later } = owner;
        let own = |placed: fn(&SharedRows) -> Vec<PageTab>| {
            object.rows().map_or_else(Vec::new, |rows| placed(&rows))
        };
        match self {
            TabSource::Own(placed) => {
                let mut placed = own(*placed);
                placed.retain(|tab| !later.contains(&tab.name));
                tabs.add_built(placed);
            }
            TabSource::OwnTab(own_tab) => {
                let mut placed = own(own_tab.placed);
                placed.retain(|tab| tab.name == own_tab.name);
                tabs.add_built(placed);
            }
            TabSource::Sound => {
                if let Some(owner) = object.sound_owner(scope) {
                    add_sound_tabs(tabs, scope, owner);
                }
            }
            TabSource::Pending => {
                if let PageObject::Pending(pending) = object {
                    pending.add_page_tabs(tabs, scope);
                }
            }
            TabSource::Global => {
                tabs.add_built(PageTab::all_placed::<GlobalSettings, ()>(&GlobalRef.shared()));
            }
            TabSource::CurrentSong => {
                let mut placed = PageTab::all_placed::<Song, SongContext<'_>>(&SongRef.shared());
                if let Some(first) = placed.first_mut() {
                    first.head = Some(TabHead::CurrentSong(scope.song_name().to_string()));
                }
                tabs.add_built(placed);
            }
            TabSource::Generators => {
                let tab = |generator: GeneratorAddress| generator.tab(scope);
                tabs.add_built(object.generators(scope).into_iter().filter_map(tab).collect());
            }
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
/// that name, which the list then joins as its first column (a clip's patterns on its Settings); what it lists; its
/// heading; the sentence that tells a person what the object's list is for on a tab of its own, where it has one; the
/// words naming each item the object lists; whether there is anything the object may add to it; and whether the list
/// scrolls in a box of its own.
#[derive(Clone, Copy)]
pub struct TabList {
    pub name: TabName,
    pub kind: PageListKind,
    pub heading: &'static str,
    pub info: fn(&PageObject) -> Option<&'static str>,
    pub rows: fn(&PageObject, ReadScope<'_>) -> Vec<String>,
    pub can_add: fn(&PageObject, ReadScope<'_>) -> bool,
    pub is_scrolled: bool,
}

impl TabList {
    /// The tab of the list as the object holds it.
    fn tab(&self, object: &PageObject, scope: ReadScope<'_>) -> PageTab {
        let (info, list) = ((self.info)(object), Some(self.list(object, scope)));
        PageTab { info, list, ..PageTab::new(self.name) }
    }

    /// The list as the object holds it.
    fn list(&self, object: &PageObject, scope: ReadScope<'_>) -> PageList {
        let (rows, can_add) = ((self.rows)(object, scope), (self.can_add)(object, scope));
        let (kind, heading, is_scrolled) = (self.kind, self.heading, self.is_scrolled);
        PageList { kind, heading, rows, can_add, is_scrolled }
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
