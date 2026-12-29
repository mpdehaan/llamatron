// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of things that the line over every page names, each declared once: its word, its icon, which the sidebar
//! shows too, and its place on that line; and the name of a thing there.

use llamatron_core::editing::icon::Icon;
use llamatron_strings::labels::PageName;

use crate::addresses::scope::ReadScope;
use crate::addresses::GeneratorOwner;
use crate::pages::page_object::PageObject;

/// A place on the line over the page, which is blank while nothing of its kind belongs to the page shown: the first is
/// shared by the kinds that only the sidebar lists, and each of the others is reserved for one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum ContextPlace {
    Shared,
    Clip,
    Scene,
    Track,
    Instrument,
    Pattern,
}

impl ContextPlace {
    /// Every place, from the left.
    pub const ALL: [ContextPlace; 6] = [
        ContextPlace::Shared,
        ContextPlace::Clip,
        ContextPlace::Scene,
        ContextPlace::Track,
        ContextPlace::Instrument,
        ContextPlace::Pattern,
    ];
}

/// A kind of thing that has a page: its word, its icon and its place on the line over the page.
#[derive(Debug, PartialEq, Eq)]
pub struct PageKind {
    pub word: &'static str,
    pub icon: Icon,
    pub place: ContextPlace,
}

impl PageKind {
    const fn new(word: &'static str, icon: Icon, place: ContextPlace) -> PageKind {
        PageKind { word, icon, place }
    }
}

pub static CLIP: PageKind = PageKind::new(PageName::CLIP, Icon::Paperclip, ContextPlace::Clip);
pub static SCENE: PageKind = PageKind::new(PageName::SCENE, Icon::Mountain, ContextPlace::Scene);
pub static TRACK: PageKind = PageKind::new(PageName::TRACK, Icon::Diamond, ContextPlace::Track);
pub static INSTRUMENT: PageKind =
    PageKind::new(PageName::INSTRUMENT, Icon::Microchip, ContextPlace::Instrument);
pub static PATTERN: PageKind = PageKind::new(PageName::PATTERN, Icon::Table, ContextPlace::Pattern);
pub static SCALE: PageKind = PageKind::new(PageName::SCALE, Icon::Stairs, ContextPlace::Shared);
pub static MIXER: PageKind = PageKind::new(PageName::MIXER, Icon::Sliders, ContextPlace::Shared);
pub static DRAW: PageKind = PageKind::new(PageName::DRAW, Icon::Dice, ContextPlace::Shared);
pub static GENERATOR: PageKind =
    PageKind::new(PageName::GENERATOR, Icon::Computer, ContextPlace::Shared);
pub static GROOVE: PageKind = PageKind::new(PageName::GROOVE, Icon::Drum, ContextPlace::Shared);

impl PageObject {
    /// Its name on the line over the page: a clip's own, else its first pattern's; what an instrument plays, as Arrange
    /// names it; any other thing's as it is shown everywhere; none for a thing the song does not have.
    pub fn name_over_page(&self, scope: ReadScope<'_>) -> Option<String> {
        let song = scope.song();
        match self {
            PageObject::Holder(GeneratorOwner::Clip(clip)) => {
                let scene = song.scenes().get(clip.scene)?;
                Some(scene.clip_slot(clip.track)?.first_name())
            }
            PageObject::Instrument(track) => song.shown_instrument_name(track.id),
            _ => self.shown_name(scope),
        }
    }
}
