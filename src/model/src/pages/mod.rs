// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every front end shows of the set, each declared once as data: the pages of the set's objects, a static each,
//! which Page::of finds for an object; the set's lists; and the sidebar's modes.

pub mod lists;
pub mod matrix_table;
pub mod page;
pub mod page_object;
pub mod page_tab;
pub mod sidebar_modes;
pub mod sound_tabs;

use llamatron_strings::labels;

use crate::addresses::scope::ReadScope;
use crate::addresses::GeneratorOwner;
use crate::constants::tabs;
use crate::objects::clip::ClipSlot;
use crate::objects::generators::registry::listed_generator;
use crate::objects::scene::Scene;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track::Track;
use crate::pages::page::{Page, PageHead, TabList, TabSource};
use crate::pages::page_object::PageObject;

/// A track's: its Track and Instrument sides; on the Track side its name above its own tabs, then the generators built
/// into it, a group of their own, then the generators it lists.
pub static TRACK_PAGE: Page = Page::new(
    PageHead::Name,
    &[
        TabSource::Own(Track::placed),
        TabSource::Generators { is_group_start: true },
        TabSource::List(LISTED_GENERATORS),
    ],
)
.with_sides(&[tabs::TRACK_SIDE, tabs::INSTRUMENT_SIDE]);

/// A scene's: its name above its own tabs, then the generators it lists.
pub static SCENE_PAGE: Page =
    Page::new(PageHead::Name, &[TabSource::Own(Scene::placed), TabSource::List(LISTED_GENERATORS)]);

/// A clip's: the patterns it plays, its own tabs with its name at the top of the first, the generators built into it,
/// then the generators it lists.
pub static CLIP_PAGE: Page = Page::new(
    PageHead::Nothing,
    &[
        TabSource::List(CLIP_PATTERNS),
        TabSource::Own(ClipSlot::placed),
        TabSource::Generators { is_group_start: false },
        TabSource::List(LISTED_GENERATORS),
    ],
);

/// A generator's, which its row of the sidebar's Generators opens: its name above its tab.
pub static GENERATOR_PAGE: Page =
    Page::new(PageHead::Name, &[TabSource::Generators { is_group_start: false }]);

/// The set's: its own tab, then the current song's, under the choice of the current song and its name.
pub static SET_PAGE: Page = Page::new(
    PageHead::Nothing,
    &[TabSource::Own(Setlist::placed), TabSource::CurrentSong(Song::placed)],
);

/// The More Generators tab of a track, a scene and a clip: the generators it lists, each by its kind and name.
const LISTED_GENERATORS: TabList = TabList {
    name: tabs::MORE_GENERATORS,
    heading: labels::MSG_GENERATORS_FIELD_LABEL,
    rows: listed_generators,
    is_scrolled: false,
};

/// A clip's Patterns tab: the patterns it plays, in its list's order.
const CLIP_PATTERNS: TabList = TabList {
    name: tabs::PATTERNS,
    heading: labels::MSG_PATTERNS_LABEL,
    rows: clip_patterns,
    is_scrolled: true,
};

/// The generators a track, a scene or a clip lists, each by its kind and name; none for another object.
fn listed_generators(object: &PageObject, scope: ReadScope<'_>) -> Vec<String> {
    let PageObject::Holder(holder) = object else { return Vec::new() };
    let name = |name: String| listed_generator(scope.setlist(), &name);
    holder.listed(scope).into_iter().map(name).collect()
}

/// The patterns a clip plays, in its list's order; none for another object.
fn clip_patterns(object: &PageObject, scope: ReadScope<'_>) -> Vec<String> {
    let PageObject::Holder(GeneratorOwner::Clip(clip)) = object else { return Vec::new() };
    clip.patterns(scope.song()).unwrap_or_default()
}
