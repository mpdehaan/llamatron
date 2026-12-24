// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drag under way as the page draws it: the block on the pointer, the place it came from and where it would land.

use llamatron_core::editing::icon::Icon;
use llamatron_session::dragging::LandingKind;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// A drag under way: the block on the pointer, by how it looks, the dragged thing's icon where it has one and its name as
/// its place showed it; the target of the place it came from, drawn dashed and dim, none where that place is not shown;
/// and where it would land, none where it cannot, the pointer then saying it cannot.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDragDescription {
    pub look: UiDragLook,
    pub icon: Option<Icon>,
    pub name: String,
    pub from: Option<UiTargetId>,
    pub landing: Option<UiLanding>,
}

/// How the block on the pointer looks: as the box of Arrange it came from, that box's size; as a clip on Arrange, a
/// clip's size, with the picture of a pattern by its name where it is one; as a box of its icon and name, the size of the
/// row it came from; for a whole box of settings, as its name alone, one row high, so that the outline of the box it
/// would swap with is seen around it; or, for an item of the sidebar's over a field it would land on, as its icon and
/// name, one row high, its upper left corner at the pointer, so that the field's outline is seen however long the name.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum UiDragLook {
    AsItsBox,
    AsAClip { picture: Option<String> },
    Named,
    NamedBox,
    NameAtCorner,
}

/// Where a drag would land: the target of the place, and how: a heavy bar before it or after it for a move, a heavy
/// outline on it for a drop.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLanding {
    pub target: UiTargetId,
    pub kind: LandingKind,
}
