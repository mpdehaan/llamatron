// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every front end shows of the set, each declared once as data: the pages of the set's objects, a static each,
//! which Page::of finds for an object; the pages a setting is edited on of its own; the set's lists; and the sidebar's
//! modes.

pub mod about;
pub mod artwork;
pub mod chord_lists;
pub(crate) mod column_places;
pub(crate) mod generator_tab;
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
pub mod row_sections;
pub mod sidebar_modes;
pub mod sound_tabs;
pub mod tab_builder;
pub mod undo_grouping;

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_math::constants::units::PAIR;
use llamatron_strings::labels;
use llamatron_strings::labels::PageName;

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::ReadScope;
use crate::addresses::GeneratorOwner;
use crate::commands::bars::{CLIP_TAB_ROW, SCENE_TAB_ROW, TRACK_TAB_ROW};
use crate::constants::tabs;
use crate::objects::clip::settings::ClipContext;
use crate::objects::clip::ClipSlot;
use crate::objects::global::GlobalSettings;
use crate::objects::pattern::chord_settings::{BASS, BASS_OCTAVE, OMIT};
use crate::objects::pattern::playing_clips::PlayingClips;
use crate::objects::pattern::{ENTRY_SIZE, GROUPING, STEP_ORDER, STEP_SIZE, TIME_SIGNATURE, WORDS};
use crate::objects::scale::NamedScale;
use crate::objects::scene::settings::SceneContext;
use crate::objects::scene::{Scene, GROOVE, LAUNCH_TOGETHER, REPEAT, SCALE, TEMPO, VELOCITY};
use crate::objects::setlist::Setlist;
use crate::objects::song::Draw;
use crate::objects::track::settings::TrackContext;
use crate::objects::track::{self, Track};
use crate::objects::track_type::TrackType;
use crate::pages::artwork::{Artwork, PageArtwork};
use crate::pages::page::{Page, PageHead, PageTabs, PanelHeight, TabDrawings, TabSource};
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::{PageField, PageRow, PageTab};
use crate::pages::sound_tabs::part_tabs;

/// A track's: the track's own settings in its header, the parts of the sound of its instrument, and its CC lanes and its
/// generators each in a window.
pub static TRACK_PAGE: Page = Page::new(
    Some(&page_kind::TRACK),
    PageHead::Nothing,
    PageTabs::new(&[
        TabSource::Sound,
        TabSource::Own(PageTab::all_placed::<Track, TrackContext<'static>>),
        TabSource::Generators,
    ])
    .with_header(track_header)
    .with_windows(&[
        tabs::CC_LANES,
        tabs::CHORDS,
        tabs::ARP,
        tabs::ACCOMPANIMENT,
        tabs::TIMING,
        tabs::PHRASING,
    ])
    .with_tab_row_buttons(&TRACK_TAB_ROW),
    Some(PageArtwork::new(Artwork::SlipperyRoad, PageName::TRACK)),
);

/// A scene's: its settings over the notes of its tracks, drawn, and its fades and the draws it resets in windows.
pub static SCENE_PAGE: Page = Page::new(
    Some(&page_kind::SCENE),
    PageHead::Nothing,
    PageTabs::new(&[
        TabSource::Drawings(TabDrawings { names: |_, _| &[tabs::SCENE], lines: scene_lines }),
        TabSource::Own(PageTab::all_placed::<Scene, SceneContext<'static>>),
    ])
    .with_windows(&[tabs::FADES, tabs::RESET_DRAWS])
    .with_tab_row_buttons(&SCENE_TAB_ROW),
    Some(PageArtwork::new(Artwork::Mountains, PageName::SCENE)),
);

pub static CLIP_PAGE: Page = Page::new(
    Some(&page_kind::CLIP),
    PageHead::Nothing,
    PageTabs::new(&[
        TabSource::Drawings(TabDrawings {
            names: |_, _| &[tabs::PATTERNS],
            lines: |_, _| Vec::new(),
        }),
        TabSource::Own(PageTab::all_placed::<ClipSlot, ClipContext<'static>>),
        TabSource::Generators,
    ])
    .with_windows(&[
        tabs::CLIP_SETTINGS,
        tabs::FADES,
        tabs::CHORDS,
        tabs::ARP,
        tabs::ACCOMPANIMENT,
        tabs::PHRASING,
        tabs::TIMING,
    ])
    .with_tab_row_buttons(&CLIP_TAB_ROW),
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

pub static PATTERN_PAGE: Page = Page::new(
    Some(&page_kind::PATTERN),
    PageHead::Nothing,
    PageTabs::new(&[TabSource::Drawings(TabDrawings {
        names: pattern_drawings,
        lines: pattern_lines,
    })]),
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
    PageTabs::new(&[TabSource::Sound])
        .with_opens_on(part_tabs::OUTPUT)
        .with_panel_height(PanelHeight::Settings),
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

fn track_header(object: &PageObject, scope: ReadScope<'_>) -> Vec<PageRow> {
    let PageObject::Holder(GeneratorOwner::Track(track)) = object else { return Vec::new() };
    let rows = track.shared();
    let mut header = PageRow::settings(&rows, &[track::MUTE.id()]);
    header.extend(object.own_name(scope).map(PageRow::Name));
    let others = [track::GROOVE.id(), track::ACCENT.id(), track::VELOCITY.id()];
    header.extend(PageRow::settings(&rows, &others));
    header
}

/// The lines of fields over a scene's notes; none for another object.
fn scene_lines(object: &PageObject, scope: ReadScope<'_>) -> Vec<Vec<PageField>> {
    let PageObject::Scene(scene) = object else { return Vec::new() };
    let rows = scene.shared();
    let field = |row: PageRow| PageField { label: None, row };
    let line = |settings: [SettingId; PAIR]| {
        PageRow::settings(&rows, &settings).into_iter().map(field).collect::<Vec<_>>()
    };
    let name = object.own_name(scope).map(PageRow::Name);
    vec![
        name.into_iter().map(field).chain(line([REPEAT.id(), LAUNCH_TOGETHER.id()])).collect(),
        line([SCALE.id(), GROOVE.id()]),
        line([TEMPO.id(), VELOCITY.id()]),
    ]
}

/// The tab a pattern is drawn on: the grid of its voices for a kit's, the piano roll for a melodic
/// one and a drum voice's; none for another object.
fn pattern_drawings(object: &PageObject, scope: ReadScope<'_>) -> &'static [TabName] {
    match pattern_kind(object, scope) {
        Some(TrackType::Kit) => &[tabs::KIT],
        Some(TrackType::Normal | TrackType::Drum) => &[tabs::ROLL],
        None => &[],
    }
}

/// The groups of fields over a pattern's drawing: how its steps play, how long a note entered is, and the words that it
/// says; none for another object. A front end puts the pattern's count of steps first.
fn pattern_lines(object: &PageObject, scope: ReadScope<'_>) -> Vec<Vec<PageField>> {
    let PageObject::Pattern(pattern) = object else { return Vec::new() };
    let rows = pattern.shared();
    let field = |setting: SettingId, label: Option<&'static str>| PageField {
        label,
        row: PageRow::Setting { rows: rows.clone(), setting },
    };
    let says_words = PlayingClips::of(scope.setlist(), &pattern.name).say_words();
    let words = says_words.then(|| field(WORDS.id(), None));
    vec![
        vec![
            field(STEP_SIZE.id(), None),
            field(STEP_ORDER.id(), None),
            field(TIME_SIGNATURE.id(), Some(labels::MSG_TIME_SHORT_LABEL)),
            field(GROUPING.id(), None),
        ],
        vec![field(ENTRY_SIZE.id(), None)],
        words.into_iter().collect(),
    ]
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
