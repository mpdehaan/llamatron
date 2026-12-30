// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages open, in the order a person last looked at them, each once, Arrange always first.

use std::mem;

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::effect_moves;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::constants::tabs;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_kind::ContextPlace;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::PageTab;
use llamatron_model::pages::part_tiles::drum_on_tab;
use llamatron_strings::utils::pairs::lookup;

use crate::carried_row::CarriedRow;
use crate::navigation::focus::Focus;
use crate::navigation::gesture::{PlaceOnPage, TypedDigits};
use crate::navigation::page_address::PageAddress;
use crate::navigation::page_context::PageContext;
use crate::pattern_page::PatternView;

/// Arrange's place among the pages open, the first.
pub const ARRANGE_PLACE: usize = 0;

/// Arrange, the pages open over it, the one a person looked at last on top, the page open in a window of settings over
/// them all, where one is, each with where its cursor is, and the id the last one opened was given. `ESC` closes the
/// topmost, never Arrange.
pub struct OpenPages {
    arrange: PageVisit,
    over: Vec<PageVisit>,
    in_window: Option<PageVisit>,
    last_id: VisitId,
    /// The tab that the window of a note last showed, for each kind of track its pattern plays on.
    note_tabs: Vec<(TrackType, TabName)>,
}

/// A page's opening, told from every other by a number: the same while the page is open, though what it shows is
/// renamed. The default is Arrange's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct VisitId(usize);

/// One page open, its opening's id, the cursor's place on it, none until the page first puts it somewhere, the name
/// of the tab it shows, none for its first, on a pattern's page the view it shows with its cursors and sections open,
/// on a setting's own editor the step its cursor is on, the digits being typed into a field, or where along a gauge the pointer was as a drag of it began, where one is, the row
/// of its list picked up, where one is, and what the page was opened from.
#[derive(Clone, PartialEq)]
pub struct PageVisit {
    pub id: VisitId,
    pub address: PageAddress,
    pub cursor: Option<Focus>,
    pub tab: Option<TabName>,
    pub pattern: PatternView,
    pub editor_step: usize,
    pub typed: Option<TypedDigits>,
    pub drag_start: Option<f64>,
    pub carried_row: Option<CarriedRow>,
    pub context: PageContext,
}

impl PageVisit {
    /// A page as it opens: on its first tab, its cursor not yet placed.
    pub fn from_address(address: PageAddress) -> PageVisit {
        PageVisit {
            id: VisitId::default(),
            address,
            cursor: None,
            tab: None,
            pattern: PatternView::default(),
            editor_step: 0,
            typed: None,
            drag_start: None,
            carried_row: None,
            context: PageContext::Nothing,
        }
    }

    /// A place of the page as a gesture is made on it: the place, with the cells that the cursors of the page's drawings
    /// are on now.
    pub fn place_at(&self, focus: Focus) -> PlaceOnPage {
        PlaceOnPage {
            visit: self.id,
            focus,
            pattern_cell: self.pattern.cursor(),
            editor_step: self.editor_step,
        }
    }

    /// The clip the page's cursor is on: a clip's page's own, or the clip's cell Arrange's cursor is on; none anywhere
    /// else.
    pub fn cursor_clip(&self) -> Option<ClipId> {
        match (&self.address, &self.cursor) {
            (&PageAddress::Clip { track, scene }, _)
            | (PageAddress::Arrange, &Some(Focus::Clip { track, scene })) => {
                Some(ClipId { scene, track })
            }
            _ => None,
        }
    }

    /// The track of the clip, or the track, that the page was opened from, where one of them is.
    pub fn opened_track(&self) -> Option<TrackId> {
        self.context.track()
    }

    /// The place of what the page shows on the line over it; none for a page of nothing that the line has a place for.
    pub fn context_place(&self, scope: ReadScope<'_>) -> Option<ContextPlace> {
        Some(Page::of(&self.address.page_object(scope)?).kind()?.place)
    }

    /// Whether the page is that of a row of the sidebar's list, opened from there.
    pub fn is_row_opened(&self) -> bool {
        PageContext::from_row(&self.address).is_some_and(|row| row == self.context)
    }

    /// Whether the page is one that a setting is edited on of its own.
    fn is_own_editor(&self) -> bool {
        matches!(self.address, PageAddress::OwnEditor(_))
    }

    /// Show a tab by its name, the page's first where none is named.
    pub fn show_tab(&mut self, name: Option<TabName>) {
        self.tab = name;
    }

    /// The tab the page shows: the one chosen where the page still has it, else the one the page shows in its place; none
    /// for a page of no tabs.
    pub fn shown_tab(&self, scope: ReadScope<'_>) -> Option<TabName> {
        let object = self.address.page_object(scope)?;
        Page::of(&object).shown_tab(&object, scope, self.tab)
    }

    /// The drum whose tab the page shows, by its General MIDI number; none on any other tab.
    pub fn shown_drum(&self, scope: ReadScope<'_>) -> Option<i64> {
        drum_on_tab(self.shown_page_tab(scope)?.name)
    }

    /// The tab the page shows as its object declares it; none for a page of no tabs.
    fn shown_page_tab(&self, scope: ReadScope<'_>) -> Option<PageTab> {
        self.page_tab(scope, self.tab)
    }

    /// A tab of the page by its name as its object declares it, the first where none is named; none where the page has no
    /// such tab.
    fn page_tab(&self, scope: ReadScope<'_>, name: Option<TabName>) -> Option<PageTab> {
        let object = self.address.page_object(scope)?;
        Page::of(&object).tab(&object, scope, name)
    }

    /// The effect block a drag from a place of the page moves, by its owner and its number from 1: the one whose FX field
    /// or whose tile the place is; none for any other place.
    pub fn effect_block_from(
        &self,
        scope: ReadScope<'_>,
        place: &Focus,
    ) -> Option<(SoundOwner, usize)> {
        match place {
            Focus::Tab(name) => effect_moves::block_on_tile(&self.page_tab(scope, Some(*name))?),
            _ => place.effect_block_head_of().map(|(owner, number)| (owner.clone(), number)),
        }
    }

    /// Whether the tab the page shows has a list, as a clip's Settings has its patterns.
    pub fn shows_list(&self, scope: ReadScope<'_>) -> bool {
        self.shown_page_tab(scope).is_some_and(|tab| tab.list.is_some())
    }

    /// Whether the page is the set's page showing a tab of a name, its first where it names none.
    pub fn is_set_page_tab(&self, scope: ReadScope<'_>, name: TabName) -> bool {
        self.address == PageAddress::SetFile && self.shown_tab(scope) == Some(name)
    }

    /// The item the page shows, which its Rename and Delete act on: a track, from either of its pages, a scene, the current
    /// song on the tab of the set's page that has its name, or an item of a sidebar mode's list by its name; none for
    /// any other page.
    pub fn item(&self, scope: ReadScope<'_>) -> Option<ListedItem> {
        match &self.address {
            PageAddress::Track { track, .. } => Some(ListedItem::Track(*track)),
            PageAddress::Scene { scene } => Some(ListedItem::Scene(*scene)),
            PageAddress::SetFile if self.is_set_page_tab(scope, tabs::SONG_INFO) => {
                Some(ListedItem::song(scope.song_name()))
            }
            PageAddress::Item { mode, name } => {
                let section = mode.list().section?;
                Some(ListedItem::Named { section, name: name.clone() })
            }
            _ => None,
        }
    }
}

/// Arrange alone.
impl Default for OpenPages {
    fn default() -> OpenPages {
        let arrange = PageVisit::from_address(PageAddress::Arrange);
        OpenPages {
            arrange,
            over: Vec::new(),
            in_window: None,
            last_id: VisitId::default(),
            note_tabs: Vec::new(),
        }
    }
}

/// What a place of the line over the page names: the thing, the page a click on it shows, and whether the page on top
/// shows it.
pub struct ContextCell {
    pub place: ContextPlace,
    pub address: PageAddress,
    pub object: PageObject,
    pub is_shown: bool,
}

impl OpenPages {
    /// The page on top: the one in a window of settings where one is open, else the one on the glass.
    pub fn top(&self) -> &PageVisit {
        self.in_window.as_ref().unwrap_or_else(|| self.on_glass())
    }

    /// The page on top, to move its cursor.
    pub fn top_mut(&mut self) -> &mut PageVisit {
        match self.in_window.as_mut().or(self.over.last_mut()) {
            Some(visit) => visit,
            None => &mut self.arrange,
        }
    }

    /// The page on the glass, under the one in a window of settings where one is open.
    pub fn on_glass(&self) -> &PageVisit {
        self.over.last().unwrap_or(&self.arrange)
    }

    /// The page open in a window of settings; none where none is.
    pub fn in_window(&self) -> Option<&PageVisit> {
        self.in_window.as_ref()
    }

    /// The page open in a window of settings put in place of the one there, or none, giving back the one that was
    /// there.
    pub fn replace_window(&mut self, visit: Option<PageVisit>) -> Option<PageVisit> {
        mem::replace(&mut self.in_window, visit)
    }

    /// Open a page in a window of settings over the page on the glass, in place of the one there, on its first tab, or a
    /// note's on the tab last shown for a note of a pattern of its kind.
    pub(super) fn show_in_window(&mut self, address: PageAddress) {
        self.close_window();
        let tab = match &address {
            PageAddress::Note { kind, .. } => lookup(&self.note_tabs, kind).copied(),
            _ => None,
        };
        let visit = self.new_visit(address, PageContext::Nothing);
        self.in_window = Some(PageVisit { tab, ..visit });
    }

    /// Close the page in a window of settings, the tab that a note's shows remembered; whether one was open.
    fn close_window(&mut self) -> bool {
        let Some(closed) = self.in_window.take() else { return false };
        if let (PageAddress::Note { kind, .. }, Some(tab)) = (closed.address, closed.tab) {
            self.note_tabs.retain(|(of, _)| *of != kind);
            self.note_tabs.push((kind, tab));
        }
        true
    }

    /// A page as it opens, with an id of its own.
    fn new_visit(&mut self, address: PageAddress, context: PageContext) -> PageVisit {
        self.last_id = VisitId(self.last_id.0 + 1);
        PageVisit { id: self.last_id, context, ..PageVisit::from_address(address) }
    }

    /// The page on top, or, where it is a setting's own editor, the page the editor was opened from.
    pub fn page_under_editor(&self) -> &PageVisit {
        let on_glass = || self.over.iter().rfind(|visit| !visit.is_own_editor());
        self.in_window.as_ref().or_else(on_glass).unwrap_or(&self.arrange)
    }

    /// Show a page of a context on the glass, the page in a window of settings closed: where it is open already, that
    /// one as a person left it, so that no page is open twice, the editors opened from it closed; else a new one, on
    /// its first tab.
    pub(super) fn show(&mut self, address: PageAddress, context: PageContext) {
        self.close_window();
        let is_wanted = |visit: &PageVisit| visit.address == address && visit.context == context;
        let shown = match self.over.iter().position(is_wanted) {
            Some(at) => {
                let shown = self.over.remove(at);
                let editors = self.over[at..].iter().take_while(|visit| visit.is_own_editor());
                self.over.drain(at..at + editors.count());
                shown
            }
            None => self.new_visit(address, context),
        };
        self.over.push(shown);
    }

    /// What the places of the line over the page name now, from the left, the places with nothing to name left out: each
    /// thing that belongs to what the page on top was opened from, and in any other place the thing whose page was looked
    /// at last among the pages opened from the same. A clip's page names no pattern, since the clip's name is there.
    pub fn context_cells(&self, scope: ReadScope<'_>) -> Vec<ContextCell> {
        let shown_place = self.top().context_place(scope);
        let own = self.top().context.pages(scope);
        let looked_at = self.over.iter().rev().filter(|visit| visit.context == self.top().context);
        let (editors, pages): (Vec<_>, Vec<_>) = looked_at.partition(|visit| visit.is_own_editor());
        let addresses = pages.iter().chain(&editors).map(|visit| visit.address.clone());
        let candidates: Vec<PageAddress> = own.into_iter().chain(addresses).collect();
        let cell_at = |place: ContextPlace| {
            candidates.iter().find_map(|address| {
                let object = address.page_object(scope).filter(|object| object.exists(scope))?;
                let is_there = Page::of(&object).kind()?.place == place;
                is_there.then(|| ContextCell {
                    place,
                    address: address.clone(),
                    object,
                    is_shown: shown_place == Some(place),
                })
            })
        };
        let is_named = |place: &ContextPlace| {
            shown_place.is_some()
                && !(*place == ContextPlace::Pattern && shown_place == Some(ContextPlace::Clip))
        };
        ContextPlace::ALL.into_iter().filter(is_named).filter_map(cell_at).collect()
    }

    /// Arrange alone, as it opens.
    pub(super) fn start_over(&mut self) {
        self.arrange = PageVisit::from_address(PageAddress::Arrange);
        self.close_from(ARRANGE_PLACE);
    }

    /// Close the page on top, never Arrange.
    pub fn close(&mut self) {
        if !self.close_window() {
            self.over.pop();
        }
    }

    /// Every page open over Arrange, from the bottom, the one in a window of settings last.
    pub fn pages(&self) -> impl Iterator<Item = &PageVisit> {
        self.over.iter().chain(&self.in_window)
    }

    /// Every page open over Arrange, as `pages` gives them, to change.
    pub(super) fn pages_mut(&mut self) -> impl Iterator<Item = &mut PageVisit> {
        self.over.iter_mut().chain(&mut self.in_window)
    }

    /// Close the pages over Arrange whose objects a change of the set took away, the one in a window of settings with
    /// its window: those that a list, a page an item as `pages` gives them, says are gone.
    pub(super) fn close_gone(&mut self, are_gone: &[bool]) {
        let (over, in_window) = are_gone.split_at(self.over.len());
        self.over = mem::take(&mut self.over)
            .into_iter()
            .zip(over)
            .filter(|(_, is_gone)| !**is_gone)
            .map(|(visit, _)| visit)
            .collect();
        if in_window.contains(&true) {
            self.close_window();
        }
    }

    /// The place Arrange's cursor is on; none until the page first puts it somewhere.
    pub(crate) fn arrange_cursor(&self) -> Option<&Focus> {
        self.arrange.cursor.as_ref()
    }

    /// The same, to move.
    pub(crate) fn arrange_cursor_mut(&mut self) -> Option<&mut Focus> {
        self.arrange.cursor.as_mut()
    }

    /// Close a page over Arrange by its place from the bottom, with every page over it: from a place of `visits`, every
    /// page over the page there; and the page in a window of settings.
    pub(super) fn close_from(&mut self, at: usize) {
        self.close_window();
        self.over.truncate(at);
    }
}
