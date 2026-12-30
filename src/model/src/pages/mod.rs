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
pub mod opened_from;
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
use crate::constants::tabs;
use crate::objects::clip::settings::ClipContext;
use crate::objects::clip::ClipSlot;
use crate::objects::global::GlobalSettings;
use crate::objects::pattern::chord_settings::{BASS, BASS_OCTAVE, OMIT};
use crate::objects::pattern::{
    Pattern, PatternContext, ENTRY_SIZE, STEP_ORDER, STEP_SIZE, TIME_SIGNATURE,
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
use crate::pages::page::{Page, PageHead, PageTabs, TabDrawings, TabList, TabSource};
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageRow, PageTab};
use crate::pages::pattern_scale::shown_pattern_scale;
use crate::pages::sound_tabs::part_tabs;

/// A track's Track page: its name above its own tabs, then the generators built into it, in four groups of tabs.
pub static TRACK_PAGE: Page = Page::new(
    Some(&page_kind::TRACK),
    PageHead::Name,
    PageTabs::new(&[
        TabSource::Own(PageTab::all_placed::<Track, TrackContext<'static>>),
        TabSource::Generators,
    ])
    .with_groups(&[
        &[tabs::TRACK_SETTINGS],
        &[tabs::CC_LANES],
        &[tabs::CHORDS, tabs::ARP, tabs::ACCOMPANIMENT],
        &[tabs::TIMING, tabs::PHRASING],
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

/// A scene's: its name above its own tabs, its Fades in a window.
pub static SCENE_PAGE: Page = Page::new(
    Some(&page_kind::SCENE),
    PageHead::Name,
    PageTabs::new(&[TabSource::Own(PageTab::all_placed::<Scene, SceneContext<'static>>)])
        .with_windows(&[tabs::FADES]),
    Some(PageArtwork::new(Artwork::Mountains, PageName::SCENE)),
);

/// A clip's: its own tabs with its name at the top of the first, its Settings, whose first column is the patterns it
/// plays, then the generators built into it; its Fades in a window.
pub static CLIP_PAGE: Page = Page::new(
    Some(&page_kind::CLIP),
    PageHead::Nothing,
    PageTabs::new(&[
        TabSource::Own(PageTab::all_placed::<ClipSlot, ClipContext<'static>>),
        TabSource::List(CLIP_PATTERNS),
        TabSource::Generators,
    ])
    .with_windows(&[tabs::FADES]),
    Some(PageArtwork::new(Artwork::Paperclip, PageName::CLIP)),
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
/// its Details.
pub static PATTERN_PAGE: Page = Page::new(
    Some(&page_kind::PATTERN),
    PageHead::Name,
    PageTabs::new(&[
        TabSource::Drawings(TabDrawings { names: pattern_drawings, lines: pattern_lines }),
        TabSource::Own(PageTab::all_placed::<Pattern, PatternContext<'static>>),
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

/// The set's: its own tabs, then, in a group apart, the current song's, the song's name above the first; with no
/// buttons.
pub static SET_PAGE: Page = Page::new(
    None,
    PageHead::Nothing,
    PageTabs::new(&[TabSource::Own(PageTab::all_placed::<Setlist, ()>), TabSource::CurrentSong])
        .with_groups(&[
            &[tabs::SET_INFO, tabs::SET_DEFAULTS],
            &[tabs::SONG_INFO, tabs::SONG_SETTINGS],
        ])
        .with_buttons(&[]),
    None,
);

/// The global settings', in a window of settings.
pub static GLOBAL_PAGE: Page = Page::new(
    None,
    PageHead::WindowTitle(PageName::GLOBAL),
    PageTabs::new(&[TabSource::Own(PageTab::all_placed::<GlobalSettings, ()>)]).with_buttons(&[]),
    None,
);

/// A chord's of a pattern, in a window of settings over the pattern's page: the lists a front end draws, and its fields.
pub static CHORD_PAGE: Page = Page::new(
    None,
    PageHead::WindowTitle(PageName::CHORD),
    PageTabs::new(&[TabSource::Drawings(TabDrawings { names: chord_tab, lines: chord_fields })])
        .with_buttons(&[]),
    None,
);

/// One of an object's own tabs, in a window of settings over the object's page, with the tab's name as its title.
pub static TAB_WINDOW: Page = Page::new(
    None,
    PageHead::Nothing,
    PageTabs::new(&[TabSource::OfWindow]).with_buttons(&[]),
    None,
);

/// The current song's picture, which its tabs have on any page.
pub const SONG_ARTWORK: PageArtwork = PageArtwork::new(Artwork::Staff, PageName::SONG);

/// The first column of a clip's Settings tab: the patterns it plays, in its list's order.
const CLIP_PATTERNS: TabList =
    TabList { name: tabs::SETTINGS, heading: labels::MSG_PATTERNS_LABEL, rows: clip_patterns };

/// The tab a pattern is drawn on, before its Details: the grid of its voices for a kit's, the piano roll for a melodic
/// one and a drum voice's; none for another object.
fn pattern_drawings(object: &PageObject, scope: ReadScope<'_>) -> &'static [TabName] {
    match pattern_kind(object, scope) {
        Some(TrackType::Kit) => &[tabs::KIT],
        Some(TrackType::Normal | TrackType::Drum) => &[tabs::ROLL],
        None => &[],
    }
}

/// The tabs of a pattern's page it is drawn on, rather than its settings.
pub const PATTERN_DRAWINGS: [TabName; 2] = [tabs::KIT, tabs::ROLL];

/// Whether a tab of a pattern's page is one the pattern is drawn on, rather than one of its settings.
pub fn is_pattern_drawing(tab: TabName) -> bool {
    PATTERN_DRAWINGS.contains(&tab)
}

/// The lines of fields over a pattern's drawing: Step size, Kind and Step order over Time, Scale and Entry, Scale left
/// out on a drum voice's or a kit's pattern; none for another object. A front end puts the pattern's count of steps
/// first.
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
        field(STEP_ORDER.id(), None),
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

fn chord_tab(object: &PageObject, _scope: ReadScope<'_>) -> &'static [TabName] {
    match object {
        PageObject::Chord(_) => &[tabs::CHORD],
        _ => &[],
    }
}

/// The line of fields under a chord's lists: Omit, Bass and Bass Octave.
fn chord_fields(object: &PageObject, _scope: ReadScope<'_>) -> Vec<Vec<PageField>> {
    let PageObject::Chord(chord) = object else { return Vec::new() };
    let rows = PageRow::settings(&chord.shared(), &[OMIT.id(), BASS.id(), BASS_OCTAVE.id()]);
    vec![rows.into_iter().map(|row| PageField { label: None, row }).collect()]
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
