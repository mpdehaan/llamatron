// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages open, one over another, Arrange always first.

use std::iter;

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::history::History;
use llamatron_model::addresses::effect_moves;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::bars::{Bar, PAGE_BUTTONS};
use llamatron_model::commands::pending_items::PendingItem;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::constants::tabs;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::pages::own_editors::StepPlace;
use llamatron_model::pages::page::{Caption, Page};
use llamatron_model::pages::page_tab::{PageListKind, PageTab, TabItem, TabItemId, TabItems};
use llamatron_model::pages::part_tiles::drum_on_tab;
use llamatron_strings::text::window::MSG_WINDOW_ARRANGE_CAPTION;

use crate::carried_row::CarriedRow;
use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::gesture::{DragStart, FieldSteps, TypedDigits};
use crate::navigation::page_address::PageAddress;
use crate::pattern_page::PatternView;

/// Arrange's place among the pages open, the first.
pub const ARRANGE_PLACE: usize = 0;

/// Arrange, the pages open over it, each with where its cursor is, and the id the last one opened was given. `ESC`
/// closes the topmost, never Arrange.
pub struct PageTrail {
    arrange: PageVisit,
    over: Vec<PageVisit>,
    last_id: VisitId,
}

/// A page's opening, told from every other by a number: the same while the page is open, though what it shows is
/// renamed. The default is Arrange's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VisitId(usize);

/// One page open, its opening's id, the cursor's place on it, none until the page first puts it somewhere, the name
/// of the tab it shows, none for its first, on a pattern's page the view it shows with its cursors and sections open,
/// the item chosen on each of its tabs that lists items, on a setting's own editor the place its cursor is on, the
/// digits being typed into a field, the steps going on through a field's values or the drag along a gauge, where one is,
/// the row of its list picked up,
/// where one is, and the clip that opened the page, where a clip did.
#[derive(Clone, PartialEq)]
pub struct PageVisit {
    pub id: VisitId,
    pub address: PageAddress,
    pub cursor: Option<Focus>,
    pub tab: Option<TabName>,
    pub pattern: PatternView,
    chosen_items: Vec<TabItemId>,
    pub editor_place: StepPlace,
    pub typed: Option<TypedDigits>,
    pub steps: Option<FieldSteps>,
    pub drag: Option<DragStart>,
    pub carried_row: Option<CarriedRow>,
    pub opened_clip: Option<ClipId>,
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
            chosen_items: Vec::new(),
            editor_place: StepPlace::from_step(0),
            typed: None,
            steps: None,
            drag: None,
            carried_row: None,
            opened_clip: None,
        }
    }

    /// What a person is asked before the page closes; none where closing it loses nothing they filled in.
    pub(crate) fn closing_question(&self) -> Option<&'static str> {
        self.address.pending()?.closing_question()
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

    /// The track of the clip that opened the page, where a clip did.
    pub fn opened_track(&self) -> Option<TrackId> {
        self.opened_clip.map(|clip| clip.track)
    }

    /// The page's part of the path: Arrange's own word, shown by the llama; a setting's own editor's, the setting's label; the caption of
    /// any other object's page; none for the stress table, or where the set holds no such object.
    pub fn caption(&self, scope: ReadScope<'_>) -> Option<Caption> {
        match &self.address {
            PageAddress::Arrange => {
                Some(Caption::from_text(MSG_WINDOW_ARRANGE_CAPTION).with_icon(Icon::Llama))
            }
            PageAddress::StressTable => None,
            PageAddress::OwnEditor(edited) => {
                Some(Caption::from_text(edited.rows.row(scope, edited.setting)?.label))
            }
            address => {
                let object = address.page_object(scope)?;
                Page::of(&object).stripe().caption(&object, scope)
            }
        }
    }

    /// Show a tab by its name, the page's first where none is named.
    pub fn show_tab(&mut self, name: Option<TabName>) {
        self.tab = name;
    }

    /// The steps of filling in the object the page shows; none where it shows none.
    pub fn steps(&self) -> Option<&History<SharedPending>> {
        match &self.address {
            PageAddress::Pending(steps) => Some(steps),
            _ => None,
        }
    }

    /// The same steps, to change them.
    pub(crate) fn steps_mut(&mut self) -> Option<&mut History<SharedPending>> {
        match &mut self.address {
            PageAddress::Pending(steps) => Some(steps),
            _ => None,
        }
    }

    /// The item chosen on each tab that lists items, where a person chose one.
    pub fn chosen_items(&self) -> &[TabItemId] {
        &self.chosen_items
    }

    /// Choose an item of a tab, in place of the one chosen there.
    pub fn choose_item(&mut self, item: TabItemId) {
        self.chosen_items.retain(|chosen| chosen.tab != item.tab);
        self.chosen_items.push(item);
    }

    /// Show an item of a tab: its tab, the item chosen there and the cursor on it.
    pub(crate) fn show_item(&mut self, item: TabItemId) {
        self.tab = Some(item.tab);
        self.choose_item(item.clone());
        self.cursor = Some(Focus::Field(FieldId::Item(item)));
    }

    /// The items of the tab shown that a person adds, copies, moves and deletes, in order, each with the object that
    /// lists it as it is now; none on a tab of no such items.
    pub fn movable_items(&self, scope: ReadScope<'_>) -> Vec<PendingItem> {
        let Some((object, items)) = self.pending_items(scope) else { return Vec::new() };
        let of_object = |item: TabItem| PendingItem { object: object.clone(), item: item.id };
        let items = items.items.into_iter().map(of_object);
        items.filter(|item| item.place().is_some()).collect()
    }

    /// The object the page fills in and the items its tab shown lists; none on a tab of no items and on a page of no
    /// such object, whose tabs are not worked out for it.
    fn pending_items(&self, scope: ReadScope<'_>) -> Option<(SharedPending, TabItems)> {
        let object = self.address.pending()?.clone();
        Some((object, self.shown_page_tab(scope)?.items?))
    }

    /// The item chosen on the tab shown, with the object that lists it as it is now; none on a tab of no items and on
    /// a page of no such object.
    pub fn shown_item(&self, scope: ReadScope<'_>) -> Option<PendingItem> {
        let (object, items) = self.pending_items(scope)?;
        let item = items.shown(&self.chosen_items)?.id.clone();
        Some(PendingItem { object, item })
    }

    /// The item chosen on the tab shown, where a person adds others beside it; none on any other tab.
    pub fn item_added_to(&self, scope: ReadScope<'_>) -> Option<PendingItem> {
        let (object, items) = self.pending_items(scope).filter(|(_, items)| items.is_added_to)?;
        let item = items.shown(&self.chosen_items)?.id.clone();
        Some(PendingItem { object, item })
    }

    /// The tab the page shows: the one chosen, else its first; none for a page of no tabs.
    pub fn shown_tab(&self, scope: ReadScope<'_>) -> Option<TabName> {
        self.tab.or_else(|| {
            let object = self.address.page_object(scope)?;
            Page::of(&object).shown_tab(&object, scope, None)
        })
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
        let tabs = Page::of(&object).tabs(&object, scope);
        tabs.into_iter().find(|tab| name.is_none_or(|name| tab.name == name))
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

    /// The bars of buttons under the tab the page shows, or those of every page for a page of no tabs.
    pub fn shown_buttons(&self, scope: ReadScope<'_>) -> &'static [&'static Bar] {
        self.shown_page_tab(scope).map_or(PAGE_BUTTONS.as_slice(), |tab| tab.buttons)
    }

    /// What the list of the tab the page shows lists; none on a tab of no list.
    pub fn shown_list(&self, scope: ReadScope<'_>) -> Option<PageListKind> {
        Some(self.shown_page_tab(scope)?.list?.kind)
    }

    /// Whether the page is the set's page showing a tab of a name, its first where it names none.
    pub fn is_set_page_tab(&self, scope: ReadScope<'_>, name: TabName) -> bool {
        self.address == PageAddress::SetFile && self.shown_tab(scope) == Some(name)
    }

    /// The item the page stands for, which its Rename and Delete act on: a track, from either of its pages, a scene, the
    /// current song on the set's page's Song tab, an item of a sidebar mode's list by its name, or the item chosen of
    /// a pending object's list; none for any other page.
    pub fn item(&self, scope: ReadScope<'_>) -> Option<ListedItem> {
        match &self.address {
            PageAddress::Track { track, .. } => Some(ListedItem::Track(*track)),
            PageAddress::Scene { scene } => Some(ListedItem::Scene(*scene)),
            PageAddress::SetFile if self.is_set_page_tab(scope, tabs::SONG) => {
                Some(ListedItem::song(scope.song_name()))
            }
            PageAddress::Item { mode, name } => {
                let section = mode.list().row_section(scope, name)?;
                Some(ListedItem::Named { section, name: name.clone() })
            }
            PageAddress::Pending(_) => {
                let item = self.shown_item(scope).filter(|item| item.place().is_some())?;
                Some(ListedItem::Pending(item))
            }
            _ => None,
        }
    }
}

/// Arrange alone.
impl Default for PageTrail {
    fn default() -> PageTrail {
        let arrange = PageVisit::from_address(PageAddress::Arrange);
        PageTrail { arrange, over: Vec::new(), last_id: VisitId::default() }
    }
}

impl PageTrail {
    /// The page on top.
    pub fn top(&self) -> &PageVisit {
        self.over.last().unwrap_or(&self.arrange)
    }

    /// The page on top, to move its cursor.
    pub fn top_mut(&mut self) -> &mut PageVisit {
        match self.over.last_mut() {
            Some(visit) => visit,
            None => &mut self.arrange,
        }
    }

    /// The page on top, or, where it is a setting's own editor, the page the editor was opened from.
    pub fn page_under_editor(&self) -> &PageVisit {
        let is_editor = |visit: &PageVisit| matches!(visit.address, PageAddress::OwnEditor(_));
        self.over.iter().rfind(|visit| !is_editor(visit)).unwrap_or(&self.arrange)
    }

    /// Open a page over the others, on its first tab; a page open already comes back to the top on its first tab, the
    /// pages opened over it closed, so that no page stands in the trail twice.
    pub(super) fn open(&mut self, address: PageAddress) {
        match self.over.iter().position(|visit| visit.address == address) {
            Some(at) => self.over.truncate(at + 1),
            None => {
                self.last_id = VisitId(self.last_id.0 + 1);
                self.over.push(PageVisit { id: self.last_id, ..PageVisit::from_address(address) });
            }
        }
        self.top_mut().show_tab(None);
    }

    /// Arrange alone, as it opens.
    pub(super) fn start_over(&mut self) {
        self.arrange = PageVisit::from_address(PageAddress::Arrange);
        self.over.clear();
    }

    /// Close the page on top, never Arrange.
    pub fn close(&mut self) {
        self.over.pop();
    }

    /// Every page open, Arrange first, from the bottom.
    pub fn visits(&self) -> impl Iterator<Item = &PageVisit> {
        iter::once(&self.arrange).chain(&self.over)
    }

    /// Every page open over Arrange, from the bottom.
    pub fn pages(&self) -> impl Iterator<Item = &PageVisit> {
        self.over.iter()
    }

    /// Every page open over Arrange, from the bottom, to change.
    pub(super) fn pages_mut(&mut self) -> impl Iterator<Item = &mut PageVisit> {
        self.over.iter_mut()
    }

    /// Close a page over Arrange by its place from the bottom, whose object a change of the set took away, with every
    /// page over it but one whose closing would lose what a person filled in, which stays.
    pub(super) fn close_gone(&mut self, at: usize) {
        let over = self.over.split_off(at);
        self.over.extend(over.into_iter().filter(|visit| visit.closing_question().is_some()));
    }

    /// The place of a page among those open, Arrange's the first; none where it is not open.
    pub(crate) fn place(&self, address: &PageAddress) -> Option<usize> {
        self.visits().position(|visit| visit.address == *address)
    }

    /// Close a page over Arrange by its place from the bottom, with every page over it: from a place of `visits`, every
    /// page over the page there.
    pub(super) fn close_from(&mut self, at: usize) {
        self.over.truncate(at);
    }
}
