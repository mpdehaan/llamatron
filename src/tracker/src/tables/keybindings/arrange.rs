// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of Arrange and of the scene, clip and track pages it opens.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// The scene page, with the settings keys alone.
pub mod ScenePage {
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[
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
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScenePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The clip page: the settings keys, and J, which jumps to the clip's pattern in the pattern editor from any field, since the page has one pattern.
pub mod ClipPage {
    pub use crate::tables::keybindings::FieldPage::ACROSS;
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ADD_PATTERN: Binding =
        Binding::one(keys::A, KeyName::A, legends::MSG_ADD_PATTERN_WHAT);
    pub use crate::tables::keybindings::FieldPage::CLEAR;
    pub use crate::tables::keybindings::FieldPage::MORE;
    pub use crate::tables::keybindings::FieldPage::{ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS};
    pub use crate::tables::keybindings::FieldPage::{ENTER, INTO_TAB, LESS};
    pub use crate::tables::keybindings::ListPage::CARRY;
    pub use crate::tables::keybindings::ListPage::DROP;
    pub use crate::tables::keybindings::Page::BACK;
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::Shared::LISTEN;
    pub static MOVE_PATTERN: Binding =
        Binding::one(keys::M, KeyName::M, legends::MSG_MOVE_PATTERN_WHAT);
    pub use crate::tables::keybindings::FieldPage::{RENAME, SECTION, SELECT};
    pub use crate::tables::keybindings::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::OPEN_PATTERN;
    pub use crate::tables::keybindings::Shared::STOP_LISTENING;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[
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
        &CARRY,
        &ADD_PATTERN,
        &MOVE_PATTERN,
        &OPEN_PATTERN,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ClipPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The track editor: the settings keys.
pub mod TrackEditor {
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[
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
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "TrackEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// Arrange: the keys change with what the cursor is on, a track's name, a scene's name, a clip or a +, so each meaning has a binding of its own.
pub mod ArrangePage {
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD_CHAIN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_CHAIN_WHAT);
    pub static ADD_CLIP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_CLIP_WHAT);
    pub use crate::tables::keybindings::Page::BACK;
    pub static BLANK_PATTERN: Binding =
        Binding::one(keys::B, KeyName::B, legends::MSG_BLANK_PATTERN_WHAT);
    pub static CLOSE_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_CLOSE_DETAILS_WHAT);
    pub static COPY_CLIP: Binding = Binding::one(keys::C, KeyName::C, legends::MSG_COPY_CLIP_WHAT);
    pub static COPY_SCENE: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_SCENE_WHAT);
    pub static COPY_TRACK: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_TRACK_WHAT);
    pub static DELETE_CLIP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_DELETE_CLIP_WHAT,
    );
    pub static DELETE_SCENE: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_DELETE_SCENE_WHAT,
    );
    pub static DELETE_TRACK: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_DELETE_TRACK_WHAT,
    );
    pub static EDIT_CLIP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EDIT_CLIP_WHAT);
    pub static ESCAPE_CELL: Binding = Binding::many(
        &[keys::ESCAPE],
        KeyName::ESCAPE,
        legends::MSG_OUT_OF_DETAILS_WHAT,
    );
    pub use crate::tables::keybindings::Page::EXPORT;
    pub use crate::tables::keybindings::Shared::CLOSE as ESCAPE_INSET;
    pub static FRACTURE: Binding = Binding::one(keys::F, KeyName::F, legends::MSG_FRACTURE_WHAT);
    pub use crate::tables::keybindings::Page::HELP;
    pub static HIDE_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_HIDE_DETAILS_WHAT);
    pub static INSERT_SCENE: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSERT_SCENE_WHAT);
    pub static INSERT_TRACK: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSERT_TRACK_WHAT);
    pub static INSET_BARS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_JUMP_BAR_WHAT,
    };
    pub use crate::tables::keybindings::GridPicker::MOVE as INSET_MOVE;
    pub static INSET_SCROLL: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT_BRACKET],
            forward: &[keys::RIGHT_BRACKET],
        },
        name: KeyName::BRACKETS,
        what: legends::MSG_SCROLL_SIDEBAR_WHAT,
    };
    pub static INSET_ZOOM: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::MINUS],
            forward: &[keys::EQUALS],
        },
        name: KeyName::MINUS_EQUALS,
        what: legends::MSG_ZOOM_WHAT,
    };
    pub static INTO_DETAILS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_DETAILS_WHAT);
    pub use crate::tables::keybindings::GridPicker::MOVE;
    pub static CUT_CLIP: Binding = Binding::one(keys::T, KeyName::T, What::CUT_CLIP);
    pub static CUT_SCENE: Binding = Binding::one(keys::T, KeyName::T, What::CUT_SCENE);
    pub static CUT_TRACK: Binding = Binding::one(keys::T, KeyName::T, What::CUT_TRACK);
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Shared::OPEN as OPEN_DETAIL;
    pub use crate::tables::keybindings::Shared::OPEN_PATTERN;
    pub static OUT_OF_DETAILS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_OUT_OF_DETAILS_WHAT);
    pub static MUTE_TRACK: Binding = Binding::one(keys::M, KeyName::M, What::MUTE);
    pub static UNMUTE_TRACK: Binding = Binding::one(keys::M, KeyName::M, What::UNMUTE);
    pub static SOLO_TRACK: Binding = Binding::one(keys::S, KeyName::S, What::SOLO);
    pub static UNSOLO_TRACK: Binding = Binding::one(keys::S, KeyName::S, What::UNSOLO);
    pub static PASTE: Binding = Binding::one(keys::P, KeyName::P, What::PASTE);
    pub use crate::tables::keybindings::Picker::MOVE as PICK_DETAIL;
    pub static PLAY_CLIP: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_CLIP_WHAT);
    pub static PLAY_SCENE: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_SCENE_WHAT);
    pub static PLAY_SONG: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_SONG_WHAT);
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO};
    pub static REMOVE_CHAIN: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_REMOVE_CHAIN_WHAT,
    );
    pub use crate::tables::keybindings::Page::SAVE;
    pub static SCENE_SETTINGS: Binding = Binding::one(
        keys::ENTER,
        KeyName::ENTER,
        legends::MSG_SCENE_SETTINGS_WHAT,
    );
    pub static SCENE_VIEW: Binding =
        Binding::one(keys::V, KeyName::V, legends::MSG_SCENE_VIEW_WHAT);
    pub static SHOW_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_SHOW_DETAILS_WHAT);
    pub use crate::tables::keybindings::Page::SILENCE;
    pub static STEP_VISUALIZER: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT_BRACKET],
            forward: &[keys::RIGHT_BRACKET],
        },
        name: KeyName::BRACKETS,
        what: legends::MSG_STEP_VISUALIZER_WHAT,
    };
    pub static STOP_CLIP: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_STOP_CLIP_WHAT);
    pub static STOP_PLAYING: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_STOP_WHAT);
    pub static TO_CLIPS: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, legends::MSG_TO_CLIPS_WHAT);
    pub static TO_PLAYED: Binding = Binding::one(keys::V, KeyName::V, legends::MSG_TO_PLAYED_WHAT);
    pub static TO_WRITTEN: Binding =
        Binding::one(keys::V, KeyName::V, legends::MSG_TO_WRITTEN_WHAT);
    pub static TRACK_SETTINGS: Binding = Binding::one(
        keys::ENTER,
        KeyName::ENTER,
        legends::MSG_TRACK_SETTINGS_WHAT,
    );
    pub use crate::tables::keybindings::Page::UNDO;
    pub static VISUALIZER: Binding =
        Binding::one(keys::Z, KeyName::Z, legends::MSG_VISUALIZER_WHAT);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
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
        &TRACK_SETTINGS,
        &COPY_TRACK,
        &INSERT_TRACK,
        &CUT_TRACK,
        &DELETE_TRACK,
        &SCENE_SETTINGS,
        &SCENE_VIEW,
        &COPY_SCENE,
        &DELETE_SCENE,
        &ADD_CLIP,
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[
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
        &TRACK_SETTINGS,
        &COPY_TRACK,
        &INSERT_TRACK,
        &CUT_TRACK,
        &DELETE_TRACK,
        &SCENE_SETTINGS,
        &SCENE_VIEW,
        &COPY_SCENE,
        &DELETE_SCENE,
        &ADD_CLIP,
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
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ArrangePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}
