// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drag of a thing onto Arrange, a clip's Patterns, a new song's sections, a group of the sidebar's patterns, a field
//! over a piano roll or another effect block of its sound: what is dragged, where it would land, how, and whether it can
//! land there; put back by ESC, or dropped there as one undo step, or as a choice of the field's.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::addresses::addressed::{SettingRows as _, SharedRows};
use llamatron_model::addresses::effect_moves::{self, MOVE_EFFECT_BLOCK};
use llamatron_model::addresses::listed_item::{ListedItem, MOVE};
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::addresses::{ClipRef, SceneRef, SongRef, TrackRef};
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome};
use llamatron_model::commands::pending_items::PendingItem;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::setlist::pattern_groups::{joining_answer, PUT_IN_GROUP};
use llamatron_model::objects::song::clip_patterns::{
    DROP_PATTERN, INSERT_CLIP_PATTERN, MOVE_CLIP_PATTERN,
};
use llamatron_model::objects::song::clipboard::{ArrangePlace, MOVE_CLIP};
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::page_tab::{PageListKind, TabItemId};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::page_address::PageAddress;
use crate::navigation::KeyRegion;
use crate::pattern_page::roll_behind::{RollSource, RollSourceChoice};
use crate::set_session::SetSession;

/// What is dragged: a scene or a track of Arrange, by its header, a clip of Arrange, by its cell, an item of the
/// sidebar's list, by its mode and name, a row of a clip's Patterns, by its identity, an item of a pending object's
/// list, by its id, or an effect block of an instrument or a mixer, by its owner, its number from 1 and the place of the
/// page it was pressed at.
#[derive(Clone, Debug, PartialEq)]
pub enum Carried {
    Scene(SceneId),
    Track(TrackId),
    Clip { track: TrackId, scene: SceneId },
    Item { mode: SidebarMode, name: String },
    Row(ListRowId),
    TabItem(TabItemId),
    EffectBlock { owner: SoundOwner, number: usize, from: Focus },
}

/// How a drag would land on a place: a move or an insertion, between the scene, the track or the row there and the one
/// before it or after it; or a drop onto the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum LandingKind {
    Before,
    After,
    Onto,
}

/// A place a drag can be over or land on: a place of the page, or a row or a group's heading of the sidebar's list.
#[derive(Clone, Debug, PartialEq)]
pub enum DragPlace {
    Page(Focus),
    Sidebar(Focus),
}

/// Where a drag would land: the place, how, what letting it go there does, refused where it cannot land there, and
/// whether it can, the refusal shown only once it is let go there.
pub struct Landing {
    place: DragPlace,
    kind: LandingKind,
    drop: DropAction,
    can_land: bool,
}

impl Landing {
    /// The place the drag would land on.
    pub fn place(&self) -> &DragPlace {
        &self.place
    }

    /// How the drag would land there.
    pub fn kind(&self) -> LandingKind {
        self.kind
    }

    /// Whether the drag can land there.
    pub fn can_land(&self) -> bool {
        self.can_land
    }
}

/// A drag under way: what it carries, the place it is over, and where it would land, none while it is over no place it
/// can land on.
pub struct Drag {
    carried: Carried,
    over: Option<DragPlace>,
    landing: Option<Landing>,
}

impl Drag {
    /// What the drag carries.
    pub fn carried(&self) -> &Carried {
        &self.carried
    }

    /// Where the drag would land, none while it is over no place it can land on.
    pub fn landing(&self) -> Option<&Landing> {
        self.landing.as_ref()
    }
}

/// What letting a drag go on a place does: an edit of the set, or its refusal; or a choice made in a field over a piano
/// roll, which is no edit.
enum DropAction {
    Edit(Result<Box<DropEdit>, Refused>),
    Choose(RollSource, RollSourceChoice),
}

/// What letting a drag go on a place changes: an operation of the model asked of a request, or the setting of what the
/// place stands for that names an item of the carried item's kind, set to it.
enum DropEdit {
    Operation(&'static Operation, Request),
    Setting { rows: SharedRows, setting: SettingId, name: String },
}

impl DropEdit {
    /// The change made, refused where the set refuses it.
    fn apply(
        &self,
        scope: &mut EditScope<'_>,
        random: &mut MersenneTwister,
    ) -> Result<Outcome, Refused> {
        match self {
            DropEdit::Operation(operation, request) => operation.apply(scope, request, random),
            DropEdit::Setting { rows, setting, name } => {
                rows.edit(scope, *setting, FieldEdit::Choose(Some(name)))?;
                Ok(Outcome::default())
            }
        }
    }
}

impl SetSession {
    /// A drag of a thing begins, over no place yet; a cell of Arrange only where it has a clip; a row of a page's list
    /// only where the page shows a clip's Patterns, and an item of a tab only where it is of a pending object's list,
    /// whose rows move; an effect block only where it contains an effect.
    pub fn start_drag(&mut self, carried: Carried) {
        let can_carry = match &carried {
            &Carried::Clip { track, scene } => self.has_clip(track, scene),
            Carried::Row(_) => self.shown_clip_list().is_some(),
            Carried::TabItem(id) => self.movable_item(id).is_some(),
            Carried::EffectBlock { owner, number, .. } => {
                effect_moves::is_movable(self.document.scope(), owner, *number)
            }
            Carried::Scene(_) | Carried::Track(_) | Carried::Item { .. } => true,
        };
        if !can_carry {
            return;
        }
        self.drag = Some(Drag { carried, over: None, landing: None });
    }

    /// The drag under way, none where nothing is dragged.
    pub fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    /// Whether a drag is under way.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The drag under way over a place of the page or the sidebar's list, or over none: where it would land there,
    /// worked out again only where the place is another than before.
    pub fn drag_over(&mut self, over: Option<DragPlace>) {
        let Some(drag) = self.drag.as_ref() else { return };
        if drag.over == over {
            return;
        }
        let landing = over.clone().and_then(|over| self.landing(&drag.carried, over));
        if let Some(drag) = self.drag.as_mut() {
            drag.over = over;
            drag.landing = landing;
        }
    }

    /// The drag put back, where it began, nothing changed.
    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    /// The drag let go where it would land: the cursor there, the keys there, and the carried thing dropped as one undo
    /// step, a refusal shown, saying why; what the change asks of the window next, none where nothing was dropped or it
    /// was refused. In the sidebar's list the cursor then goes to the carried item's row where the list shows it, the
    /// list showing what it showed.
    pub fn drop_dragged(&mut self) -> Option<Outcome> {
        let Drag { carried, landing, .. } = self.drag.take()?;
        let landing = landing?;
        self.put_cursor_on(&landing.place);
        let was_live = self.live_pages();
        let edit = match landing.drop {
            DropAction::Edit(edit) => edit,
            DropAction::Choose(source, choice) => {
                self.choose_roll_source(source, choice);
                return None;
            }
        };
        let result = edit.and_then(|edit| self.edit(|scope, random| edit.apply(scope, random)));
        let mut outcome = self.apply_result(result, &was_live)?;
        if let (DragPlace::Sidebar(_), Carried::Item { name, .. }) = (&landing.place, carried) {
            outcome.focus_after = Some(FocusAfter::SidebarRow(name));
        }
        Some(outcome)
    }

    /// The cursor of the page or of the sidebar's list put on a place a drag lands on, a tab then shown, the keys given
    /// there.
    fn put_cursor_on(&mut self, place: &DragPlace) {
        match place {
            DragPlace::Page(place) => {
                let visit = self.navigation.trail_mut().top_mut();
                visit.cursor = Some(place.cursor_place());
                if let Focus::Tab(name) = place {
                    visit.show_tab(Some(*name));
                }
                self.navigation.give_keys(KeyRegion::Page);
            }
            DragPlace::Sidebar(place) => {
                self.navigation.sidebar_mut().cursor = Some(place.clone());
                self.navigation.give_keys(KeyRegion::List);
            }
        }
    }

    /// Where a thing dragged over a place would land: on Arrange, on a clip's Patterns, among a pending object's items,
    /// on a field over a piano roll, or on a group of the sidebar's patterns; none elsewhere.
    fn landing(&self, carried: &Carried, over: DragPlace) -> Option<Landing> {
        if let (Carried::EffectBlock { owner, number, .. }, DragPlace::Page(over)) =
            (carried, &over)
        {
            return self.effect_block_landing(owner, *number, over);
        }
        match (over, &self.navigation.trail().top().address) {
            (DragPlace::Sidebar(over), _) => self.group_landing(carried, &over),
            (DragPlace::Page(over), PageAddress::Arrange) => self.arrange_landing(carried, over),
            (DragPlace::Page(over), PageAddress::Pending(_)) => self.item_landing(carried, &over),
            (DragPlace::Page(Focus::Field(FieldId::RollSource(source))), _) => {
                self.roll_source_landing(carried, source)
            }
            (DragPlace::Page(over), _) => self.clip_list_landing(carried, over),
        }
    }

    /// Where a pattern of the sidebar's list carried over the list would land: onto the heading of the group it would
    /// join, by the heading or a row of a pattern of the group. None where it stands in that group already, over any
    /// other row, and for anything else carried.
    fn group_landing(&self, carried: &Carried, over: &Focus) -> Option<Landing> {
        let Carried::Item { mode: SidebarMode::Patterns, name } = carried else { return None };
        let setlist = self.document.setlist();
        let group = match over {
            Focus::Group(group) => group.clone(),
            Focus::Row(row) => setlist.pattern_group(row.name())?,
            _ => return None,
        };
        let answer = joining_answer(setlist, name, &group)?;
        let item = ListedItem::Named { section: SetSectionWords::PATTERNS, name: name.clone() };
        let is_playing = self.playback.transport().is_playing();
        let target = Target::Listed { item, is_playing };
        let edit = DropEdit::Operation(&PUT_IN_GROUP, Request { target, answers: vec![answer] });
        let place = DragPlace::Sidebar(Focus::Group(group));
        Some(self.checked_landing(place, LandingKind::Onto, Ok(edit)))
    }

    /// Where an effect block dragged over a place of another block of the same sound would land: onto that block's tile
    /// where the place is its tile, else its FX field, the two swapping places. None over the block it came from, and
    /// over any other place.
    fn effect_block_landing(
        &self,
        owner: &SoundOwner,
        number: usize,
        over: &Focus,
    ) -> Option<Landing> {
        let on_tile = self.page().effect_block_from(self.document.scope(), over);
        let within = || over.effect_block().map(|(owner, number)| (owner.clone(), number));
        let (onto_owner, onto) = on_tile.or_else(within)?;
        if onto_owner != *owner || onto == number {
            return None;
        }
        let target = Target::EffectBlock { owner: owner.clone(), number };
        let answers = vec![Answer::Number(i64::try_from(onto).ok()?)];
        let edit = DropEdit::Operation(&MOVE_EFFECT_BLOCK, Request { target, answers });
        let place = match over {
            Focus::Tab(_) => over.clone(),
            _ => Focus::effect_block_head(onto_owner, onto),
        };
        Some(self.checked_landing(DragPlace::Page(place), LandingKind::Onto, Ok(edit)))
    }

    /// Where a thing dragged over a place of Arrange would land: a scene between scenes, by a scene's header or a cell
    /// of its row, and a track between tracks, by a track's header or a cell of its column; a clip onto an empty cell; an
    /// item of the sidebar's list onto the place. None for a scene or a track over a place of no scene or track, a clip
    /// over any other place, and a row of a list.
    fn arrange_landing(&self, carried: &Carried, over: Focus) -> Option<Landing> {
        Some(match carried {
            &Carried::Scene(id) => {
                let scene = over.row_scene()?;
                let onto = ListedItem::Scene(scene);
                self.move_landing(ListedItem::Scene(id), onto, Focus::SceneHeader(scene))
            }
            &Carried::Track(id) => {
                let track = over.column_track()?;
                let onto = ListedItem::Track(track);
                let place = Focus::TrackHeader { track, half: TrackHalf::Track };
                self.move_landing(ListedItem::Track(id), onto, place)
            }
            &Carried::Clip { track, scene } => {
                self.clip_landing(ArrangePlace::Cell { scene, track }, over)?
            }
            Carried::Item { mode, name } => {
                let edit = self.item_drop(*mode, name, &over);
                self.checked_landing(DragPlace::Page(over), LandingKind::Onto, edit)
            }
            Carried::Row(_) | Carried::TabItem(_) | Carried::EffectBlock { .. } => return None,
        })
    }

    /// Whether a cell of Arrange has a clip.
    fn has_clip(&self, track: TrackId, scene: SceneId) -> bool {
        self.document.song().clip_scene(scene, track).is_some()
    }

    /// Where the clip of a cell dragged over a place of Arrange would land: onto an empty cell. None over a cell that has
    /// a clip, its own among them, and over any other place.
    fn clip_landing(&self, from: ArrangePlace, over: Focus) -> Option<Landing> {
        let Focus::Clip { track, scene } = over else { return None };
        if self.has_clip(track, scene) {
            return None;
        }
        let onto = ArrangePlace::Cell { scene, track };
        let request = Request::new(Target::MovingClip { from, onto });
        let edit = DropEdit::Operation(&MOVE_CLIP, request);
        Some(self.checked_landing(DragPlace::Page(over), LandingKind::Onto, Ok(edit)))
    }

    /// An item of a list of the page's pending object, by its id; none where the tab shown lists no such item.
    fn movable_item(&self, id: &TabItemId) -> Option<PendingItem> {
        let items = self.page().movable_items(self.document.scope());
        items.into_iter().find(|item| item.item == *id)
    }

    /// Where an item of a pending object's list dragged over another of it would land: at its place, after it where it
    /// moves down, else before it; over the row that adds one, at the last one's place. None over any other place, and
    /// for anything else dragged.
    fn item_landing(&self, carried: &Carried, over: &Focus) -> Option<Landing> {
        let Carried::TabItem(id) = carried else { return None };
        let last = || self.page().movable_items(self.document.scope()).pop();
        let onto = match over {
            Focus::Field(FieldId::Item(onto)) => self.movable_item(onto),
            Focus::Field(FieldId::NewItem) => last(),
            _ => None,
        }?;
        let place = Focus::Field(FieldId::Item(onto.item.clone()));
        let (item, onto) = (self.movable_item(id)?, ListedItem::Pending(onto));
        Some(self.move_landing(ListedItem::Pending(item), onto, place))
    }

    /// The patterns of the clip whose list the page on top shows, in their order, with the clip's cell; none on any other
    /// page or tab.
    pub(crate) fn listed_patterns(&self) -> Option<(ArrangePlace, Vec<String>)> {
        let cell = self.shown_clip_list()?;
        let ArrangePlace::Cell { scene, track } = cell else { return None };
        let song = self.document.song();
        let names = ClipRef { scene: song.scene_index(scene)?, track }.patterns(song)?;
        Some((cell, names))
    }

    /// Where a thing carried over a row of a clip's Patterns would land, the row that adds one standing for the place
    /// after the last: a pattern of the sidebar's list put in at the row's place, before it; a row of the list moved
    /// to the row's place, after it where it moves down, else before it. None off a clip's Patterns, over a row the
    /// list no longer shows, and for anything else carried.
    fn clip_list_landing(&self, carried: &Carried, over: Focus) -> Option<Landing> {
        let (cell, names) = self.listed_patterns()?;
        let at = match &over {
            Focus::Row(row) => Some(row.index(names.iter().map(String::as_str))?),
            Focus::NewItem => None,
            _ => return None,
        };
        let is_playing = self.playback.transport().is_playing();
        let list = Box::new(Target::Arranged { place: cell, is_playing });
        let (edit, kind) = clip_list_edit(carried, list, &names, at)?;
        Some(self.checked_landing(DragPlace::Page(over), kind, Ok(edit)))
    }

    /// Where a pattern of the sidebar's list dragged over a field over a piano roll would land: onto the field, where its
    /// list has the pattern. None for anything else dragged.
    fn roll_source_landing(&self, carried: &Carried, source: RollSource) -> Option<Landing> {
        let Carried::Item { mode: SidebarMode::Patterns, name } = carried else { return None };
        let choice = RollSourceChoice::Pattern(name.clone());
        self.roll_source_choices(source).contains(&choice).then(|| Landing {
            place: DragPlace::Page(Focus::Field(FieldId::RollSource(source))),
            kind: LandingKind::Onto,
            drop: DropAction::Choose(source, choice),
            can_land: true,
        })
    }

    /// The cell of the clip whose list of patterns the page on top shows; none on any other page or tab.
    fn shown_clip_list(&self) -> Option<ArrangePlace> {
        let visit = self.navigation.trail().top();
        let PageAddress::Clip { track, scene } = visit.address else { return None };
        let is_shown = visit.shown_list(self.document.scope()) == Some(PageListKind::ClipPatterns);
        is_shown.then_some(ArrangePlace::Cell { scene, track })
    }

    /// A scene, a track or an item of a pending object's list landing on another of its kind, taking its place: before
    /// it or after it, as the move puts it.
    fn move_landing(&self, item: ListedItem, onto: ListedItem, place: Focus) -> Landing {
        let kind = if item.lands_after(self.document.song(), &onto) {
            LandingKind::After
        } else {
            LandingKind::Before
        };
        let request = Request::new(Target::Moving { item, onto });
        self.checked_landing(DragPlace::Page(place), kind, Ok(DropEdit::Operation(&MOVE, request)))
    }

    /// A landing whose edit is tried on a copy of the set, so that it can land where the set takes the edit.
    fn checked_landing(
        &self,
        place: DragPlace,
        kind: LandingKind,
        edit: Result<DropEdit, Refused>,
    ) -> Landing {
        let can_land = edit.as_ref().is_ok_and(|edit| {
            self.document.check_change(|scope, random| edit.apply(scope, random)).is_ok()
        });
        Landing { place, kind, drop: DropAction::Edit(edit.map(Box::new)), can_land }
    }

    /// What dropping an item of the sidebar's list on a place of Arrange changes: a pattern played where the place
    /// stands, in a cell, a `+` cell or a cell of the row that adds a scene; any other item set as the setting of its
    /// kind of what the place stands for; refused where the place names nothing of its kind.
    fn item_drop(&self, mode: SidebarMode, name: &str, place: &Focus) -> Result<DropEdit, Refused> {
        if let (SidebarMode::Patterns, Some(dropped)) = (mode, place.drop_place()) {
            let answers = vec![Answer::Name(name.to_string())];
            let request = Request { target: Target::Dropped(dropped), answers };
            return Ok(DropEdit::Operation(&DROP_PATTERN, request));
        }
        let section = mode.list().section().unwrap_or_default();
        let naming = self.place_rows(place).and_then(|rows| {
            let setting = rows.setting_naming(self.document.scope(), section)?;
            Some(DropEdit::Setting { rows, setting, name: name.to_string() })
        });
        naming.ok_or_else(|| {
            let what = SetSection::from_word(section).map(SetSection::shown_name);
            let what = what.unwrap_or_default();
            Refused::said(named(MSG_WINDOW_TAKES_NO_ITEM, &[(fill::WHAT, what.into())]))
        })
    }

    /// The rows of the object a place of Arrange stands for: the song's at the corner, a track's at its header, a
    /// scene's at its header and a clip's at a cell holding one; none elsewhere.
    fn place_rows(&self, place: &Focus) -> Option<SharedRows> {
        let song = self.document.song();
        let rows = match place {
            Focus::Corner => SongRef.shared(),
            &Focus::TrackHeader { track: id, .. } => TrackRef { id }.shared(),
            &Focus::SceneHeader(scene) => SceneRef { index: song.scene_index(scene)? }.shared(),
            &Focus::Clip { track, scene } => {
                ClipRef { scene: song.clip_scene(scene, track)?, track }.shared()
            }
            _ => return None,
        };
        Some(rows)
    }
}

/// What letting a thing go on a row of a clip's Patterns changes, by the row's place among the clip's patterns, none
/// for the row that adds one, and how it lands there: a pattern of the sidebar's list put in at the row's place, or
/// after the last, before the row; a row of the list moved to the row's place, after it where it moves down, else
/// before it, or to the last place. None for anything else carried, and for a row the list no longer shows.
fn clip_list_edit(
    carried: &Carried,
    list: Box<Target>,
    names: &[String],
    at: Option<usize>,
) -> Option<(DropEdit, LandingKind)> {
    let (operation, row, answer, kind) = match carried {
        Carried::Item { mode: SidebarMode::Patterns, name } => {
            let row = at.unwrap_or(names.len());
            (&INSERT_CLIP_PATTERN, row, Answer::Name(name.clone()), LandingKind::Before)
        }
        Carried::Row(moved) => {
            let from = moved.index(names.iter().map(String::as_str))?;
            let to = at.unwrap_or(names.len().saturating_sub(1));
            let kind = if at.is_some_and(|at| from < at) {
                LandingKind::After
            } else {
                LandingKind::Before
            };
            (&MOVE_CLIP_PATTERN, from, Answer::Number(i64::try_from(to).ok()?), kind)
        }
        _ => return None,
    };
    let request = Request { target: Target::Row { list, row }, answers: vec![answer] };
    Some((DropEdit::Operation(operation, request), kind))
}
