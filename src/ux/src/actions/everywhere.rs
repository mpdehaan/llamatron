// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person can do anywhere in the window: the program's menu (About, Quit), the File menu (Open…, Save, and
//! Export with a item for each kind of file the tracker's export offers, in its order and words), the Help menu (the
//! keys list), and Back. Until the window holds a set, Save is greyed and an export asks only for its folder, which
//! the info bar then names.

use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::labels::{PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES};
use llamatron_strings::text::window::{MSG_WINDOW_BACK, MSG_WINDOW_KEYS_LIST, MSG_WINDOW_OPEN};

use crate::actions::{
    applies_if, greyed_everywhere, on_page, ActionId, ActionPlace, ActionStanding, MenuPlace,
    MenuShortcut, ShortcutKey, UserAction,
};
use crate::keys::chords::{KEY_CTRL_O, KEY_CTRL_S, KEY_ESCAPE, KEY_F1, KEY_F3};
use crate::subwindows::keys_list::keys_list;
use crate::window::engine_request::{EngineRequest, FileChoice};
use crate::window::UxWindow;

/// The tracker's export categories and its MIDI choices, by their place in its lists (`MSG_EXPORT_CATEGORIES`,
/// `MSG_MIDI_EXPORT_CHOICES`); PDF, the last category, is not offered.
const LIVE_SET: usize = 0;
const WAV: usize = 2;
const STEMS: usize = 0;
const MULTITRACK: usize = 1;
const CLIPS: usize = 2;
const GENERAL_MIDI: usize = 3;

const fn exported(id: ActionId, title: &'static str, menu: MenuPlace) -> UserAction {
    UserAction::new(id, title, &[], ActionPlace::Menu(menu, None)).doing(choose_export_folder)
}

pub static ACTIONS: [UserAction; 12] = [
    UserAction::new(
        ActionId::About,
        MSG_ABOUT_TITLE,
        &[KEY_F3],
        ActionPlace::Menu(MenuPlace::App, Some(MenuShortcut::alone(ShortcutKey::F3))),
    )
    .doing(|_| vec![EngineRequest::ShowAbout]),
    UserAction::new(
        ActionId::Quit,
        PageName::QUIT,
        &[],
        ActionPlace::Menu(MenuPlace::App, Some(MenuShortcut::command(ShortcutKey::Q))),
    )
    .doing(|_| vec![EngineRequest::Quit]),
    UserAction::new(
        ActionId::Open,
        MSG_WINDOW_OPEN,
        &[KEY_CTRL_O],
        ActionPlace::Menu(MenuPlace::File, Some(MenuShortcut::command(ShortcutKey::O))),
    )
    .doing(|_| vec![EngineRequest::ChooseFile(FileChoice::Open)]),
    UserAction::new(
        ActionId::Save,
        PageName::SAVE,
        &[KEY_CTRL_S],
        ActionPlace::Menu(MenuPlace::File, Some(MenuShortcut::command(ShortcutKey::S))),
    )
    .when(greyed_everywhere),
    exported(ActionId::ExportLiveSet, MSG_EXPORT_CATEGORIES[LIVE_SET], MenuPlace::Export),
    exported(ActionId::ExportStems, MSG_MIDI_EXPORT_CHOICES[STEMS], MenuPlace::ExportMidi),
    exported(
        ActionId::ExportMultitrack,
        MSG_MIDI_EXPORT_CHOICES[MULTITRACK],
        MenuPlace::ExportMidi,
    ),
    exported(ActionId::ExportClips, MSG_MIDI_EXPORT_CHOICES[CLIPS], MenuPlace::ExportMidi),
    exported(
        ActionId::ExportGeneralMidi,
        MSG_MIDI_EXPORT_CHOICES[GENERAL_MIDI],
        MenuPlace::ExportMidi,
    ),
    exported(ActionId::ExportWav, MSG_EXPORT_CATEGORIES[WAV], MenuPlace::Export),
    UserAction::new(
        ActionId::KeysList,
        MSG_WINDOW_KEYS_LIST,
        &[KEY_F1],
        ActionPlace::Menu(MenuPlace::Help, Some(MenuShortcut::shifted_command(ShortcutKey::Slash))),
    )
    .when(|window| applies_if(!window.has_subwindow()))
    .doing(open_keys_list),
    UserAction::new(ActionId::Back, MSG_WINDOW_BACK, &[KEY_ESCAPE], ActionPlace::KeyAlone)
        .when(|window| on_page(window.can_go_back(), ActionStanding::Applies))
        .doing(|window| {
            window.go_back();
            Vec::new()
        }),
];

/// The system's chooser, asked for the folder an export goes to.
fn choose_export_folder(_: &mut UxWindow) -> Vec<EngineRequest> {
    vec![EngineRequest::ChooseFile(FileChoice::ExportFolder)]
}

/// The keys list, over the page whose keys it lists.
fn open_keys_list(window: &mut UxWindow) -> Vec<EngineRequest> {
    let list = keys_list(window);
    window.open_subwindow(list);
    Vec::new()
}
