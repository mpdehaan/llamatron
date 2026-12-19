// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drag of a thing onto Arrange or a clip's Patterns: what it carries, where it would land, how, and whether it can
//! land there; put back by ESC, or dropped there as one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::addresses::addressed::{SettingRows as _, SharedRows};
use llamatron_model::addresses::listed_item::{ListedItem, MOVE};
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::{ClipRef, SceneRef, SongRef, TrackRef};
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::constants::tabs;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::clip_patterns::{
    DROP_PATTERN, INSERT_CLIP_PATTERN, MOVE_CLIP_PATTERN,
};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::navigation::focus::Focus;
use crate::navigation::page_address::PageAddress;
use crate::navigation::KeyRegion;
use crate::set_session::SetSession;

/// What a drag carries: a scene or a track of Arrange, by its header, an item of the sidebar's list, by its mode and
/// name, or a row of a clip's Patterns, by its name.
#[derive(Clone, Debug, PartialEq)]
pub enum Carried {
    Scene(SceneId),
    Track(TrackId),
    Item { mode: SidebarMode, name: String },
    Row(String),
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

/// Where a drag would land: the place, how, what letting it go there changes, refused where it cannot land there, and
/// whether it can, the refusal shown only once it is let go there.
pub struct Landing {
    place: Focus,
    kind: LandingKind,
    edit: Result<DropEdit, Refused>,
    can_land: bool,
}

impl Landing {
    /// The place the drag would land on.
    pub fn place(&self) -> &Focus {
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

/// A drag under way: what it carries, and where it would land, none while it is over no place of Arrange.
pub struct Drag {
    carried: Carried,
    landing: Option<Landing>,
}

impl Drag {
    /// What the drag carries.
    pub fn carried(&self) -> &Carried {
        &self.carried
    }

    /// Where the drag would land, none while it is over no place of Arrange.
    pub fn landing(&self) -> Option<&Landing> {
        self.landing.as_ref()
    }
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
    /// A drag begins, carrying a thing, over no place yet; a row of a page's list only where the page shows a clip's
    /// Patterns, the one list whose rows move.
    pub fn start_drag(&mut self, carried: Carried) {
        if matches!(carried, Carried::Row(_)) && self.shown_clip_list().is_none() {
            return;
        }
        self.drag = Some(Drag { carried, landing: None });
    }

    /// The drag under way, none where nothing is dragged.
    pub fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    /// Whether a drag is under way.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The drag under way over a place of the page, or over none: where it would land there, worked out again only
    /// where the place is another than before.
    pub fn drag_over(&mut self, over: Option<Focus>) {
        let Some(drag) = self.drag.as_ref() else { return };
        if drag.landing.as_ref().map(|landing| &landing.place) == over.as_ref() {
            return;
        }
        let landing = over.and_then(|over| self.landing(&drag.carried, over));
        if let Some(drag) = self.drag.as_mut() {
            drag.landing = landing;
        }
    }

    /// The drag put back, where it began, nothing changed.
    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    /// The drag let go where it would land: the cursor there, the keys on the page, and the carried thing dropped as one
    /// undo step, a refusal shown, saying why; what the change asks of the window next, none where nothing was dropped
    /// or it was refused.
    pub fn drop_dragged(&mut self) -> Option<Outcome> {
        let landing = self.drag.take()?.landing?;
        self.navigation.trail_mut().top_mut().cursor = Some(landing.place.cursor_place());
        self.navigation.give_keys(KeyRegion::Page);
        let was_live = self.live_pages();
        let result =
            landing.edit.and_then(|edit| self.edit(|scope, random| edit.apply(scope, random)));
        self.apply_result(result, &was_live)
    }

    /// Where a thing carried over a place of the page on top would land: on Arrange, or on a clip's Patterns; none
    /// elsewhere.
    fn landing(&self, carried: &Carried, over: Focus) -> Option<Landing> {
        match self.navigation.trail().top().address {
            PageAddress::Arrange => self.arrange_landing(carried, over),
            _ => self.clip_list_landing(carried, over),
        }
    }

    /// Where a thing carried over a place of Arrange would land: a scene between scenes, by a scene's header or a cell
    /// of its row, and a track between tracks, by a track's header or a cell of its column; an item of the sidebar's
    /// list onto the place. None for a scene or a track over a place of no scene or track, and for a row of a list.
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
                self.move_landing(ListedItem::Track(id), onto, Focus::TrackHeader(track))
            }
            Carried::Item { mode, name } => {
                let edit = self.item_drop(*mode, name, &over);
                self.checked_landing(over, LandingKind::Onto, edit)
            }
            Carried::Row(_) => return None,
        })
    }

    /// Where a thing carried over a row of a clip's Patterns would land, the row that adds one standing for the place
    /// after the last: a pattern of the sidebar's list put in at the row's place, before it; a row of the list moved
    /// to the row's place, after it where it moves down, else before it. None off a clip's Patterns, over a row the
    /// list no longer shows, and for anything else carried.
    fn clip_list_landing(&self, carried: &Carried, over: Focus) -> Option<Landing> {
        let cell = self.shown_clip_list()?;
        let ArrangePlace::Cell { scene, track } = cell else { return None };
        let song = self.document.song();
        let names = ClipRef { scene: song.scene_index(scene)?, track }.patterns(song)?;
        let at = match &over {
            Focus::Row(name) => Some(names.iter().position(|each| each == name)?),
            Focus::NewItem => None,
            _ => return None,
        };
        let is_playing = self.playback.transport().is_playing();
        let list = Box::new(Target::Arranged { place: cell, is_playing });
        let (edit, kind) = clip_list_edit(carried, list, &names, at)?;
        Some(self.checked_landing(over, kind, Ok(edit)))
    }

    /// The cell of the clip whose Patterns the page on top shows; none on any other page or tab.
    fn shown_clip_list(&self) -> Option<ArrangePlace> {
        let visit = self.navigation.trail().top();
        let PageAddress::Clip { track, scene } = visit.address else { return None };
        let is_shown = visit.shown_tab(self.document.scope()) == Some(tabs::PATTERNS);
        is_shown.then_some(ArrangePlace::Cell { scene, track })
    }

    /// A scene or a track landing on the header of another of its kind, its place, taking its place: before it or
    /// after it, as the move puts it.
    fn move_landing(&self, item: ListedItem, onto: ListedItem, place: Focus) -> Landing {
        let kind = if item.lands_after(self.document.song(), &onto) {
            LandingKind::After
        } else {
            LandingKind::Before
        };
        let request = Request::new(Target::Moving { item, onto });
        self.checked_landing(place, kind, Ok(DropEdit::Operation(&MOVE, request)))
    }

    /// A landing whose edit is tried on a copy of the set, so that it can land where the set takes the edit.
    fn checked_landing(
        &self,
        place: Focus,
        kind: LandingKind,
        edit: Result<DropEdit, Refused>,
    ) -> Landing {
        let can_land = edit.as_ref().is_ok_and(|edit| {
            self.document.check_change(|scope, random| edit.apply(scope, random)).is_ok()
        });
        Landing { place, kind, edit, can_land }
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
            &Focus::TrackHeader(id) => TrackRef { id }.shared(),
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
            let from = names.iter().position(|each| each == moved)?;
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
