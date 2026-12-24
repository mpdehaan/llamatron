// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The walk of every kind of page, on the tests' set and on each fixture, each with a named generator of every kind
//! (1499 A). Each tab of a kind of page not met before is walked once, as a person uses it: the arrows from every field,
//! every choice field's picker, every setting entered from its declaration, Space, and a double click on every place
//! against ENTER there; after every input, the page the window answers keys from is the page built now. A test a kind
//! of object, which nextest runs side by side; within each, the tabs found are walked side by side, on threads.

mod arrows;
mod fields;
mod pickers;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::history::History;
use llamatron_document::testing::fixtures::{arena_rock, FIXTURES};
use llamatron_document::Document;
use llamatron_model::addresses::PatternRef;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::trail::PageVisit;
use llamatron_session::set_session::SetSession;
use llamatron_song_writing::choices::WizardChoices;
use llamatron_synthesis::dsp::threads::{map_on_threads, thread_count};

use crate::description::details::UiFieldDescription;
use crate::description::legend::UiLegendKey;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{TEST_SET, WIZARD_SEED};
use crate::testing::live_pages::{live_addresses, with_every_generator};
use crate::testing::{click_inputs, gauge_drag_inputs, held_stroke, key_stroke};
use crate::window::input::{UiChosenAction, UiClickCount, UiModifiers, UiUserInput};
use crate::window::targets::{UiTargetId, UiTargetTable};
use crate::window::tests::new_song_address;
use crate::window::UiWindow;

/// The keys this file presses, each by what it does here.
const UNDO_KEY: Key = Key::Control('z');

/// The kinds of page the walk is split by, a test each: a track's and a clip's by the kind of track.
#[derive(Clone, Copy, Debug, PartialEq)]
enum UiWalkedKind {
    Arrange,
    SetFile,
    Scene,
    Track(TrackType),
    Clip(TrackType),
    Item(SidebarMode),
    NewSong,
}

impl UiWalkedKind {
    fn of(address: &PageAddress, song: &Song) -> Option<UiWalkedKind> {
        match address {
            PageAddress::Arrange => Some(UiWalkedKind::Arrange),
            PageAddress::SetFile => Some(UiWalkedKind::SetFile),
            PageAddress::Scene { .. } => Some(UiWalkedKind::Scene),
            PageAddress::Track { track, .. } => Some(UiWalkedKind::Track(song.track_type(*track))),
            PageAddress::Clip { track, .. } => Some(UiWalkedKind::Clip(song.track_type(*track))),
            PageAddress::Item { mode, .. } => Some(UiWalkedKind::Item(*mode)),
            PageAddress::Pending(_) => Some(UiWalkedKind::NewSong),
            PageAddress::OwnEditor(_) | PageAddress::StressTable => None,
        }
    }
}

/// How many sets are walked: the tests' set, then each fixture.
const WALKED_SETS: usize = 1 + FIXTURES.len();

/// A set walked, by its place among the sets walked, with its name: the tests' set, then each fixture, each with a
/// named generator of every kind added.
fn walked_set(index: usize) -> (&'static str, Document) {
    let (name, document) = match index.checked_sub(1).map(|at| &FIXTURES[at]) {
        None => (TEST_SET, Document::open(Path::new(TEST_SET)).expect("the tests' set opens")),
        Some(fixture) => (fixture.name, (fixture.build)()),
    };
    (name, with_every_generator(document))
}

/// The window walked, the inputs it was sent, what went wrong, and the page and tab walked, which each problem names.
pub(super) struct UiPageWalk {
    pub(super) window: UiWindow,
    pub(super) inputs: usize,
    pub(super) problems: Vec<String>,
    pub(super) at: String,
    undone: u64,
}

impl UiPageWalk {
    /// A walk on a window of a set walked, by its place among the sets walked, as the set opens.
    fn new(set: usize) -> UiPageWalk {
        let (name, document) = walked_set(set);
        let window = UiWindow::new(SetSession::new(document));
        UiPageWalk { window, inputs: 0, problems: Vec::new(), at: name.to_string(), undone: 0 }
    }

    /// Send an input, the window described after it as the program describes it after each, then check that the page the
    /// window answers the next key from is the page built now.
    pub(super) fn perform(&mut self, input: UiUserInput) {
        let said = format!("{input:?}");
        self.window.perform(input);
        self.window.description();
        self.inputs += 1;
        if *self.window.describe_page() != self.window.build_placed_page(&self.window.shown_visit())
        {
            self.problem(&format!("after {said} the stored page is not the page built now"));
        }
        let legend = self.window.page_legend();
        let has_room = |room: &Vec<UiLegendKey>| legend.iter().all(|key| room.contains(key));
        if !legend.is_empty() && !self.window.legend_rooms().iter().any(has_room) {
            self.problem(&format!("after {said} the legend is one the page has no room for"));
        }
    }

    /// Press a key by its name.
    pub(super) fn press(&mut self, key: Key) {
        self.perform(UiUserInput::Key(key_stroke(key)));
    }

    /// An arrow pressed as one held down, which stays at the page's edge; Up past the page's top gives the keys to the
    /// top bar, and Down brings them back.
    pub(super) fn hold(&mut self, key: Key) {
        self.perform(UiUserInput::Key(held_stroke(key)));
        if self.window.session.navigation.region()
            == llamatron_session::navigation::KeyRegion::TopBar
        {
            self.press(Key::Down);
        }
    }

    pub(super) fn choose(&mut self, action: Command) {
        self.perform(UiUserInput::Action(UiChosenAction { action }));
    }

    /// Click a target once or twice, as the page sends a click.
    pub(super) fn click(&mut self, target: UiTargetId, clicks: UiClickCount) {
        for input in click_inputs(target, clicks) {
            self.perform(input);
        }
    }

    /// Drag along a field's gauge through places along its track, as shares of its width, as the page sends a drag;
    /// nothing where the page does not show the field.
    pub(super) fn drag_gauge(&mut self, name: &FieldId, places: &[f64]) {
        let Some(target) = self.target(&Focus::Field(name.clone())) else { return };
        for input in gauge_drag_inputs(target, places, UiModifiers::default()) {
            self.perform(input);
        }
    }

    /// Click a place of the page shown; false where the page does not show it.
    pub(super) fn click_place(&mut self, place: &Focus, clicks: UiClickCount) -> bool {
        let Some(target) = self.target(place) else { return false };
        self.click(target, clicks);
        true
    }

    /// Put the cursor on a place of the page shown, pressing nothing; false where the page does not show it.
    pub(super) fn stand_on(&mut self, place: &Focus) -> bool {
        self.window.session.navigation.trail_mut().top_mut().cursor = Some(place.clone());
        self.target(place).is_some()
    }

    /// The target a place of the page shown stands at.
    pub(super) fn target(&self, place: &Focus) -> Option<UiTargetId> {
        UiTargetTable::of(self.window.describe_page().places()).target(place)
    }

    /// What the page's cursor is on, as the page shows it.
    pub(super) fn cursor(&self) -> Option<Focus> {
        self.window.describe_page().cursor_place()
    }

    /// The steps made so far of what the page shown changes, which undo never lowers: of the object a person fills in
    /// there, and of the set but on that object's own page.
    pub(super) fn steps(&self) -> u64 {
        let set = self.window.session.document.undo_step_count();
        match (self.window.page_address(), self.window.session.navigation.trail().top().steps()) {
            (PageAddress::Pending(steps), _) => steps.step_count(),
            (_, Some(on_tab)) => set + on_tab.step_count(),
            _ => set,
        }
    }

    /// The object a person fills in on the page shown; none where it shows none.
    fn filled_in(&self) -> Option<&SharedPending> {
        self.window.session.navigation.trail().top().steps().map(History::current)
    }

    /// A change about to be made, by what it is.
    pub(super) fn begin(&self, what: String) -> UiChange {
        let document = &self.window.session.document;
        let (set, global) = (document.setlist().clone(), document.global().clone());
        let filled_in = self.filled_in().cloned();
        UiChange { what, steps: self.steps(), undone: self.undone, set, global, filled_in }
    }

    /// The steps a change made since it began and left standing, changes begun within it taken back: its undo steps,
    /// and a change of the global settings, which makes none (3639 A).
    pub(super) fn made(&self, change: &UiChange) -> u64 {
        let is_global_changed = *self.window.session.document.global() != change.global;
        self.undo_steps(change) + u64::from(is_global_changed)
    }

    /// The undo steps a change made since it began and left standing.
    fn undo_steps(&self, change: &UiChange) -> u64 {
        (self.steps() - change.steps) - (self.undone - change.undone)
    }

    /// Undo every step a change made, each by its key, and set the global settings back as they stood, which no undo
    /// does; the set, and the object a person fills in on the page, must then be as they were before it.
    pub(super) fn take_back(&mut self, change: UiChange) {
        for _ in 0..self.undo_steps(&change) {
            self.press(UNDO_KEY);
            self.undone += 1;
        }
        let UiChange { what, set, global, filled_in, .. } = change;
        let restored = self.window.session.edit(|scope, _| {
            *scope.global = global;
            Ok(())
        });
        if restored.is_err() || *self.window.session.document.setlist() != set {
            self.problem(&format!("undo after {what} does not give the set back"));
        }
        let scope = self.window.session.document.scope();
        let now = self.filled_in();
        let differing =
            filled_in.zip(now).and_then(|(before, now)| now.first_change(&before, scope));
        if let Some(changed) = differing {
            self.problem(&format!("undo after {what} does not give {} back", changed.words()));
        }
    }

    /// Close whatever is open over the page by ESC, as a person does.
    pub(super) fn close_subwindow(&mut self) {
        for _ in 0..MOST_CLOSES {
            if !self.window.has_subwindow() {
                return;
            }
            self.press(Key::Escape);
        }
        self.problem("ESC does not close what is open over the page");
    }

    /// Whether the last input was refused with a reason in the status.
    pub(super) fn is_refused_with_reason(&self) -> bool {
        self.window.session.status().is_refusal
            && !self.window.session.status().text.trim().is_empty()
    }

    pub(super) fn problem(&mut self, text: &str) {
        self.problems.push(format!("{}: {text}", self.at));
    }

    /// Whether the page of an address is shown: that very page, or that of an object of the same kind a person fills in,
    /// whose address follows each change.
    fn is_shown(&self, address: &PageAddress) -> bool {
        let shown = self.window.page_address();
        let filled_in = shown.pending().zip(address.pending());
        shown == address || filled_in.is_some_and(|(now, before)| now.is_same_kind(before))
    }

    /// Put the window back on a page as a visit shows it (its tab, its kit's voice), nothing open over it, after a
    /// check that may have left it; an object a person fills in there stays as it now stands, with its steps.
    fn return_to(&mut self, visit: &PageVisit) {
        self.close_subwindow();
        if !self.is_shown(&visit.address) {
            self.press(Key::Escape);
        }
        if !self.is_shown(&visit.address) {
            self.window.show_arrange();
            self.window.open(visit.address.clone());
        }
        let address = self.window.page_address().clone();
        let mut visit = visit.clone();
        visit.address = address;
        self.put_visit(visit);
    }

    /// Put the page on top as a visit shows it, the window described after it as after an input.
    fn put_visit(&mut self, visit: PageVisit) {
        *self.window.session.navigation.trail_mut().top_mut() = visit;
        self.window.description();
    }
}

/// The most ESC a walk presses to close what is open over the page.
const MOST_CLOSES: usize = 4;

/// A change the walk makes: what it is, the steps made and taken back before it, and the set, the global settings and
/// the object a person fills in on the page as they stood.
pub(super) struct UiChange {
    what: String,
    steps: u64,
    undone: u64,
    set: Setlist,
    global: GlobalSettings,
    filled_in: Option<SharedPending>,
}

/// The settings a test's walk has entered, one list shared among the threads that walk its tabs.
#[derive(Default)]
pub(super) struct UiEnteredSettings {
    names: Mutex<BTreeSet<String>>,
}

impl UiEnteredSettings {
    /// Add a setting about to be entered; false where a thread of the walk has entered it already.
    pub(super) fn insert(&self, name: String) -> bool {
        self.names.lock().unwrap_or_else(PoisonError::into_inner).insert(name)
    }

    fn is_empty(&self) -> bool {
        self.names.lock().unwrap_or_else(PoisonError::into_inner).is_empty()
    }
}

/// What a walk found: what went wrong, and the inputs sent.
type UiWalkFindings = (Vec<String>, usize);

/// A tab of a kind of page not met before, to be walked: the set it is on, by its place among the sets walked, the page
/// as it shows that tab, and the name its problems carry.
struct UiUnmetTab {
    set: usize,
    visit: PageVisit,
    at: String,
}

/// Every page of a kind on every set walked, each tab of a kind of page not met before: the tabs are found in turn,
/// then walked side by side by the threads, each taking the next tab left until none is, the settings entered added to
/// the walk's one list.
fn walk_kind(kind: UiWalkedKind, entered: &UiEnteredSettings) -> UiWalkFindings {
    let (tabs, mut problems, mut inputs) = unmet_tabs(kind);
    let next = AtomicUsize::new(0);
    let threads: Vec<usize> = (0..thread_count().min(tabs.len())).collect();
    for (mut found, sent) in map_on_threads(&threads, |_| walk_tabs(&tabs, &next, entered)) {
        problems.append(&mut found);
        inputs += sent;
    }
    (problems, inputs)
}

/// Every tab of a kind of page not met before on every set walked, each page opened as a person opens it and its tabs
/// clicked in turn: the tabs, what went wrong, and the inputs sent.
fn unmet_tabs(kind: UiWalkedKind) -> (Vec<UiUnmetTab>, Vec<String>, usize) {
    let mut seen = BTreeSet::new();
    let (mut tabs, mut problems, mut inputs) = (Vec::new(), Vec::new(), 0);
    for set in 0..WALKED_SETS {
        let mut walk = UiPageWalk::new(set);
        let document = &walk.window.session.document;
        let addresses: Vec<PageAddress> = std::iter::once(PageAddress::Arrange)
            .chain(live_addresses(document))
            .chain([new_song_address(WizardChoices::new(arena_rock(), WIZARD_SEED))])
            .filter(|address| UiWalkedKind::of(address, document.song()) == Some(kind))
            .collect();
        let name = walk.at.clone();
        for address in addresses {
            walk.at = format!("{name} {address:?}");
            tabs.append(&mut page_unmet_tabs(&mut walk, set, &address, &mut seen));
        }
        problems.append(&mut walk.problems);
        inputs += walk.inputs;
    }
    (tabs, problems, inputs)
}

/// Every tab of a page of a kind not met before, the page opened as a person opens it.
fn page_unmet_tabs(
    walk: &mut UiPageWalk,
    set: usize,
    address: &PageAddress,
    seen: &mut BTreeSet<String>,
) -> Vec<UiUnmetTab> {
    walk.window.show_arrange();
    assert!(*address == PageAddress::Arrange || walk.window.open(address.clone()));
    let page = walk.at.clone();
    let Some(kind) = UiWalkedKind::of(address, walk.window.session.document.song()) else {
        return Vec::new();
    };
    pattern_tab_problems(walk, address);
    let mut unmet = Vec::new();
    for tab in tabs_shown(walk) {
        walk.window.session.navigation.trail_mut().top_mut().show_tab(tab);
        if seen.insert(signature(&walk.window, kind)) {
            let visit = walk.window.session.navigation.trail().top().clone();
            unmet.push(UiUnmetTab { set, visit, at: format!("{page} {tab:?}") });
        }
    }
    unmet
}

/// The tabs a thread walks, each the next left, on a window of its set, one window a set, each page opened as a person
/// opens it.
fn walk_tabs(
    tabs: &[UiUnmetTab],
    next: &AtomicUsize,
    entered: &UiEnteredSettings,
) -> UiWalkFindings {
    let mut walks: BTreeMap<usize, UiPageWalk> = BTreeMap::new();
    while let Some(tab) = tabs.get(next.fetch_add(1, Ordering::Relaxed)) {
        let walk = walks.entry(tab.set).or_insert_with(|| UiPageWalk::new(tab.set));
        let address = &tab.visit.address;
        walk.at.clone_from(&tab.at);
        walk.window.show_arrange();
        assert!(*address == PageAddress::Arrange || walk.window.open(address.clone()));
        walk.put_visit(tab.visit.clone());
        walk_tab(walk, address, entered);
    }
    let (mut problems, mut inputs) = (Vec::new(), 0);
    for mut walk in walks.into_values() {
        problems.append(&mut walk.problems);
        inputs += walk.inputs;
    }
    (problems, inputs)
}

/// Every tab of the page shown, each clicked in turn as a person does; one of None for a page of no tabs.
fn tabs_shown(walk: &mut UiPageWalk) -> Vec<Option<TabName>> {
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else {
        return vec![None];
    };
    let tabs = page.tabs.labels.clone();
    let mut names = Vec::new();
    for name in tabs.iter().filter_map(|tab| tab.name) {
        walk.click_place(&Focus::Tab(name), UiClickCount::Single);
        names.push(Some(name));
    }
    if names.is_empty() {
        names.push(None);
    }
    names
}

/// What a tab of a kind of page is, by what it shows: its tabs, the tab chosen, and its fields' places and
/// controls, so that two tracks of the same kind are walked once and a generator of each kind apart.
fn signature(window: &UiWindow, kind: UiWalkedKind) -> String {
    let page = window.describe_page();
    let UiPageDescription::Details(page) = &*page else { return format!("{kind:?}") };
    let labels: Vec<&str> = page.tabs.labels.iter().map(|tab| tab.title.as_str()).collect();
    let chosen = page.chosen_tab().map(|tab| tab.title.as_str());
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let fields: Vec<String> = columns
        .flat_map(|column| {
            column.fields.iter().flat_map(UiFieldDescription::on_line).map(move |field| {
                format!(
                    "{:?} {} {:?}",
                    column.heading,
                    field.label,
                    std::mem::discriminant(&field.control)
                )
            })
        })
        .collect();
    let drawn =
        (page.list().is_some(), page.grid.is_some(), page.table.is_some(), page.sections.len());
    format!("{kind:?} {labels:?} {chosen:?} {fields:?} {drawn:?}")
}

/// Every check of one tab, each leaving the window on the tab again with nothing open and the set as it was.
fn walk_tab(walk: &mut UiPageWalk, address: &PageAddress, entered: &UiEnteredSettings) {
    let visit = walk.window.session.navigation.trail().top().clone();
    let before = walk.window.session.document.setlist().clone();
    tab_shape_problems(walk, address);
    let checks: &[fn(&mut UiPageWalk, &PageAddress)] =
        &[arrows::walk, pickers::walk, space_problems];
    for check in checks {
        check(walk, address);
        walk.return_to(&visit);
    }
    fields::walk(walk, entered);
    walk.return_to(&visit);
    double_click_problems(walk, &visit);
    walk.return_to(&visit);
    if *walk.window.session.document.setlist() != before {
        walk.problem("the walk of the tab leaves the set changed");
    }
}

/// A track's page's every tab is fields, or a list such as its More Generators, that the cursor moves through, never a
/// drawing of characters.
fn tab_shape_problems(walk: &mut UiPageWalk, address: &PageAddress) {
    if !matches!(address, PageAddress::Track { .. }) {
        return;
    }
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else { return };
    let has_fields = page.fields().next().is_some();
    if page.grid.is_some() || (!has_fields && page.list().is_none()) {
        walk.problem("a track's tab is drawn in characters");
    }
}

/// A pattern's page shows the tabs of its kind, opens on the first of them, and Tab shows each in turn, round to that
/// one again: each tab the pattern is drawn on
/// drawing it with the cursor in the drawing, never on the tab's word, as a click on the tab puts it too, and each tab
/// of its settings (Details, Fades) showing its fields.
fn pattern_tab_problems(walk: &mut UiPageWalk, address: &PageAddress) {
    let PageAddress::Item { mode: SidebarMode::Patterns, name } = address else { return };
    let object = PageObject::Pattern(PatternRef { name: name.clone() });
    let scope = walk.window.session.document.scope();
    if !object.exists(scope) {
        return walk.problem("the set has no such pattern");
    }
    let tabs = Page::of(&object).tabs(&object, scope);
    let expected: Vec<TabName> = tabs.iter().map(|tab| tab.name).collect();
    let shown = |walk: &UiPageWalk| match &*walk.window.describe_page() {
        UiPageDescription::Details(page) => {
            let names = page.tabs.labels.iter().filter_map(|tab| tab.name).collect::<Vec<_>>();
            let chosen = page.chosen_tab().and_then(|tab| tab.name);
            let is_drawn = page.grid.is_some() || !page.sections.is_empty();
            (names, chosen, is_drawn, !page.groups.is_empty())
        }
        _ => (Vec::new(), None, false, false),
    };
    let (names, chosen, _, _) = shown(walk);
    if names != expected || chosen != expected.first().copied() {
        return walk.problem(&format!("its tabs are {names:?} on {chosen:?}, not {expected:?}"));
    }
    for name in expected.iter().cycle().skip(1).take(expected.len()) {
        walk.press(Key::Tab);
        let (_, chosen, is_drawn, has_fields) = shown(walk);
        let is_drawing = is_pattern_drawing(*name);
        let is_shown_as_its_kind = if is_drawing { is_drawn } else { has_fields };
        if chosen != Some(*name) || !is_shown_as_its_kind {
            walk.problem(&format!("Tab shows {chosen:?}, drawn {is_drawn}, not {name:?}"));
        }
        if is_drawing {
            landing_problems(walk, *name);
        }
    }
}

/// A pattern's drawn tab, just shown by Tab, has the cursor in its drawing, never on the tab's word, as a click on the
/// tab puts it too.
fn landing_problems(walk: &mut UiPageWalk, name: TabName) {
    let tabbed = walk.cursor();
    walk.click_place(&Focus::Tab(name), UiClickCount::Single);
    for (way, cursor) in [("Tab", tabbed), ("a click on it", walk.cursor())] {
        if matches!(cursor, None | Some(Focus::Tab(_))) {
            walk.problem(&format!("{name:?} shown by {way} puts the cursor on {cursor:?}"));
        }
    }
}

/// Space never listens, and plays only from a scene's page; Play and Stop answer from the page built now.
fn space_problems(walk: &mut UiPageWalk, address: &PageAddress) {
    if *address == PageAddress::Arrange {
        return;
    }
    // Where the page opens in a pattern's drawing, Space puts a note there, an edit taken back after.
    let change = walk.begin("Space where the tab opens".to_string());
    walk.press(Key::Space);
    walk.take_back(change);
    let session = &walk.window.session;
    if session.playback.transport().is_previewing() || session.playback.preview().is_playing() {
        walk.problem(&format!("Space listens: {}", walk.window.session.status().text));
    }
    if walk.window.is_playing() && !matches!(address, PageAddress::Scene { .. }) {
        walk.problem(&format!("Space plays: {}", walk.window.session.status().text));
    }
    walk.choose(Command::Silence);
    walk.choose(Command::Play);
    walk.choose(Command::Stop);
    walk.choose(Command::Silence);
}

/// What a person sees after an input on a place: the page by its path, the tab, what the cursor is on, what is open over
/// the page, and the steps the input made.
fn seen(walk: &UiPageWalk, change: &UiChange) -> String {
    let (path, cursor) = (walk.window.path(), walk.cursor());
    let tab = &walk.window.session.navigation.trail().top().tab;
    let subwindow = &walk.window.subwindow();
    format!("{path:?} {tab:?} {cursor:?} {subwindow:?} {} steps", walk.made(change))
}

/// A double click on every place of the tab but its tabs does what ENTER does with the cursor there; a click on a
/// drawing lands on one of its cells, which its own tests hold, one on the name of a group of settings on its first
/// field, and a place only a drag lands on takes no click.
fn double_click_problems(walk: &mut UiPageWalk, visit: &PageVisit) {
    let places: Vec<Focus> =
        walk.window.describe_page().places().into_iter().map(|(_, place)| place).collect();
    let is_walked = |place: &Focus| {
        let leads_elsewhere =
            matches!(place, Focus::Tab(_) | Focus::GridCell | Focus::SettingsGroup(_));
        !leads_elsewhere && !place.is_drop_only()
    };
    let places = places.into_iter().filter(is_walked);
    for place in places {
        let change = walk.begin(format!("ENTER on {place:?}"));
        walk.stand_on(&place);
        walk.press(Key::Enter);
        let on_enter = seen(walk, &change);
        walk.return_to(visit);
        walk.take_back(change);
        // An undo shows what it changed, an item of the tab other than the one the places were read beside.
        walk.return_to(visit);
        let change = walk.begin(format!("a double click on {place:?}"));
        let on_double = match walk.target(&place) {
            Some(target) => {
                walk.click(target, UiClickCount::Double);
                seen(walk, &change)
            }
            None => format!("{place:?} is not shown"),
        };
        walk.return_to(visit);
        walk.take_back(change);
        walk.return_to(visit);
        if on_enter != on_double {
            walk.problem(&format!(
                "a double click on {place:?} shows {on_double}, ENTER {on_enter}"
            ));
        }
    }
}

/// Walk every page of a kind, failing with every problem met.
fn assert_walked(kind: UiWalkedKind) {
    let entered = UiEnteredSettings::default();
    let (problems, inputs) = walk_kind(kind, &entered);
    assert!(inputs > 0, "{kind:?}: the walk sent no input");
    let is_arrange = kind == UiWalkedKind::Arrange;
    assert!(is_arrange || !entered.is_empty(), "{kind:?}: the walk entered no setting");
    assert!(problems.is_empty(), "{kind:?}: {problems:#?}");
}

#[test]
fn every_kind_of_arrange_is_walked() {
    assert_walked(UiWalkedKind::Arrange);
}

#[test]
fn every_kind_of_set_page_is_walked() {
    assert_walked(UiWalkedKind::SetFile);
}

#[test]
fn every_kind_of_scene_page_is_walked() {
    assert_walked(UiWalkedKind::Scene);
}

#[test]
fn every_kind_of_melodic_tracks_page_is_walked() {
    assert_walked(UiWalkedKind::Track(TrackType::Normal));
}

#[test]
fn every_kind_of_drum_tracks_page_is_walked() {
    assert_walked(UiWalkedKind::Track(TrackType::Drum));
}

#[test]
fn every_kind_of_kit_tracks_page_is_walked() {
    assert_walked(UiWalkedKind::Track(TrackType::Kit));
}

#[test]
fn every_kind_of_melodic_clips_page_is_walked() {
    assert_walked(UiWalkedKind::Clip(TrackType::Normal));
}

#[test]
fn every_kind_of_drum_clips_page_is_walked() {
    assert_walked(UiWalkedKind::Clip(TrackType::Drum));
}

#[test]
fn every_kind_of_kit_clips_page_is_walked() {
    assert_walked(UiWalkedKind::Clip(TrackType::Kit));
}

#[test]
fn every_kind_of_scale_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Scales));
}

#[test]
fn every_kind_of_draw_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Draws));
}

#[test]
fn every_kind_of_mixers_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Mixers));
}

#[test]
fn every_kind_of_generator_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Generators));
}

#[test]
fn every_kind_of_pattern_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Patterns));
}

#[test]
fn every_kind_of_new_songs_page_is_walked() {
    assert_walked(UiWalkedKind::NewSong);
}
