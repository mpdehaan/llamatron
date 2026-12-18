// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drag of a thing onto Arrange: what it carries, where it would land, how, and whether it can land there; put back
//! by ESC, or dropped there as one undo step.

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
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::clip_patterns::DROP_PATTERN;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::navigation::focus::Focus;
use crate::navigation::page_address::PageAddress;
use crate::navigation::KeyRegion;
use crate::set_session::SetSession;

/// What a drag carries: a scene or a track of Arrange, by its header, or an item of the sidebar's list, by its mode and
/// name.
#[derive(Clone, Debug, PartialEq)]
pub enum Carried {
    Scene(SceneId),
    Track(TrackId),
    Item { mode: SidebarMode, name: String },
}

/// How a drag would land on a place: a move, between the scene or the track there and the one before it or after it;
/// or a drop onto the place.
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
    /// A drag begins, carrying a thing, over no place yet.
    pub fn start_drag(&mut self, carried: Carried) {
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

    /// Where a thing carried over a place of Arrange would land: a scene between scenes, by a scene's header or a cell
    /// of its row, and a track between tracks, by a track's header or a cell of its column; an item of the sidebar's
    /// list onto the place. None off Arrange, and for a scene or a track over a place of no scene or track.
    fn landing(&self, carried: &Carried, over: Focus) -> Option<Landing> {
        if self.navigation.trail().top().address != PageAddress::Arrange {
            return None;
        }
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
        })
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
