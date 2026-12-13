// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of Arrange and of the pages for scenes, clips and tracks.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub(crate) mod ScenePage {
    pub(crate) use crate::keys::bindings::FieldPage::RENAME;
    use crate::keys::bindings::KeyClass;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ScenePage",
        keys: crate::keys::bindings::FieldPage::CLASS.keys,
        help_only: &[&RENAME],
    };
}

pub(crate) mod ClipPage {
    pub(crate) use crate::keys::bindings::FieldPage::ACROSS;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static ADD_PATTERN: Binding =
        Binding::one(keys::A, KeyName::A, legends::MSG_ADD_PATTERN_WHAT);
    pub(crate) use crate::keys::bindings::FieldPage::{
        ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE,
    };
    pub(crate) use crate::keys::bindings::ListPage::{CARRY, DROP};
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Shared::LISTEN;
    pub(crate) static MOVE_PATTERN: Binding =
        Binding::one(keys::M, KeyName::M, legends::MSG_MOVE_PATTERN_WHAT);
    pub(crate) use crate::keys::bindings::FieldPage::{
        RENAME, SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub(crate) use crate::keys::bindings::Shared::{OPEN_PATTERN, STOP_LISTENING};
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ClipPage",
        keys: &[
            &BACK,
            &DROP,
            &SELECT,
            &ALONG_BUTTONS,
            &ALONG_CELLS,
            &ALONG_TABS,
            &ACROSS,
            &LESS,
            &MORE,
            &TOGGLE,
            &ENTER,
            &CLEAR,
            &SECTION,
            &TAB_PAGES,
            &TO_TABS,
            &INTO_TAB,
            &RENAME,
            &CARRY,
            &ADD_PATTERN,
            &MOVE_PATTERN,
            &OPEN_PATTERN,
            &LISTEN,
            &STOP_LISTENING,
        ],
        help_only: &[&RENAME],
    };
}

pub(crate) mod TrackEditor {
    pub(crate) use crate::keys::bindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, BACK, CLEAR, ENTER, INTO_TAB, LESS, MORE,
        RENAME, SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static INSTRUMENT_SIDE: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSTRUMENT_SIDE_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "TrackEditor",
        keys: &[
            &BACK,
            &SELECT,
            &ALONG_BUTTONS,
            &ALONG_CELLS,
            &ALONG_TABS,
            &ACROSS,
            &LESS,
            &MORE,
            &TOGGLE,
            &ENTER,
            &CLEAR,
            &SECTION,
            &TAB_PAGES,
            &TO_TABS,
            &INTO_TAB,
            &RENAME,
            &INSTRUMENT_SIDE,
        ],
        help_only: &[&RENAME],
    };
}

pub(crate) mod ArrangePage {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, Keys, LegendWord};
    pub(crate) static ADD_CHAIN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_CHAIN_WHAT);
    pub(crate) static ADD_CLIP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_CLIP_WHAT);
    pub(crate) static ADD_PATTERN: Binding =
        Binding::one(keys::P, KeyName::P, legends::MSG_ADD_PATTERN_WHAT);
    pub(crate) static ADD_TRACK: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_TRACK_WHAT);
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) static BLANK_PATTERN: Binding =
        Binding::one(keys::B, KeyName::B, legends::MSG_BLANK_PATTERN_WHAT);
    pub(crate) static CLOSE_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_CLOSE_DETAILS_WHAT);
    pub(crate) static COPY_CLIP: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_CLIP_WHAT);
    pub(crate) static COPY_SCENE: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_SCENE_WHAT);
    pub(crate) static COPY_TRACK: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_TRACK_WHAT);
    pub(crate) static DELETE_CLIP: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, legends::MSG_DELETE_CLIP_WHAT);
    pub(crate) static DELETE_SCENE: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, legends::MSG_DELETE_SCENE_WHAT);
    pub(crate) static DELETE_TRACK: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, legends::MSG_DELETE_TRACK_WHAT);
    pub(crate) static EDIT_CLIP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EDIT_CLIP_WHAT);
    pub(crate) static ESCAPE_CELL: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, legends::MSG_OUT_OF_DETAILS_WHAT);
    pub(crate) use crate::keys::bindings::Shared::CLOSE as ESCAPE_INSET;
    pub(crate) static FRACTURE: Binding =
        Binding::one(keys::F, KeyName::F, legends::MSG_FRACTURE_WHAT);
    pub(crate) static HIDE_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_HIDE_DETAILS_WHAT);
    pub(crate) static INSERT_SCENE: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSERT_SCENE_WHAT);
    pub(crate) static INSERT_TRACK: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSERT_TRACK_WHAT);
    pub(crate) static INSET_BARS: Binding = Binding {
        keys: Keys::Steps { back: &[keys::PAGEUP], forward: &[keys::PAGEDOWN] },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_JUMP_BAR_WHAT,
    };
    pub(crate) use crate::keys::bindings::GridPicker::MOVE as INSET_MOVE;
    pub(crate) static INSET_SCROLL: Binding = Binding {
        keys: Keys::Steps { back: &[keys::LEFT_BRACKET], forward: &[keys::RIGHT_BRACKET] },
        name: KeyName::BRACKETS,
        what: legends::MSG_SCROLL_SIDEBAR_WHAT,
    };
    pub(crate) static INSET_ZOOM: Binding = Binding {
        keys: Keys::Steps { back: &[keys::MINUS], forward: &[keys::EQUALS] },
        name: KeyName::MINUS_EQUALS,
        what: legends::MSG_ZOOM_WHAT,
    };
    pub(crate) static INTO_DETAILS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_DETAILS_WHAT);
    pub(crate) use crate::keys::bindings::GridPicker::MOVE;
    pub(crate) static CUT_CLIP: Binding = Binding::one(keys::X, KeyName::X, LegendWord::CUT_CLIP);
    pub(crate) static CUT_SCENE: Binding = Binding::one(keys::X, KeyName::X, LegendWord::CUT_SCENE);
    pub(crate) static CUT_TRACK: Binding = Binding::one(keys::X, KeyName::X, LegendWord::CUT_TRACK);
    pub(crate) use crate::keys::bindings::Shared::{OPEN as OPEN_DETAIL, OPEN_PATTERN};
    pub(crate) static OUT_OF_DETAILS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_OUT_OF_DETAILS_WHAT);
    pub(crate) static MUTE_TRACK: Binding = Binding::one(keys::M, KeyName::M, LegendWord::MUTE);
    pub(crate) static UNMUTE_TRACK: Binding = Binding::one(keys::M, KeyName::M, LegendWord::UNMUTE);
    pub(crate) static SOLO_TRACK: Binding = Binding::one(keys::S, KeyName::S, LegendWord::SOLO);
    pub(crate) static UNSOLO_TRACK: Binding = Binding::one(keys::S, KeyName::S, LegendWord::UNSOLO);
    pub(crate) static PASTE: Binding = Binding::one(keys::V, KeyName::V, LegendWord::PASTE);
    pub(crate) use crate::keys::bindings::Picker::MOVE as PICK_DETAIL;
    pub(crate) static PLAY_CLIP: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_CLIP_WHAT);
    pub(crate) static PLAY_SCENE: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_SCENE_WHAT);
    pub(crate) static PLAY_SONG: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_SONG_WHAT);
    pub(crate) static LOOP_CLIP: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_LOOP_CLIP_WHAT);
    pub(crate) static LOOP_SCENE: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_LOOP_SCENE_WHAT);
    pub(crate) static LOOP_SONG: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_LOOP_SONG_WHAT);
    pub(crate) static REMOVE_CHAIN: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, legends::MSG_REMOVE_CHAIN_WHAT);
    pub(crate) static SCENE_SETTINGS: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_SCENE_SETTINGS_WHAT);
    pub(crate) static SCENE_VIEW: Binding =
        Binding::one(keys::W, KeyName::W, legends::MSG_SCENE_VIEW_WHAT);
    pub(crate) static SHOW_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_SHOW_DETAILS_WHAT);
    pub(crate) static STEP_VISUALIZER: Binding = Binding {
        keys: Keys::Steps { back: &[keys::LEFT_BRACKET], forward: &[keys::RIGHT_BRACKET] },
        name: KeyName::BRACKETS,
        what: legends::MSG_STEP_VISUALIZER_WHAT,
    };
    pub(crate) static STOP_CLIP: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_STOP_CLIP_WHAT);
    pub(crate) static STOP_PLAYING: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_STOP_WHAT);
    pub(crate) static TO_CLIPS: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, legends::MSG_TO_CLIPS_WHAT);
    pub(crate) static TO_PLAYED: Binding =
        Binding::one(keys::W, KeyName::W, legends::MSG_TO_PLAYED_WHAT);
    pub(crate) static TO_WRITTEN: Binding =
        Binding::one(keys::W, KeyName::W, legends::MSG_TO_WRITTEN_WHAT);
    pub(crate) static SONG_SETTINGS: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_SONG_SETTINGS_WHAT);
    pub(crate) static TRACK_SETTINGS: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_TRACK_SETTINGS_WHAT);
    pub(crate) static VISUALIZER: Binding =
        Binding::one(keys::Z, KeyName::Z, legends::MSG_VISUALIZER_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ArrangePage",
        keys: &[
            &BACK,
            &TO_CLIPS,
            &ESCAPE_CELL,
            &ESCAPE_INSET,
            &INSET_MOVE,
            &INSET_BARS,
            &TO_PLAYED,
            &TO_WRITTEN,
            &INSET_ZOOM,
            &INSET_SCROLL,
            &STEP_VISUALIZER,
            &OUT_OF_DETAILS,
            &MOVE,
            &PICK_DETAIL,
            &OPEN_DETAIL,
            &ADD_CHAIN,
            &REMOVE_CHAIN,
            &CLOSE_DETAILS,
            &PLAY_SONG,
            &PLAY_SCENE,
            &PLAY_CLIP,
            &STOP_PLAYING,
            &STOP_CLIP,
            &LOOP_SONG,
            &LOOP_SCENE,
            &LOOP_CLIP,
            &SONG_SETTINGS,
            &TRACK_SETTINGS,
            &COPY_TRACK,
            &INSERT_TRACK,
            &ADD_TRACK,
            &CUT_TRACK,
            &DELETE_TRACK,
            &SCENE_SETTINGS,
            &SCENE_VIEW,
            &COPY_SCENE,
            &DELETE_SCENE,
            &ADD_CLIP,
            &ADD_PATTERN,
            &BLANK_PATTERN,
            &EDIT_CLIP,
            &OPEN_PATTERN,
            &CUT_CLIP,
            &COPY_CLIP,
            &DELETE_CLIP,
            &PASTE,
            &MUTE_TRACK,
            &UNMUTE_TRACK,
            &SOLO_TRACK,
            &UNSOLO_TRACK,
            &INSERT_SCENE,
            &CUT_SCENE,
            &SHOW_DETAILS,
            &HIDE_DETAILS,
            &INTO_DETAILS,
            &VISUALIZER,
            &FRACTURE,
        ],
        help_only: &[],
    };
}
