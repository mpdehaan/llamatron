// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every drag of one thing of the window onto another that a person can make, on a set that has a thing of each kind to
//! drag, for the walks that make each: the page it is made on, where it is pressed, where it is let go, and whether it
//! lands there.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::{patterns_for_track, DropTrack};
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::sound_tabs::part_tabs;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::dragging::{DragPlace, LandingKind};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::pattern_page::roll_behind::RollSource;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{PageName, MSG_WIZARD_FORM_TAB};

use crate::description::details::UiFieldDescription;
use crate::description::drag::UiDragLook;
use crate::looks::drag::describe_drag;
use crate::testing::constants::{ADD_KEY, KIT_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::{
    click_tab, details, live_addresses, open_page, window_with_every_generator,
};
use crate::testing::{
    click_on, drag_step, key_stroke, press_on, subwindow_list, UiDescriptionReader,
};
use crate::window::input::{UiChosenAction, UiClickCount, UiDragPhase, UiUserInput};
use crate::window::targets::{UiTargetId, UiTargetTable};
use crate::window::UiWindow;

/// The scene and the melodic track the drags use beside the tests' own, the groups of patterns one is dragged between,
/// the pattern whose Roll one is dragged over and a kit's, a groove of the program's own, and the kinds of page whose
/// effects are dragged, as the drags are named.
mod test_names {
    pub(super) const NEXT_SCENE: &str = "verse";
    pub(super) const OTHER_TRACK: &str = "lead";
    pub(super) const OWN_GROUP: &str = "chords";
    pub(super) const OTHER_GROUP: &str = "bass";
    pub(super) const UNGROUPED: &str = "drive";
    pub(super) const TUNE: &str = "verse tune";
    pub(super) const KIT_PATTERN: &str = "verse beat";
    pub(super) const GROOVE: &str = "8th swing 58";
    pub(super) const INSTRUMENT: &str = "instrument";
    pub(super) const MIXER: &str = "mixer";
}
use test_names::{
    GROOVE, INSTRUMENT, KIT_PATTERN, MIXER, NEXT_SCENE, OTHER_GROUP, OTHER_TRACK, OWN_GROUP, TUNE,
    UNGROUPED,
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

/// The page a drag is made on, the song wizard's with the title of the tab shown.
#[derive(Clone, Debug)]
enum UiDragPage {
    At(PageAddress),
    SongWizard(&'static str),
}

/// What letting a drag go does: it lands there, a change of the set or of the items a tab lists, which Undo takes back;
/// it chooses what a field shows, which is no change of the set and Bksp takes back; or it changes nothing, refused or
/// over no place it can land on.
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

/// The windows a drag can be made in: every size, or only one wide enough to show both its places, as the slots of
/// effects, which a narrow window shows one at a time, or the last of the fields over a piano roll, which it shows once
/// the cursor is on one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiDragRoom {
    AnyWindow,
    WideWindow,
}

/// A drag: its name, the page it is made on, what the sidebar lists, the group folded there, the place pressed, the place
/// it is let go on, what that does, the windows it can be made in, and, for a row of a list moved down it, by how many
/// places, as the keys move it.
#[derive(Clone, Debug)]
pub struct UiDragCase {
    pub name: String,
    page: UiDragPage,
    sidebar: &'static str,
    folded: Option<ListGroupKind>,
    from: DragPlace,
    onto: DragPlace,
    pub end: UiDragEnd,
    pub room: UiDragRoom,
    pub downs: Option<usize>,
}

/// What a drag can change: the set; the names of the items a tab of the page lists, such as the sections of a song not
/// yet in it; and what the fields over a piano roll show that say where what is behind its notes is from.
#[derive(Clone, Debug, PartialEq)]
pub struct UiDragState {
    setlist: Setlist,
    items: Vec<String>,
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
        let items = listed_items(window).into_iter().map(|(name, _)| name).collect();
        UiDragState { setlist, items, chosen: roll_sources(window) }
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

/// The items a tab of the page lists, in order, each its name and its place; none on any other page.
fn listed_items(window: &UiWindow) -> Vec<(String, Focus)> {
    let Some(page) = details(window) else { return Vec::new() };
    let item = |field: &UiFieldDescription| {
        let id = field.id().filter(|id| matches!(id, FieldId::Item(_)))?;
        Some((field.label.clone(), Focus::Field(id.clone())))
    };
    page.fields().filter_map(item).collect()
}

impl UiDragPage {
    /// The page shown, from any other.
    fn open(&self, window: &mut UiWindow) {
        match self {
            UiDragPage::At(address) => open_page(window, address),
            UiDragPage::SongWizard(title) => {
                act(window, Command::BackToArrange);
                act(window, Command::SongWizard);
                click_tab(window, title);
            }
        }
    }
}

impl UiDragCase {
    /// The page shown and the sidebar listing what the drag needs, from any page, a piano roll laid out with what is
    /// behind its notes, as before each description of the window.
    pub fn open(&self, window: &mut UiWindow) {
        self.page.open(window);
        show_mode(window, self.sidebar);
        self.folded.iter().for_each(|group| fold(window, group));
        window.lay_out_roll();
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
        let page = window.describe_page();
        let shown = describe_drag(window.session.drag()?, &page, &window.sidebar().list);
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

/// The target of a place of the page or of the sidebar's list, as it is shown.
fn target(window: &UiWindow, place: &DragPlace) -> Option<UiTargetId> {
    let (places, place) = match place {
        DragPlace::Page(place) => (window.describe_page().places(), place),
        DragPlace::Sidebar(place) => (window.sidebar().list.places(), place),
    };
    UiTargetTable::of(places).target(place)
}

/// The sidebar's list of a mode shown, by a click on the mode's icon.
fn show_mode(window: &mut UiWindow, title: &str) {
    let modes = window.sidebar().modes.clone();
    if let Some(mode) = modes.iter().find(|mode| mode.title == title) {
        click_on(window, mode.target, UiClickCount::Single);
    }
}

/// A group of the sidebar's patterns folded by a click on its heading's mark, where its patterns are shown.
fn fold(window: &mut UiWindow, group: &ListGroupKind) {
    let list = window.sidebar().list.clone();
    let Some(at) = list.rows.iter().position(|row| row.group.as_ref() == Some(group)) else {
        return;
    };
    let is_open = list.rows.get(at + 1).is_some_and(|row| row.group.is_none() && !row.is_new_item);
    if let Some(mark) = list.rows[at].mark.as_ref().filter(|_| is_open) {
        click_on(window, mark.target, UiClickCount::Single);
    }
}

/// The drags as they are listed: the page, the sidebar's list, the group folded and the windows the next ones are made
/// with.
struct UiDragCases {
    cases: Vec<UiDragCase>,
    page: UiDragPage,
    sidebar: &'static str,
    folded: Option<ListGroupKind>,
    room: UiDragRoom,
}

impl UiDragCases {
    /// No drags yet, on Arrange with the sidebar's patterns.
    fn new() -> UiDragCases {
        let page = UiDragPage::At(PageAddress::Arrange);
        UiDragCases {
            cases: Vec::new(),
            page,
            sidebar: PageName::PATTERNS,
            folded: None,
            room: UiDragRoom::AnyWindow,
        }
    }

    fn add(&mut self, name: &str, (from, onto): (DragPlace, DragPlace), end: UiDragEnd) {
        self.cases.push(UiDragCase {
            name: name.to_string(),
            page: self.page.clone(),
            sidebar: self.sidebar,
            folded: self.folded.clone(),
            from,
            onto,
            end,
            room: self.room,
            downs: None,
        });
    }

    /// A drag from a place of the page to another that lands there.
    fn lands(&mut self, name: &str, from: &Focus, onto: &Focus) {
        self.add(name, (on_page(from), on_page(onto)), UiDragEnd::Lands);
    }

    /// A row of a page's list dragged down it onto another place of the page, by how many places.
    fn row_lands(&mut self, name: &str, (from, onto): (&Focus, &Focus), downs: usize) {
        self.lands(name, from, onto);
        if let Some(case) = self.cases.last_mut() {
            case.downs = Some(downs);
        }
    }

    /// A row of the sidebar's list dragged onto a place of the page, landing there.
    fn item_lands(&mut self, name: &str, item: &str, onto: &Focus) {
        self.add(name, (in_sidebar(item), on_page(onto)), UiDragEnd::Lands);
    }

    /// A row of the sidebar's list dragged onto a field of the page, which it chooses.
    fn item_is_chosen(&mut self, name: &str, item: &str, onto: &Focus) {
        self.add(name, (in_sidebar(item), on_page(onto)), UiDragEnd::Chooses);
    }

    /// A row of the sidebar's list dragged onto a place of the page that refuses it.
    fn item_is_refused(&mut self, name: &str, item: &str, onto: &Focus) {
        self.add(name, (in_sidebar(item), on_page(onto)), UiDragEnd::ChangesNothing);
    }
}

fn on_page(place: &Focus) -> DragPlace {
    DragPlace::Page(place.clone())
}

fn in_sidebar(item: &str) -> DragPlace {
    DragPlace::Sidebar(row(item))
}

fn row(name: &str) -> Focus {
    Focus::Row(ListRowId::new(name))
}

/// A cell of Arrange, by its track's and its scene's names.
#[expect(clippy::expect_used, reason = "the drags' set has the cell")]
fn cell(reader: &UiDescriptionReader, track: &str, scene: &str) -> Focus {
    reader.cell(track, scene).expect(SHOWN)
}

#[expect(clippy::expect_used, reason = "the drags' set has the track")]
fn track(reader: &UiDescriptionReader, name: &str) -> Focus {
    reader.track_header(name).expect(SHOWN)
}

#[expect(clippy::expect_used, reason = "the drags' set has the scene")]
fn scene(reader: &UiDescriptionReader, name: &str) -> Focus {
    reader.scene_header(name).expect(SHOWN)
}

/// The page of a cell's clip, whose first tab lists its patterns.
fn clip_page(reader: &UiDescriptionReader, track: &str, scene: &str) -> PageAddress {
    match cell(reader, track, scene) {
        Focus::Clip { track, scene } => PageAddress::Clip { track, scene },
        _ => PageAddress::Arrange,
    }
}

/// The patterns the clip's page shown lists, in order.
fn played(window: &UiWindow) -> Vec<String> {
    let list = details(window).and_then(|page| page.list().cloned());
    let rows = list.map(|list| list.rows).unwrap_or_default();
    rows.iter().filter(|row| !row.is_new_item).map(|row| row.name().to_string()).collect()
}

/// The patterns of its track's kind that the clip whose page is shown does not play, by name.
fn unplayed(window: &UiWindow) -> Vec<String> {
    let &PageAddress::Clip { track, .. } = window.page_address() else { return Vec::new() };
    let played = played(window);
    let of_its_kind = patterns_for_track(window.session.document.scope(), track);
    of_its_kind.into_iter().filter(|name| !played.contains(name)).collect()
}

/// Where an effect's slot is dragged by on the page, by its number from 1: its tile, or the FX field at its head where
/// the page has no tiles.
#[expect(clippy::expect_used, reason = "the page shows four slots")]
fn slot(window: &UiWindow, number: usize) -> Focus {
    let places = window.describe_page().places();
    let is_slot = |(_, place): &(UiTargetId, Focus)| {
        *place == Focus::Tab(part_tabs::FX.at(number - 1))
            || place.effect_block_head_of().is_some_and(|(_, shown)| shown == number)
    };
    places.into_iter().find(is_slot).map(|(_, place)| place).expect(SHOWN)
}

/// The FX field at the head of the effect's slot the page shows of a number from 1.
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
    if let Some(tile) = target(window, &DragPlace::Page(slot(window, number))) {
        click_on(window, tile, UiClickCount::Single);
    }
    if subwindow_list(&window.subwindow()).is_none() {
        let field = slot_field(window, number);
        click_on(window, field, UiClickCount::Single);
    }
    let picker = window.subwindow();
    let rows = subwindow_list(&picker).map(|list| list.rows.clone()).unwrap_or_default();
    let chosen = rows.into_iter().find(|row| row.name() == effect);
    assert!(chosen.is_some(), "the picker offers {effect}");
    if let Some(row) = chosen {
        click_on(window, row.target, UiClickCount::Single);
    }
}

/// A reader on Arrange of the drags' set: the tests' set with a generator of every kind, a scale and a scene of empty
/// cells added, a pattern taken out of its group, and a melodic clip and one of the kit that play several patterns; the
/// name of that scene and of that scale.
fn prepared() -> (UiDescriptionReader, String, String) {
    let mut reader = UiDescriptionReader::of(window_with_every_generator());
    assert!(reader.click_place(&Focus::AddScene, UiClickCount::Single));
    let empty = reader.scene_names().last().cloned().unwrap_or_default();
    assert!(reader.click_mode(PageName::SCALES));
    let shown = reader.sidebar_rows();
    assert!(shown.first().is_some_and(|first| reader.click(first, UiClickCount::Single)));
    reader.press(ADD_KEY);
    let scales = reader.sidebar_rows();
    let scale = scales.into_iter().find(|name| !shown.contains(name)).unwrap_or_default();
    assert!(reader.click_mode(PageName::PATTERNS));
    for track in [TEST_TRACK, KIT_TRACK] {
        go_to_arrange(&mut reader);
        assert!(reader.click_cell(track, NEXT_SCENE, UiClickCount::Double));
        for other in unplayed(reader.window()).iter().take(PATTERNS_PLAYED - 1) {
            assert!(reader.drag_onto(other, &Focus::NewItem));
        }
    }
    let ungrouped = DragPlace::Sidebar(row(UNGROUPED));
    let mut window = reader.into_window();
    assert!(target(&window, &ungrouped).is_some(), "the sidebar lists {UNGROUPED}");
    let changed = window.session.document.change_whole_set(|scope, _| {
        scope.setlist.put_in_group(&[UNGROUPED.to_string()], None);
        Ok::<(), ()>(())
    });
    assert!(changed.is_ok(), "{UNGROUPED} is taken out of its group");
    window.session.document.record_edit();
    act(&mut window, Command::BackToArrange);
    (UiDescriptionReader::of(window), empty, scale)
}

fn go_to_arrange(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::BackToArrange }));
}

/// The drags of Arrange's own things: a scene, a track and a clip, and of a pattern of the sidebar.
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
    add_pattern_cases(cases, reader, empty);
}

/// The drags of a pattern of the sidebar onto Arrange: onto a clip, an empty cell, the cell of the column that adds a
/// melodic track, and the row that adds a scene, under a track and under that column; and onto the column that adds a
/// track of drums, which refuses it.
fn add_pattern_cases(cases: &mut UiDragCases, reader: &UiDescriptionReader, empty: &str) {
    let patterns = reader.window().session.document.setlist().patterns_in(Some(OTHER_GROUP));
    let pattern = patterns.first().cloned().unwrap_or_default();
    let clip = cell(reader, TEST_TRACK, TEST_SCENE);
    let Focus::Clip { track, scene } = clip else { return };
    let new_melodic = Focus::AddTrack { is_drums: false, scene: Some(scene) };
    let new_drums = Focus::AddTrack { is_drums: true, scene: Some(scene) };
    for (name, onto) in [
        ("a pattern onto an empty cell", cell(reader, TEST_TRACK, empty)),
        ("a pattern onto a clip", clip),
        ("a pattern onto the column that adds a track", new_melodic),
        (
            "a pattern onto the row that adds a scene",
            Focus::NewSceneCell(DropTrack::Existing(track)),
        ),
        (
            "a pattern onto the row and the column that add",
            Focus::NewSceneCell(DropTrack::New { is_drums: false }),
        ),
    ] {
        cases.item_lands(name, &pattern, &onto);
    }
    let name = "a pattern onto the drums' column";
    cases.item_is_refused(name, &pattern, &new_drums);
}

/// The drags of a scale and of a groove of the sidebar onto Arrange: each onto what has a setting of its kind, and onto
/// what has none, which refuses it.
fn add_named_item_cases(cases: &mut UiDragCases, reader: &UiDescriptionReader, scale: &str) {
    let clip = cell(reader, TEST_TRACK, TEST_SCENE);
    let (first, melodic) = (scene(reader, TEST_SCENE), track(reader, TEST_TRACK));
    cases.sidebar = PageName::SCALES;
    for (name, onto) in [
        ("a scale onto a clip", &clip),
        ("a scale onto a scene", &first),
        ("a scale onto the corner", &Focus::Corner),
    ] {
        cases.item_lands(name, scale, onto);
    }
    let onto_a_track = "a scale onto a track";
    cases.item_is_refused(onto_a_track, scale, &melodic);
    cases.sidebar = PageName::GROOVES;
    for (name, onto) in [
        ("a groove onto a scene", &first),
        ("a groove onto a track", &melodic),
        ("a groove onto the corner", &Focus::Corner),
    ] {
        cases.item_lands(name, GROOVE, onto);
    }
    let onto_a_clip = "a groove onto a clip";
    cases.item_is_refused(onto_a_clip, GROOVE, &clip);
    cases.sidebar = PageName::PATTERNS;
}

/// The drags on a clip's list of patterns: a pattern of the sidebar put in first, between two and last, and a row moved
/// down, up and last.
fn add_clip_cases(cases: &mut UiDragCases, window: &mut UiWindow, clip: &PageAddress, kind: &str) {
    cases.page = UiDragPage::At(clip.clone());
    cases.page.open(window);
    let rows = played(window);
    let [first, second, .., last] = rows.as_slice() else { return };
    let another = unplayed(window).first().cloned().unwrap_or_default();
    for (name, onto) in [
        ("a pattern before the first of a clip", row(first)),
        ("a pattern between two of a clip", row(second)),
        ("a pattern after the last of a clip", Focus::NewItem),
    ] {
        cases.item_lands(&of_kind(name, kind), &another, &onto);
    }
    for (name, onto, downs) in [
        ("a pattern down a clip's list", row(second), 1),
        ("a pattern to the end of a clip's list", Focus::NewItem, rows.len() - 1),
    ] {
        cases.row_lands(&of_kind(name, kind), (&row(first), &onto), downs);
    }
    let up = "a pattern up a clip's list";
    cases.lands(&of_kind(up, kind), &row(last), &row(first));
}

/// A drag's name with the kind of thing it is made on.
fn of_kind(name: &str, kind: &str) -> String {
    [name, kind].join(NAME_JOIN)
}

/// The drags of a pattern of the sidebar onto the fields over a melodic pattern's Roll: onto Compare with, which chooses
/// it, a kit's onto Compare with and one onto Chords from, which take none.
fn add_roll_cases(cases: &mut UiDragCases) {
    let name = TUNE.to_string();
    cases.page = UiDragPage::At(PageAddress::Item { mode: SidebarMode::Patterns, name });
    let field = |source| Focus::Field(FieldId::RollSource(source));
    let (compared, chords) = (field(RollSource::CompareWith), field(RollSource::ChordsFrom));
    let [melodic, kit, onto_chords] =
        ["a pattern onto Compare with", "a kit's onto Compare with", "a pattern onto Chords from"];
    cases.room = UiDragRoom::WideWindow;
    cases.item_is_chosen(melodic, UNGROUPED, &compared);
    cases.item_is_refused(kit, KIT_PATTERN, &compared);
    cases.item_is_refused(onto_chords, UNGROUPED, &chords);
    cases.room = UiDragRoom::AnyWindow;
}

/// The drags in the sidebar's list of patterns: a pattern onto the heading of another group, open and folded, among its
/// patterns, and onto the heading of the patterns in no group.
fn add_group_cases(cases: &mut UiDragCases, window: &UiWindow) {
    let setlist = window.session.document.setlist();
    let first_of = |group| setlist.patterns_in(Some(group)).first().cloned().unwrap_or_default();
    let (moved, among) = (first_of(OWN_GROUP), first_of(OTHER_GROUP));
    let joined = ListGroupKind::Named(OTHER_GROUP.to_string());
    let onto = |group: &ListGroupKind| DragPlace::Sidebar(Focus::Group(group.clone()));
    cases.page = UiDragPage::At(PageAddress::Arrange);
    for (name, onto) in [
        ("a pattern onto a group", onto(&joined)),
        ("a pattern among a group's", in_sidebar(&among)),
        ("a pattern out of its group", onto(&ListGroupKind::Ungrouped)),
    ] {
        cases.add(name, (in_sidebar(&moved), onto), UiDragEnd::Lands);
    }
    cases.folded = Some(joined.clone());
    let name = "a pattern onto a folded group";
    cases.add(name, (in_sidebar(&moved), onto(&joined)), UiDragEnd::Lands);
    cases.folded = None;
}

/// The drags of an effect's slot of an instrument or of a mixer: onto the slot of another effect and onto an empty one,
/// where the window shows both.
fn add_slot_cases(cases: &mut UiDragCases, window: &mut UiWindow, page: UiDragPage, kind: &str) {
    page.open(window);
    cases.page = page;
    for (number, effect) in SLOTS {
        choose_effect(window, number, effect);
    }
    let first = slot(window, FIRST_SLOT);
    cases.room = UiDragRoom::WideWindow;
    for (name, number) in
        [("an effect onto another", OTHER_SLOT), ("an effect onto an empty slot", EMPTY_SLOT)]
    {
        cases.lands(&of_kind(name, kind), &first, &slot(window, number));
    }
    cases.room = UiDragRoom::AnyWindow;
}

/// The drags of a section of the song wizard's Form tab: down, up and onto the row that adds one.
fn add_section_cases(cases: &mut UiDragCases, window: &mut UiWindow) {
    cases.page = UiDragPage::SongWizard(MSG_WIZARD_FORM_TAB);
    cases.page.open(window);
    let items: Vec<Focus> = listed_items(window).into_iter().map(|(_, place)| place).collect();
    act(window, Command::BackToArrange);
    // The first is the song's own, which does not move.
    let Some((_, sections)) = items.split_first() else { return };
    let [first, second, .., last] = sections else { return };
    for (name, onto, downs) in [
        ("a section down the song", second, 1),
        ("a section to the end of the song", &Focus::Field(FieldId::NewItem), sections.len() - 1),
    ] {
        cases.row_lands(name, (first, onto), downs);
    }
    let up = "a section up the song";
    cases.lands(up, last, first);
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
    add_roll_cases(&mut cases);
    add_group_cases(&mut cases, &window);
    for (page, kind) in slot_pages(&window) {
        add_slot_cases(&mut cases, &mut window, page, kind);
    }
    add_section_cases(&mut cases, &mut window);
    // A window of its own on that set, which has shown nothing yet, its boot to come.
    (UiWindow::new(SetSession::new(window.session.document)), cases.cases)
}

/// The first instrument's page and the first mixer's, each with whose effects it shows.
fn slot_pages(window: &UiWindow) -> Vec<(UiDragPage, &'static str)> {
    let addresses = live_addresses(&window.session.document);
    let first = |is_of_kind: fn(&PageAddress) -> bool| {
        addresses.iter().find(|address| is_of_kind(address)).cloned()
    };
    let instrument =
        first(|address| matches!(address, PageAddress::Track { half: TrackHalf::Instrument, .. }));
    let mixer =
        first(|address| matches!(address, PageAddress::Item { mode: SidebarMode::Mixers, .. }));
    let pages = [(instrument, INSTRUMENT), (mixer, MIXER)];
    let page = |(address, kind): (Option<PageAddress>, &'static str)| {
        Some((UiDragPage::At(address?), kind))
    };
    pages.into_iter().filter_map(page).collect()
}
