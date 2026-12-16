// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The object a page shows: a track, a scene or a clip, with the generators it lists and builds in; a generator the set
//! names; or the set itself. How its kind, its rows, its name and the generators it holds itself are found.

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::{GeneratorOwner, SetRef};
use crate::objects::generators::registry::kind_of;

/// The object a page shows: a track, a scene or a clip; a generator the set names; or the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageObject {
    Holder(GeneratorOwner),
    Generator(GeneratorAddress),
    Set,
}

/// The kinds of object a page shows, a page each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageKind {
    Track,
    Scene,
    Clip,
    Generator,
    Set,
}

impl PageObject {
    /// The generator the set holds by a name; None where it holds none.
    pub fn generator(scope: ReadScope<'_>, name: &str) -> Option<PageObject> {
        let section = kind_of(scope.setlist(), name)?.section;
        Some(PageObject::Generator(GeneratorAddress::Named { section, name: name.to_string() }))
    }

    /// The kind of object it is, whose page shows it.
    pub fn kind(&self) -> PageKind {
        match self {
            PageObject::Holder(GeneratorOwner::Track(_)) => PageKind::Track,
            PageObject::Holder(GeneratorOwner::Scene(_)) => PageKind::Scene,
            PageObject::Holder(GeneratorOwner::Clip(_)) => PageKind::Clip,
            PageObject::Generator(_) => PageKind::Generator,
            PageObject::Set => PageKind::Set,
        }
    }

    /// The rows of its own settings.
    pub fn rows(&self) -> SharedRows {
        match self {
            PageObject::Holder(holder) => holder.rows(),
            PageObject::Generator(generator) => generator.shared(),
            PageObject::Set => SetRef.shared(),
        }
    }

    /// Its own name, which its page renames: a holder's as its song holds it, a generator's as the set names it; None
    /// for the set, which names itself by its file.
    pub fn own_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(holder) => Some(holder.own_name(scope.song())),
            PageObject::Generator(generator) => generator.name().map(str::to_string),
            PageObject::Set => None,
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
            PageObject::Set => Vec::new(),
        }
    }
}
