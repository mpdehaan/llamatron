// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages open, one over another, Arrange always first.

use std::iter;

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::history::History;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::bars::{Bar, PAGE_BUTTONS};
use llamatron_model::commands::pending_items::PendingItem;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::constants::tabs;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::instrument::pending_preset::PendingPreset;
use llamatron_model::objects::instrument::preset_choice::PresetChoice;
use llamatron_model::pages::own_editors::StepPlace;
use llamatron_model::pages::page::{Caption, Page};
use llamatron_model::pages::page_tab::{PageListKind, PageTab, TabItem, TabItemId, TabItems};
use llamatron_strings::text::window::MSG_WINDOW_ARRANGE_CAPTION;

use crate::carried_row::CarriedRow;
use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::gesture::{DragStart, TypedDigits};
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
/// the item chosen on each of its tabs that lists items, on a tab a person fills in an object on, the object with the steps of filling it in, on a setting's own editor the place its cursor is on, the
/// digits being typed into a field or the drag along a gauge going on, where one is, the row of its list picked up,
/// where one is, and the clip that opened the page, where a clip did.
#[derive(Clone, PartialEq)]
pub struct PageVisit {
    pub id: VisitId,
    pub address: PageAddress,
    pub cursor: Option<Focus>,
    pub tab: Option<TabName>,
    pub pattern: PatternView,
    chosen_items: Vec<TabItemId>,
    tab_object: Option<History<SharedPending>>,
    pub editor_place: StepPlace,
    pub typed: Option<TypedDigits>,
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
            tab_object: None,
            editor_place: StepPlace::from_step(0),
            typed: None,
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

    /// Show a tab by its name, the page's first where none is named; another tab than the one shown lets go of the
    /// object filled in there, so that the Presets tab always opens on the synth the instrument plays.
    pub fn show_tab(&mut self, name: Option<TabName>) {
        if self.tab != name {
            self.tab_object = self.address.tab_object(name).map(History::new);
        }
        self.tab = name;
    }

    /// The steps of filling in the object the page shows, its own or its tab's; none where it shows none.
    pub fn steps(&self) -> Option<&History<SharedPending>> {
        match &self.address {
            PageAddress::Pending(steps) => Some(steps),
            _ => self.tab_object.as_ref(),
        }
    }

    /// The same steps, to change them.
    pub(crate) fn steps_mut(&mut self) -> Option<&mut History<SharedPending>> {
        match &mut self.address {
            PageAddress::Pending(steps) => Some(steps),
            _ => self.tab_object.as_mut(),
        }
    }

    /// The object a person is filling in on the page before it changes the set, its own or its tab's; none where it
    /// shows none, or the set no longer holds what the object is made for.
    pub fn pending(&self, scope: ReadScope<'_>) -> Option<&SharedPending> {
        self.steps().map(History::current).filter(|object| object.exists(scope))
    }

    /// The preset chosen on the Presets tab, while the page shows it; none on any other tab or page.
    pub fn pending_preset(&self) -> Option<&PendingPreset> {
        self.steps()?.current().downcast()
    }

    /// What the Presets tab of an Instrument page has chosen, while the page shows it, else the synth's first preset.
    pub fn preset_choice(&self) -> PresetChoice {
        self.pending_preset().map(|pending| pending.choice().clone()).unwrap_or_default()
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
        let object = self.pending(scope)?.clone();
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
            Page::of(&object)
                .tabs(&object, scope, &self.preset_choice())
                .first()
                .map(|tab| tab.name)
        })
    }

    /// The tab the page shows as its object declares it; none for a page of no tabs.
    fn shown_page_tab(&self, scope: ReadScope<'_>) -> Option<PageTab> {
        let object = self.address.page_object(scope)?;
        let tabs = Page::of(&object).tabs(&object, scope, &self.preset_choice());
        match self.tab {
            Some(name) => tabs.into_iter().find(|tab| tab.name == name),
            None => tabs.into_iter().next(),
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
