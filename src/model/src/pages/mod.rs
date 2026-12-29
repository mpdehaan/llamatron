// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every front end shows of the set, each declared once as data: the pages of the set's objects, a static each,
//! which Page::of finds for an object; the pages a setting is edited on of its own; the set's lists; and the sidebar's
//! modes.

pub mod about;
pub mod artwork;
pub mod chord_lists;
pub mod lists;
pub mod matrix_table;
pub mod musician_table;
pub mod own_editors;
pub mod page;
pub mod page_kind;
pub mod page_object;
pub mod page_tab;
pub mod part_tiles;
pub mod pattern_cursor;
pub mod pattern_rows;
pub mod pattern_scale;
pub mod row_sections;
pub mod sidebar_modes;
pub mod sound_tabs;
pub mod tab_builder;
pub mod track_half;
pub mod undo_grouping;

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::labels;
use llamatron_strings::labels::PageName;

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::ReadScope;
use crate::addresses::GeneratorOwner;
use crate::commands::bars::SET_PAGE_BUTTONS;
use crate::constants::tabs;
use crate::objects::clip::settings::ClipContext;
use crate::objects::clip::ClipSlot;
use crate::objects::pattern::{
    Pattern, PatternContext, DIRECTION, ENTRY_SIZE, STEP_SIZE, TIME_SIGNATURE,
};
use crate::objects::scale::NamedScale;
use crate::objects::scene::settings::SceneContext;
use crate::objects::scene::Scene;
use crate::objects::setlist::Setlist;
use crate::objects::song::Draw;
use crate::objects::track::settings::TrackContext;
use crate::objects::track::Track;
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::pages::artwork::{Artwork, PageArtwork};
use crate::pages::page::{OwnTab, Page, PageHead, PageTabs, TabDrawings, TabList, TabSource};
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageListKind, PageRow, PageTab};
use crate::pages::pattern_scale::shown_pattern_scale;
use crate::pages::sound_tabs::part_tabs;

/// A track's Track page: its name above its own tabs, then the generators built into it, then the generators it lists,
/// in five groups of tabs.
pub static TRACK_PAGE: Page = Page::new(
    Some(&page_kind::TRACK),
    PageHead::Name,
    PageTabs::new(&[
        TabSource::Own(PageTab::all_placed::<Track, TrackContext<'static>>),
        TabSource::Generators,
        TabSource::List(LISTED_GENERATORS),
    ])
    .with_groups(&[
        &[tabs::TRACK_SETTINGS],
        &[tabs::CC_LANES],
        &[tabs::CHORDS, tabs::ARP, tabs::ACCOMPANIMENT],
        &[tabs::MUSICIAN, tabs::TIMING, tabs::PHRASING],
        &[tabs::MORE_GENERATORS],
    ]),
    Some(PageArtwork::new(Artwork::SlipperyRoad, PageName::TRACK)),
);

/// A track's Instrument page: the tabs of the instrument it plays, a built-in synth's presets after its settings, then
/// its parts in two groups; the effects are in the group of the tab before them, a synth's Amp or a player's Voice,
/// which starts no group.
pub static INSTRUMENT_PAGE: Page = Page::new(
    Some(&page_kind::INSTRUMENT),
    PageHead::Nothing,
    PageTabs::new(&[TabSource::Sound]),
    Some(PageArtwork::new(Artwork::Chip, PageName::INSTRUMENT)),
);

/// A scene's: its name above its own tabs, then the generators it lists.
pub static SCENE_PAGE: Page = Page::new(
    Some(&page_kind::SCENE),
    PageHead::Name,
    PageTabs::new(&[
        TabSource::Own(PageTab::all_placed::<Scene, SceneContext<'static>>),
        TabSource::List(LISTED_GENERATORS),
    ]),
    Some(PageArtwork::new(Artwork::Mountains, PageName::SCENE)),
);

/// A clip's: its own tabs with its name at the top of the first, its Settings, whose first column is the patterns it
/// plays, the generators built into it, then the generators it lists.
pub static CLIP_PAGE: Page = Page::new(
    Some(&page_kind::CLIP),
    PageHead::Nothing,
    PageTabs::new(&[
        TabSource::Own(PageTab::all_placed::<ClipSlot, ClipContext<'static>>),
        TabSource::List(CLIP_PATTERNS),
        TabSource::Generators,
        TabSource::List(LISTED_GENERATORS),
    ]),
    Some(PageArtwork::new(Artwork::Paperclip, PageName::CLIP)),
);

/// A generator's, which its row of the sidebar's Generators opens: its name above its tab.
pub static GENERATOR_PAGE: Page = Page::new(
    Some(&page_kind::GENERATOR),
    PageHead::Name,
    PageTabs::new(&[TabSource::Generators]),
    Some(PageArtwork::new(Artwork::Tree, PageName::GENERATOR)),
);

/// A scale's, which its row of the sidebar's Scales opens: its name above its settings.
pub static SCALE_PAGE: Page = Page::new(
    Some(&page_kind::SCALE),
    PageHead::Name,
    PageTabs::new(&[TabSource::Own(PageTab::all_placed::<NamedScale, ()>)]),
    Some(PageArtwork::new(Artwork::School, PageName::SCALE)),
);

/// A draw's, which its row of the sidebar's Draws opens: its settings.
pub static DRAW_PAGE: Page = Page::new(
    Some(&page_kind::DRAW),
    PageHead::Nothing,
    PageTabs::new(&[TabSource::Own(PageTab::all_placed::<Draw, ()>)]),
    Some(PageArtwork::new(Artwork::Cards, PageName::DRAW)),
);

/// A pattern's, which its row of the sidebar's Patterns opens on the first: the tabs it is drawn on, then its name above
/// its Details, then its Fades.
pub static PATTERN_PAGE: Page = Page::new(
    Some(&page_kind::PATTERN),
    PageHead::Name,
    PageTabs::new(&[
        TabSource::Drawings(TabDrawings { names: pattern_drawings, lines: pattern_lines }),
        TabSource::Own(PageTab::all_placed::<Pattern, PatternContext<'static>>),
        TabSource::OwnTab(OwnTab {
            placed: PageTab::all_placed::<Pattern, PatternContext<'static>>,
            name: tabs::FADES,
        }),
    ]),
    Some(PageArtwork::new(Artwork::Rectangles, PageName::PATTERN)),
);

/// A groove's, which its row of the sidebar's Grooves opens: the cells a front end draws, alone.
pub static GROOVE_PAGE: Page = Page::new(
    Some(&page_kind::GROOVE),
    PageHead::Nothing,
    PageTabs::new(&[]),
    Some(PageArtwork::new(Artwork::RecordPlayer, PageName::GROOVE)),
);

/// A mixer's, which its row of the sidebar's Mixers opens: its effects and its Output.
pub static MIXER_PAGE: Page = Page::new(
    Some(&page_kind::MIXER),
    PageHead::Nothing,
    PageTabs::new(&[TabSource::Sound]).with_opens_on(part_tabs::OUTPUT),
    Some(PageArtwork::new(Artwork::SpeakerWaves, PageName::MIXERS)),
);

/// The set's: the global settings' tab first (3638 A), then its own tab, then the current song's, under the choice of
/// the current song and its name.
pub static SET_PAGE: Page = Page::new(
    None,
    PageHead::Nothing,
    PageTabs::new(&[
        TabSource::Global,
        TabSource::Own(PageTab::all_placed::<Setlist, ()>),
        TabSource::CurrentSong,
    ])
    .with_buttons(&[(tabs::SET, &[&SET_PAGE_BUTTONS])]),
    None,
);

/// An object's that a person fills in before it changes the set, such as the song wizard's: the tabs it places itself.
pub static PENDING_PAGE: Page =
    Page::new(None, PageHead::Nothing, PageTabs::new(&[TabSource::Pending]), None);

/// The current song's picture, which its tabs carry wherever they stand.
pub const SONG_ARTWORK: PageArtwork = PageArtwork::new(Artwork::Staff, PageName::SONG);

/// The More Generators tab of a track, a scene and a clip: the generators it lists, each by its kind and name.
const LISTED_GENERATORS: TabList = TabList {
    name: tabs::MORE_GENERATORS,
    kind: PageListKind::Generators,
    heading: labels::MSG_GENERATORS_FIELD_LABEL,
    info: listed_generators_info,
    rows: listed_generators,
    can_add: has_generator_to_list,
    is_scrolled: false,
};

/// The first column of a clip's Settings tab: the patterns it plays, in its list's order.
const CLIP_PATTERNS: TabList = TabList {
    name: tabs::SETTINGS,
    kind: PageListKind::ClipPatterns,
    heading: labels::MSG_PATTERNS_LABEL,
    info: |_| None,
    rows: clip_patterns,
    can_add: |_, _| true,
    is_scrolled: true,
};

/// What the generators that a track, a scene or a clip lists run on, and after which others; none for another object.
fn listed_generators_info(object: &PageObject) -> Option<&'static str> {
    let PageObject::Holder(holder) = object else { return None };
    Some(match holder {
        GeneratorOwner::Track(_) => labels::MSG_TRACK_GENERATORS_INFO,
        GeneratorOwner::Scene(_) => labels::MSG_SCENE_GENERATORS_INFO,
        GeneratorOwner::Clip(_) => labels::MSG_CLIP_GENERATORS_INFO,
    })
}

/// The generators a track, a scene or a clip lists, each by its kind and name; none for another object.
fn listed_generators(object: &PageObject, scope: ReadScope<'_>) -> Vec<String> {
    let PageObject::Holder(holder) = object else { return Vec::new() };
    holder.listed_rows(scope)
}

/// Whether the set has a generator that a track, a scene or a clip may list; false for another object.
fn has_generator_to_list(object: &PageObject, scope: ReadScope<'_>) -> bool {
    matches!(object, PageObject::Holder(holder) if holder.has_offered(scope))
}

/// The tabs a pattern is drawn on, before its Details: a kit's grid on a kit pattern, the piano roll and the steps on a
/// melodic one and a drum voice's (3895 A); none for another object.
fn pattern_drawings(object: &PageObject, scope: ReadScope<'_>) -> &'static [TabName] {
    match pattern_kind(object, scope) {
        Some(TrackType::Kit) => &[tabs::KIT],
        Some(TrackType::Normal | TrackType::Drum) => &[tabs::ROLL, tabs::GRID],
        None => &[],
    }
}

/// The tabs of a pattern's page it is drawn on, rather than its settings.
pub const PATTERN_DRAWINGS: [TabName; 3] = [tabs::KIT, tabs::ROLL, tabs::GRID];

/// Whether a tab of a pattern's page is one the pattern is drawn on, rather than one of its settings.
pub fn is_pattern_drawing(tab: TabName) -> bool {
    PATTERN_DRAWINGS.contains(&tab)
}

/// The lines of fields over a pattern's drawing, in the order the text UI's header stood (3257, 3411): Step size, Kind
/// and Direction over Time, Scale and Entry, Scale left out on a drum voice's or a kit's pattern (3393); none for
/// another object. A front end puts the pattern's count of steps first.
fn pattern_lines(object: &PageObject, scope: ReadScope<'_>) -> Vec<Vec<PageField>> {
    let (PageObject::Pattern(pattern), Some(kind)) = (object, pattern_kind(object, scope)) else {
        return Vec::new();
    };
    let rows = pattern.shared();
    let field = |setting: SettingId, label: Option<&'static str>| PageField {
        label,
        row: PageRow::Setting { rows: rows.clone(), setting },
    };
    let top = vec![
        field(STEP_SIZE.id(), None),
        field(TRACK_TYPE.id(), None),
        field(DIRECTION.id(), Some(labels::MSG_DIRECTION_SHORT_LABEL)),
    ];
    let mut bottom = vec![field(TIME_SIGNATURE.id(), Some(labels::MSG_TIME_SHORT_LABEL))];
    if !kind.is_drum() {
        let text = shown_pattern_scale(scope, &pattern.name);
        let row = PageRow::Fixed { label: labels::MSG_SCALE_LABEL, text };
        bottom.push(PageField { label: None, row });
    }
    bottom.push(field(ENTRY_SIZE.id(), Some(labels::MSG_ENTRY_SHORT_LABEL)));
    vec![top, bottom]
}

/// The kind of track a pattern plays on; none for another object or a pattern the set does not hold.
fn pattern_kind(object: &PageObject, scope: ReadScope<'_>) -> Option<TrackType> {
    let PageObject::Pattern(pattern) = object else { return None };
    scope.setlist().pattern_type(&pattern.name)
}

/// The patterns a clip plays, in its list's order; none for another object.
fn clip_patterns(object: &PageObject, scope: ReadScope<'_>) -> Vec<String> {
    let PageObject::Holder(GeneratorOwner::Clip(clip)) = object else { return Vec::new() };
    clip.patterns(scope.song()).unwrap_or_default()
}
