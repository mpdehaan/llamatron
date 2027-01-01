// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every drag of one thing of the window onto another that a person can make, on a set that has a thing of each kind to
//! drag, for the walks that make each: the page it is made on, where it is pressed, where it is let go, and whether it
//! lands there.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::sound_tabs::part_tabs;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{PageName, MSG_EXISTING_PATTERN_CHOICE};
use llamatron_strings::text::window::MSG_ALL_PATTERNS;

use crate::description::details::UiFieldDescription;
use crate::description::drag::UiDragLook;
use crate::testing::constants::{ADD_KEY, KIT_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::{details, live_addresses, open_page};
use crate::testing::patterns::tile_target;
use crate::testing::{
    click_on, drag_step, key_stroke, press_on, subwindow_list, UiDescriptionReader,
};
use crate::window::input::{UiChosenAction, UiClickCount, UiDragPhase, UiUserInput};
use crate::window::targets::{UiTargetId, UiTargetTable};
use crate::window::UiWindow;

/// The scene and the melodic track the drags use beside the tests' own, the groups of patterns one is dragged between, a
/// groove of the program's own, and the kinds of page whose effects are dragged, as the drags are named.
mod test_names {
    pub(super) const NEXT_SCENE: &str = "verse";
    pub(super) const OTHER_TRACK: &str = "lead";
    pub(super) const OWN_GROUP: &str = "chords";
    pub(super) const OTHER_GROUP: &str = "bass";
    pub(super) const UNGROUPED: &str = "UNGROUPED";
    pub(super) const GROOVE: &str = "8th swing 58";
    pub(super) const INSTRUMENT: &str = "instrument";
    pub(super) const MIXER: &str = "mixer";
}
use test_names::{
    GROOVE, INSTRUMENT, MIXER, NEXT_SCENE, OTHER_GROUP, OTHER_TRACK, OWN_GROUP, UNGROUPED,
};

/// The slot an effect is dragged from, the empty one and another effect's it is dragged onto, side by side, and what
/// each contains as its picker shows it: effects whose boxes a wide window shows side by side.
const FIRST_SLOT: usize = 1;
const EMPTY_SLOT: usize = 2;
const OTHER_SLOT: usize = 3;
const SLOTS: [(usize, &str); 3] =
    [(FIRST_SLOT, "Bitcrush"), (EMPTY_SLOT, "(empty)"), (OTHER_SLOT, "Tilt EQ")];
/// How many patterns each clip the drags use plays, so that a row is between two others.
const PATTERNS_PLAYED: usize = 3;
/// What is between a drag's name and the kind of thing it is made on.
const NAME_JOIN: &str = ", ";
/// What a walk is told of a set that lacks what a drag needs.
const SHOWN: &str = "the window shows what is dragged";

/// What letting a drag go does: it lands there, a change of the set, which Undo takes back; it chooses what a field
/// shows, which is no change of the set and Bksp takes back; or it changes nothing, refused or over no place it can land
/// on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiDragEnd {
    Lands,
    Chooses,
    ChangesNothing,
}

impl UiDragEnd {
    /// What a drag did, from what it could change before it and after it.
    pub fn from_states(before: &UiDragState, after: &UiDragState) -> UiDragEnd {
        let is_chosen_alone = UiDragState { chosen: before.chosen.clone(), ..after.clone() };
        if after == before {
            UiDragEnd::ChangesNothing
        } else if is_chosen_alone == *before {
            UiDragEnd::Chooses
        } else {
            UiDragEnd::Lands
        }
    }
}

/// What a drag is pressed on or let go on: a place of the page, a row of the sidebar's list by its name, or a tile of the
/// window of the patterns or a row of its list, by its words.
#[derive(Clone, Debug)]
enum UiDragSpot {
    Page(Focus),
    SidebarRow(String),
    Tile(String),
    PatternRow(String),
}

/// A drag: its name, the page it is made on, the button of the list it needs open, the place pressed, the place it is let
/// go on, and what that does.
#[derive(Clone, Debug)]
pub struct UiDragCase {
    pub name: String,
    page: PageAddress,
    list: Command,
    from: UiDragSpot,
    onto: UiDragSpot,
    pub end: UiDragEnd,
}

/// What a drag can change: the set, and what the fields over a piano roll show that say where what is behind its notes is
/// from.
#[derive(Clone, Debug, PartialEq)]
pub struct UiDragState {
    setlist: Setlist,
    chosen: Vec<String>,
}

/// A drag as the window makes it: the targets pressed and let go on, how the block on the pointer looks, the name of the
/// thing dragged, where it would land and how, none where it cannot; and what it could change, before it, after it, and
/// after it is taken back where it changed something.
#[derive(Clone, Debug, PartialEq)]
pub struct UiDragMade {
    pub from: UiTargetId,
    pub onto: UiTargetId,
    pub look: UiDragLook,
    pub name: String,
    pub landing: Option<(UiTargetId, LandingKind)>,
    pub before: UiDragState,
    pub after: UiDragState,
    pub undone: UiDragState,
}

impl UiDragState {
    /// What a drag could change, as it is now.
    pub fn of(window: &UiWindow) -> UiDragState {
        let setlist = window.session.document.setlist().clone();
        UiDragState { setlist, chosen: roll_sources(window) }
    }
}

/// What the fields over a piano roll show that say where what is behind its notes is from; nothing on any other page.
fn roll_sources(window: &UiWindow) -> Vec<String> {
    let is_source =
        |field: &&UiFieldDescription| matches!(field.id(), Some(FieldId::RollSource(_)));
    let page = details(window);
    let fields = page.iter().flat_map(|page| page.fields()).filter(is_source);
    fields.map(|field| field.value_text.clone()).collect()
}

impl UiDragCase {
    /// The page shown and the list the drag needs open, from any page.
    pub fn open(&self, window: &mut UiWindow) {
        if window.session.has_settings_window() {
            window.leave_dialog();
        }
        open_page(window, &self.page);
        show_list(window, self.list);
        window.lay_out_drawing();
    }

    /// The drag made whole by the inputs the page sends, and then taken back; none where the window does not show both
    /// its places, or drags nothing.
    pub fn make(&self, window: &mut UiWindow) -> Option<UiDragMade> {
        self.open(window);
        let before = UiDragState::of(window);
        let (from, onto) = (target(window, &self.from)?, target(window, &self.onto)?);
        window.perform(press_on(from, UiClickCount::Single));
        window.perform(drag_step(from, UiDragPhase::Start, from));
        window.perform(drag_step(from, UiDragPhase::Move, onto));
        let shown = window.drag_description()?;
        window.perform(drag_step(from, UiDragPhase::End, onto));
        let after = UiDragState::of(window);
        match UiDragEnd::from_states(&before, &after) {
            UiDragEnd::Lands => act(window, Command::Undo),
            UiDragEnd::Chooses => {
                window.perform(UiUserInput::Key(key_stroke(Key::Backspace)));
            }
            UiDragEnd::ChangesNothing => {}
        }
        let landing = shown.landing.map(|landing| (landing.target, landing.kind));
        let undone = UiDragState::of(window);
        let (look, name) = (shown.look, shown.name);
        Some(UiDragMade { from, onto, look, name, landing, before, after, undone })
    }
}

fn act(window: &mut UiWindow, action: Command) {
    window.perform(UiUserInput::Action(UiChosenAction { action }));
}

/// The target of what a drag is pressed on or let go on, as it is shown.
fn target(window: &UiWindow, spot: &UiDragSpot) -> Option<UiTargetId> {
    match spot {
        UiDragSpot::Page(place) => UiTargetTable::of(window.describe_page().places()).target(place),
        UiDragSpot::SidebarRow(name) => {
            let row = Focus::Row(ListRowId::new(name));
            UiTargetTable::of(window.sidebar().list.places()).target(&row)
        }
        UiDragSpot::Tile(name) => tile_target(&window.subwindow(), name),
        UiDragSpot::PatternRow(title) => {
            let open = window.subwindow();
            let rows = &subwindow_list(&open)?.rows;
            rows.iter().find(|row| row.name() == title).map(|row| row.target)
        }
    }
}

/// The list of a button of the top bar shown, by a click on it, and by a second one where the first closed the list.
fn show_list(window: &mut UiWindow, list: Command) {
    act(window, list);
    let is_open = |window: &UiWindow| window.sidebar().is_open || window.has_subwindow();
    if !is_open(window) {
        act(window, list);
    }
}

/// The drags as they are listed: the page and the list that the next ones are made with.
struct UiDragCases {
    cases: Vec<UiDragCase>,
    page: PageAddress,
    list: Command,
}

impl UiDragCases {
    /// No drags yet, on Arrange with the sidebar's scales.
    fn new() -> UiDragCases {
        UiDragCases { cases: Vec::new(), page: PageAddress::Arrange, list: Command::ScalesMode }
    }

    fn add(&mut self, name: &str, (from, onto): (UiDragSpot, UiDragSpot), end: UiDragEnd) {
        self.cases.push(UiDragCase {
            name: name.to_string(),
            page: self.page.clone(),
            list: self.list,
            from,
            onto,
            end,
        });
    }

    /// A drag from a place of the page to another that lands there.
    fn lands(&mut self, name: &str, from: &Focus, onto: &Focus) {
        self.add(name, (on_page(from), on_page(onto)), UiDragEnd::Lands);
    }

    /// A row of the sidebar's list dragged onto a place of the page, landing there.
    fn item_lands(&mut self, name: &str, item: &str, onto: &Focus) {
        self.add(name, (in_sidebar(item), on_page(onto)), UiDragEnd::Lands);
    }

    /// A row of the sidebar's list dragged onto a place of the page that refuses it.
    fn item_is_refused(&mut self, name: &str, item: &str, onto: &Focus) {
        self.add(name, (in_sidebar(item), on_page(onto)), UiDragEnd::ChangesNothing);
    }
}

fn on_page(place: &Focus) -> UiDragSpot {
    UiDragSpot::Page(place.clone())
}

fn in_sidebar(item: &str) -> UiDragSpot {
    UiDragSpot::SidebarRow(item.to_string())
}

fn row(name: &str) -> Focus {
    Focus::Row(ListRowId::new(name))
}

/// A cell of Arrange, by its track's and its scene's names.
fn cell(reader: &UiDescriptionReader, track: &str, scene: &str) -> Focus {
    reader.cell(track, scene)
}

fn track(reader: &UiDescriptionReader, name: &str) -> Focus {
    reader.track_header(name)
}

fn scene(reader: &UiDescriptionReader, name: &str) -> Focus {
    reader.scene_header(name)
}

/// The page of a cell's clip, whose first tab shows its row of patterns.
fn clip_page(reader: &UiDescriptionReader, track: &str, scene: &str) -> PageAddress {
    match cell(reader, track, scene) {
        Focus::Clip { track, scene } => PageAddress::Clip { track, scene },
        _ => PageAddress::Arrange,
    }
}

/// The names in the row of patterns of the clip's page shown, in order.
fn played(window: &UiWindow) -> Vec<String> {
    let row = details(window).and_then(|page| page.pattern_row);
    let patterns = row.map(|row| row.patterns).unwrap_or_default();
    patterns.into_iter().map(|pattern| pattern.name).collect()
}

/// The patterns of its track's kind that the clip whose page is shown does not play, by name.
fn unplayed(window: &UiWindow) -> Vec<String> {
    let &PageAddress::Clip { track, .. } = window.page_address() else { return Vec::new() };
    let played = played(window);
    let of_its_kind = patterns_for_track(window.session.document.scope(), track);
    of_its_kind.into_iter().filter(|name| !played.contains(name)).collect()
}

/// Where an effect's slot is dragged by on the page, by its number from 1: its tile.
fn slot(number: usize) -> Focus {
    Focus::Tab(part_tabs::FX.at(number - 1))
}

/// The FX field of the effect's slot of a number from 1, on the slot's tile.
#[expect(clippy::expect_used, reason = "the slot's settings are shown")]
fn slot_field(window: &UiWindow, number: usize) -> UiTargetId {
    let places = window.describe_page().places();
    let is_head = |(_, place): &(UiTargetId, Focus)| {
        place.effect_block_head_of().is_some_and(|(_, shown)| shown == number)
    };
    places.into_iter().find(is_head).map(|(target, _)| target).expect(SHOWN)
}

/// An effect chosen in a slot's picker, by its name as the picker shows it.
fn choose_effect(window: &mut UiWindow, number: usize, effect: &str) {
    let field = slot_field(window, number);
    click_on(window, field, UiClickCount::Single);
    let picker = window.subwindow();
    let rows = subwindow_list(&picker).map(|list| list.rows.clone()).unwrap_or_default();
    let chosen = rows.into_iter().find(|row| row.name() == effect);
    assert!(chosen.is_some(), "the picker offers {effect}");
    if let Some(row) = chosen {
        click_on(window, row.target, UiClickCount::Single);
    }
}

/// A reader on Arrange of the drags' set: the tests' set with a scale and a scene of empty cells added, and a melodic
/// clip and one of the kit that play several patterns; the name of that scene and of that scale.
fn prepared() -> (UiDescriptionReader, String, String) {
    let mut reader = UiDescriptionReader::new();
    reader.click_place(&Focus::AddScene, UiClickCount::Single);
    let empty = reader.scene_names().last().cloned().unwrap_or_default();
    reader.click_mode(PageName::SCALES);
    let shown = reader.sidebar_rows();
    reader.click(&shown[0], UiClickCount::Single);
    reader.press(ADD_KEY);
    let scales = reader.sidebar_rows();
    let scale = scales.into_iter().find(|name| !shown.contains(name)).unwrap_or_default();
    for track in [TEST_TRACK, KIT_TRACK] {
        go_to_arrange(&mut reader);
        reader.click_cell(track, NEXT_SCENE, UiClickCount::Double);
        for other in unplayed(reader.window()).iter().take(PATTERNS_PLAYED - 1) {
            reader.press(ADD_KEY);
            reader.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE);
            reader.click_subwindow_row(other);
        }
    }
    go_to_arrange(&mut reader);
    (reader, empty, scale)
}

fn go_to_arrange(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::BackToArrange }));
}

/// The drags of Arrange's own things: a scene, a track and a clip.
fn add_arrange_cases(cases: &mut UiDragCases, reader: &UiDescriptionReader, empty: &str) {
    let (first, next) = (scene(reader, TEST_SCENE), scene(reader, NEXT_SCENE));
    let (melodic, other) = (track(reader, TEST_TRACK), track(reader, OTHER_TRACK));
    let clip = cell(reader, TEST_TRACK, TEST_SCENE);
    let (beside, below) = (cell(reader, OTHER_TRACK, TEST_SCENE), cell(reader, TEST_TRACK, empty));
    for (name, from, onto) in [
        ("a scene onto the one after it", &first, &next),
        ("a scene onto the one before it", &next, &first),
        ("a track onto the one after it", &melodic, &other),
        ("a track onto the one before it", &other, &melodic),
        ("a clip onto another track", &clip, &beside),
        ("a clip onto another scene", &clip, &below),
    ] {
        cases.lands(name, from, onto);
    }
    for (name, onto) in [
        ("a clip onto a clip", cell(reader, TEST_TRACK, NEXT_SCENE)),
        ("a clip onto a kit's track", cell(reader, KIT_TRACK, empty)),
    ] {
        cases.add(name, (on_page(&clip), on_page(&onto)), UiDragEnd::ChangesNothing);
    }
}

/// The drags of a scale and of a groove of the sidebar onto Arrange: each onto what has a setting of its kind, and onto
/// what has none, which refuses it.
fn add_named_item_cases(cases: &mut UiDragCases, reader: &UiDescriptionReader, scale: &str) {
    let clip = cell(reader, TEST_TRACK, TEST_SCENE);
    let (first, melodic) = (scene(reader, TEST_SCENE), track(reader, TEST_TRACK));
    cases.list = Command::ScalesMode;
    for (name, onto) in [
        ("a scale onto a clip", &clip),
        ("a scale onto a scene", &first),
        ("a scale onto the corner", &Focus::Corner),
    ] {
        cases.item_lands(name, scale, onto);
    }
    let onto_a_track = "a scale onto a track";
    cases.item_is_refused(onto_a_track, scale, &melodic);
    cases.list = Command::GroovesMode;
    for (name, onto) in [
        ("a groove onto a scene", &first),
        ("a groove onto a track", &melodic),
        ("a groove onto the corner", &Focus::Corner),
    ] {
        cases.item_lands(name, GROOVE, onto);
    }
    let onto_a_clip = "a groove onto a clip";
    cases.item_is_refused(onto_a_clip, GROOVE, &clip);
}

/// The drags on a clip's row of patterns: one of the clip's moved to the right, to the left and last.
fn add_clip_cases(cases: &mut UiDragCases, window: &mut UiWindow, clip: &PageAddress, kind: &str) {
    cases.page = clip.clone();
    open_page(window, clip);
    let rows = played(window);
    let [first, second, .., last] = rows.as_slice() else { return };
    for (name, from, onto) in [
        ("a pattern to the right in a clip's row", first, row(second)),
        ("a pattern to the end of a clip's row", first, Focus::NewItem),
        ("a pattern to the left in a clip's row", last, row(first)),
    ] {
        cases.lands(&of_kind(name, kind), &row(from), &onto);
    }
}

/// A drag's name with the kind of thing it is made on.
fn of_kind(name: &str, kind: &str) -> String {
    [name, kind].join(NAME_JOIN)
}

/// The drags in the window of the patterns: a pattern onto the row of another group, onto that of the patterns in no
/// group, and onto that of every pattern, which takes none.
fn add_group_cases(cases: &mut UiDragCases, window: &UiWindow) {
    let setlist = window.session.document.setlist();
    let moved = setlist.patterns_in(Some(OWN_GROUP)).first().cloned().unwrap_or_default();
    cases.page = PageAddress::Arrange;
    cases.list = Command::PatternsMode;
    for (name, onto, end) in [
        ("a pattern onto a group", OTHER_GROUP, UiDragEnd::Lands),
        ("a pattern out of its group", UNGROUPED, UiDragEnd::Lands),
        ("a pattern onto every pattern", MSG_ALL_PATTERNS, UiDragEnd::ChangesNothing),
    ] {
        let onto = UiDragSpot::PatternRow(onto.to_string());
        cases.add(name, (UiDragSpot::Tile(moved.clone()), onto), end);
    }
    cases.list = Command::ScalesMode;
}

/// The drags of an effect's slot of an instrument or of a mixer: onto the slot of another effect and onto an empty one.
fn add_slot_cases(cases: &mut UiDragCases, window: &mut UiWindow, page: PageAddress, kind: &str) {
    open_page(window, &page);
    cases.page = page;
    for (number, effect) in SLOTS {
        choose_effect(window, number, effect);
    }
    let first = slot(FIRST_SLOT);
    for (name, number) in
        [("an effect onto another", OTHER_SLOT), ("an effect onto an empty slot", EMPTY_SLOT)]
    {
        cases.lands(&of_kind(name, kind), &first, &slot(number));
    }
}

/// The window on the drags' set, and every drag of it.
pub fn every_drag() -> (UiWindow, Vec<UiDragCase>) {
    let (reader, empty, scale) = prepared();
    let mut cases = UiDragCases::new();
    add_arrange_cases(&mut cases, &reader, &empty);
    add_named_item_cases(&mut cases, &reader, &scale);
    let clips = [(TEST_TRACK, "melodic"), (KIT_TRACK, "kit")];
    let clips = clips.map(|(track, kind)| (clip_page(&reader, track, NEXT_SCENE), kind));
    let mut window = reader.into_window();
    for (clip, kind) in &clips {
        add_clip_cases(&mut cases, &mut window, clip, kind);
    }
    add_group_cases(&mut cases, &window);
    for (page, kind) in slot_pages(&window) {
        add_slot_cases(&mut cases, &mut window, page, kind);
    }
    // A window of its own on that set, which has shown nothing yet, its boot to come.
    (UiWindow::new(SetSession::new(window.session.document)), cases.cases)
}

/// The first instrument's page and the first mixer's, each with whose effects it shows.
fn slot_pages(window: &UiWindow) -> Vec<(PageAddress, &'static str)> {
    let addresses = live_addresses(&window.session.document);
    let first = |is_of_kind: fn(&PageAddress) -> bool| {
        addresses.iter().find(|address| is_of_kind(address)).cloned()
    };
    let instrument = first(|address| matches!(address, PageAddress::Track { .. }));
    let mixer =
        first(|address| matches!(address, PageAddress::Item { mode: SidebarMode::Mixers, .. }));
    let pages = [(instrument, INSTRUMENT), (mixer, MIXER)];
    pages.into_iter().filter_map(|(address, kind)| Some((address?, kind))).collect()
}
