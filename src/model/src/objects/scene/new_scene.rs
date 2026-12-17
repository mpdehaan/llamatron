// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Insert scene as an operation: a new scene put after a scene or last, under a name no scene of the song has.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::names;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::objects::ids::SceneId;
use crate::objects::naming::new_name;
use crate::objects::scene::NAME;
use crate::objects::song::Song;

/// Insert scene, and Add scene on the row past the scenes: a scene after the scene the cursor's row is, or last, the
/// cursor then on its header.
pub static INSERT_SCENE: Operation =
    Operation::immediate(ActionTitle::INSERT_SCENE, Change::Edit(insert_scene));

/// A new scene, named from the scenes' word unlike every scene's own name, put after the scene the target names, or
/// last where it names none or one the song does not hold; the cursor on its header.
fn insert_scene(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::NewScene { after } = request.target else { return Ok(Outcome::default()) };
    let Some(song) = scope.song() else { return Ok(Outcome::default()) };
    Ok(Outcome::at(FocusAfter::Scene(add_named_scene(song, after))))
}

/// A new scene, named from the scenes' word unlike every scene's own name, put after a scene, or last where it names
/// none or one the song does not hold; its id.
pub(crate) fn add_named_scene(song: &mut Song, after: Option<SceneId>) -> SceneId {
    let taken: Vec<String> = song.scenes().iter().filter_map(|scene| scene.own(&NAME)).collect();
    let name = new_name(names::MSG_NEW_SCENE_WORD, &taken);
    let last = song.scenes().len();
    let place = after.and_then(|scene| song.scene_index(scene)).map_or(last, |at| at + 1);
    song.add_scene(place, &name)
}
