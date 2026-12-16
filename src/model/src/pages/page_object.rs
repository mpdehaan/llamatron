// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The object a page shows: a track, a scene or a clip, with the generators it lists and builds in; a generator, a scale
//! or a pattern the set names; one of the current song's draws; or the set itself. Whether the set holds it, and how its
//! rows, its names and the generators it holds itself are found.

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::{DrawRef, GeneratorOwner, PatternRef, ScaleRef, SetRef};
use crate::file::constants::file_format::DRAW_NAMES;
use crate::objects::generators::registry::kind_of;
use crate::objects::pattern::notes::shown_pattern_name;

/// The object a page shows: a track, a scene or a clip; a generator, a scale or a pattern the set names; a draw; or the
/// set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageObject {
    Holder(GeneratorOwner),
    Generator(GeneratorAddress),
    Scale(ScaleRef),
    Draw(DrawRef),
    Pattern(PatternRef),
    Set,
}

impl PageObject {
    /// The generator the set holds by a name; None where it holds none.
    pub fn generator(scope: ReadScope<'_>, name: &str) -> Option<PageObject> {
        let section = kind_of(scope.setlist(), name)?.section;
        Some(PageObject::Generator(GeneratorAddress::Named { section, name: name.to_string() }))
    }

    /// Whether the set holds it, as its page needs it to.
    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        match self {
            PageObject::Holder(holder) => holder.exists(scope.song()),
            PageObject::Generator(generator) => generator.exists(scope),
            PageObject::Scale(scale) => scope.setlist().named_scale(&scale.name).is_some(),
            PageObject::Draw(draw) => DRAW_NAMES.contains(&draw.name.as_str()),
            PageObject::Pattern(pattern) => scope.setlist().pattern(&pattern.name).is_some(),
            PageObject::Set => true,
        }
    }

    /// The rows of its own settings.
    pub fn rows(&self) -> SharedRows {
        match self {
            PageObject::Holder(holder) => holder.rows(),
            PageObject::Generator(generator) => generator.shared(),
            PageObject::Scale(scale) => scale.shared(),
            PageObject::Draw(draw) => draw.shared(),
            PageObject::Pattern(pattern) => pattern.shared(),
            PageObject::Set => SetRef.shared(),
        }
    }

    /// Its own name, which its page renames: a holder's as its song holds it, a generator's, a scale's or a pattern's as
    /// the set names it; None for a draw, which keeps its name, and the set, which names itself by its file.
    pub fn own_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(holder) => Some(holder.own_name(scope.song())),
            PageObject::Generator(generator) => generator.name().map(str::to_string),
            PageObject::Scale(ScaleRef { name }) | PageObject::Pattern(PatternRef { name }) => {
                Some(name.clone())
            }
            PageObject::Draw(_) | PageObject::Set => None,
        }
    }

    /// The name it is shown by: a track's or a scene's as Arrange shows it, a pattern's as the sidebar shows it, any other
    /// named thing's own; None for a clip and the set, which have none.
    pub fn shown_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(GeneratorOwner::Track(track)) => {
                Some(scope.song().track_name(track.id))
            }
            PageObject::Holder(GeneratorOwner::Scene(scene)) => {
                Some(scope.song().scene_name(scene.index))
            }
            PageObject::Pattern(PatternRef { name }) => {
                Some(shown_pattern_name(scope.setlist(), name))
            }
            PageObject::Generator(generator) => generator.name().map(str::to_string),
            PageObject::Scale(ScaleRef { name }) | PageObject::Draw(DrawRef { name }) => {
                Some(name.clone())
            }
            PageObject::Holder(GeneratorOwner::Clip(_)) | PageObject::Set => None,
        }
    }

    /// The generators it holds itself, each with a tab of its own: those built into a track or a clip, of the kinds its
    /// track takes, in their tabs' order; or the generator itself.
    pub fn generators(&self, scope: ReadScope<'_>) -> Vec<GeneratorAddress> {
        match self {
            PageObject::Holder(holder) => {
                let kinds = holder.track_kind(scope.song()).built_in_kinds();
                let address = |kind| GeneratorAddress::BuiltIn { holder: holder.clone(), kind };
                kinds.into_iter().map(address).collect()
            }
            PageObject::Generator(generator) => vec![generator.clone()],
            PageObject::Scale(_)
            | PageObject::Draw(_)
            | PageObject::Pattern(_)
            | PageObject::Set => Vec::new(),
        }
    }
}
