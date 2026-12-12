// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's own actions, on every page: the program's (About, F3, opening Help on its About tab, and Quit); the
//! set's (Open…, Save, and each kind of file the tracker's export offers, in its order and words; the gear opening and
//! closing the set's File/Global page, Export's dialog of those kinds,
//! the Song wizard, the current song's settings page and the dropdown of the set's songs); the song page's Save, Save
//! As and Delete, each asking first in the tracker's words, and the YES and NO that answer; a dialog's OK (ENTER or
//! Space, choosing the row under its cursor) and Cancel; the edits (Undo, Redo, and Cut, Copy, Paste and Delete,
//! which the menu bar shows as the system's own and the page passes on where no text box has the caret); the top
//! bar's (Preview pattern, shown only where a pattern can be previewed; Play, which is Listen where the page has something of its own to listen to; Stop; Silence
//! everything); Help (F1), the keys list among its tabs; Back; Focus area, which moves the keys between the page and the sidebar; and Jump,
//! which opens the page of what the cursor is on, as the tracker's J does, wherever there is one; and a digit, which
//! chooses the sidebar's mode icon of its place (1 top left), as a click does, wherever it types nothing. Until the window holds a set, Save and the edits are greyed and an export
//! asks only for its folder, which the info bar then names.

use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_NO_BUTTON, MSG_SAVE_AS_BUTTON,
    MSG_YES_BUTTON,
};
use llamatron_strings::text::window::ActionTitle;

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::{
    applies_if, greyed_everywhere, present_if, ActionId, ActionStanding, UserAction,
};
use crate::description::details::TabId;
use crate::keys::chords::KeyChord;
use crate::subwindows::confirmation::{Answer, Confirmation};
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

/// An export, which asks the system's chooser for the folder it goes to.
const fn exported(id: ActionId, title: &'static str) -> UserAction {
    UserAction::new(id, title, &[])
        .doing(|_, _| vec![EngineRequest::ChooseFile(FileChoice::ExportFolder)])
}

pub static ACTIONS: [UserAction; 38] = [
    UserAction::new(ActionId::About, MSG_ABOUT_TITLE, &[KeyChord::F3]).doing(|window, _| {
        window.open_or_close_help(TabId::About);
        Vec::new()
    }),
    UserAction::new(ActionId::Quit, PageName::QUIT, &[]).doing(|_, _| vec![EngineRequest::Quit]),
    UserAction::new(ActionId::Open, ActionTitle::OPEN, &[KeyChord::CTRL_O])
        .doing(|_, _| vec![EngineRequest::ChooseFile(FileChoice::Open)]),
    UserAction::new(ActionId::Save, PageName::SAVE, &[KeyChord::CTRL_S]).when(greyed_everywhere),
    exported(ActionId::ExportLiveSet, MSG_EXPORT_CATEGORIES[LIVE_SET]),
    exported(ActionId::ExportStems, MSG_MIDI_EXPORT_CHOICES[STEMS]),
    exported(ActionId::ExportMultitrack, MSG_MIDI_EXPORT_CHOICES[MULTITRACK]),
    exported(ActionId::ExportClips, MSG_MIDI_EXPORT_CHOICES[CLIPS]),
    exported(ActionId::ExportGeneralMidi, MSG_MIDI_EXPORT_CHOICES[GENERAL_MIDI]),
    exported(ActionId::ExportWav, MSG_EXPORT_CATEGORIES[WAV]),
    UserAction::new(ActionId::SetSettings, ActionTitle::FILE_SETTINGS, &[]).doing(|window, _| {
        window.open_or_close_set_settings();
        Vec::new()
    }),
    UserAction::new(ActionId::Export, PageName::EXPORT, &[]).doing(|window, _| {
        window.open_export_picker();
        Vec::new()
    }),
    UserAction::new(ActionId::SongWizard, ActionTitle::SONG_WIZARD, &[]),
    UserAction::new(ActionId::SongSettings, ActionTitle::SONG_SETTINGS, &[]).doing(|window, _| {
        window.open_song_settings();
        Vec::new()
    }),
    UserAction::new(ActionId::Songs, PageName::SONGS, &[]).doing(|window, _| {
        window.open_songs_picker();
        Vec::new()
    }),
    UserAction::new(ActionId::SaveSong, PageName::SAVE, &[])
        .when(|window| present_if(window.is_on_song_page()))
        .doing(|window, _| {
            window.confirm(Confirmation::save(window));
            Vec::new()
        }),
    UserAction::new(ActionId::SaveSongAs, MSG_SAVE_AS_BUTTON, &[])
        .when(|window| present_if(window.is_on_song_page()))
        .doing(|window, _| {
            window.confirm(Confirmation::save_as(window));
            Vec::new()
        }),
    UserAction::new(ActionId::DeleteSong, ActionTitle::DELETE, &[])
        .when(|window| present_if(window.is_on_song_page()))
        .doing(|window, _| {
            window.confirm_delete_song();
            Vec::new()
        }),
    UserAction::new(ActionId::Yes, MSG_YES_BUTTON, &[])
        .when(|window| present_if(window.has_confirmation()))
        .doing(|window, _| {
            window.answer(Answer::Yes);
            Vec::new()
        }),
    UserAction::new(ActionId::No, MSG_NO_BUTTON, &[])
        .when(|window| present_if(window.has_confirmation()))
        .doing(|window, _| {
            window.answer(Answer::No);
            Vec::new()
        }),
    // Before Play, which Space presses elsewhere: in a dialog's list, Space chooses as ENTER does.
    UserAction::new(ActionId::ChooseInDialog, ActionTitle::OK, &[KeyChord::ENTER, KeyChord::SPACE])
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| window.choose_under_picker_cursor()),
    UserAction::new(ActionId::Cancel, ActionTitle::CANCEL, &[])
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| {
            window.go_back();
            Vec::new()
        }),
    UserAction::new(ActionId::KeysList, ActionTitle::HELP, &[KeyChord::F1]).doing(|window, _| {
        window.open_or_close_help(TabId::KeyboardNavigation);
        Vec::new()
    }),
    UserAction::new(ActionId::Back, ActionTitle::BACK, &[KeyChord::ESCAPE])
        .when(|window| present_if(window.can_go_back()))
        .doing(|window, _| {
            window.go_back();
            Vec::new()
        }),
    // Shift+Tab, the user's own choice of key (1238 B), over the tracker's rule that no binding uses Shift.
    UserAction::new(ActionId::FocusArea, ActionTitle::FOCUS_AREA, &[KeyChord::SHIFT_TAB])
        .when(|window| applies_if(!window.has_subwindow()))
        .doing(|window, _| {
            window.move_keys_between_areas();
            Vec::new()
        }),
    UserAction::new(ActionId::Jump, ActionTitle::JUMP, &[KeyChord::J])
        .when(|window| present_if(window.jump_target().is_some()))
        .doing(|window, _| {
            window.jump();
            Vec::new()
        }),
    UserAction::new(ActionId::Undo, ActionTitle::UNDO, &[KeyChord::CTRL_Z]).when(greyed_everywhere),
    UserAction::new(ActionId::Redo, ActionTitle::REDO, &[KeyChord::CTRL_Y]).when(greyed_everywhere),
    UserAction::new(ActionId::Cut, ActionTitle::CUT, &[]).when(greyed_everywhere),
    UserAction::new(ActionId::Copy, ActionTitle::COPY, &[]).when(greyed_everywhere),
    UserAction::new(ActionId::Paste, ActionTitle::PASTE, &[]).when(greyed_everywhere),
    UserAction::new(ActionId::Delete, ActionTitle::DELETE, &[]).when(greyed_everywhere),
    UserAction::new(ActionId::PreviewPattern, ActionTitle::PREVIEW_PATTERN, &[KeyChord::P])
        .when(|window| present_if(is_on_instrument_side(window))),
    UserAction::new(ActionId::Play, ActionTitle::PLAY, &[KeyChord::SPACE])
        .when(|window| play_standing(window, ActionId::Play))
        .doing(play),
    UserAction::new(ActionId::Listen, ActionTitle::LISTEN, &[KeyChord::L])
        .when(|window| play_standing(window, ActionId::Listen))
        .doing(play),
    UserAction::new(ActionId::Stop, ActionTitle::STOP, &[KeyChord::SPACE, KeyChord::L])
        .when(|window| applies_if(window.is_playing()))
        .doing(stop),
    UserAction::new(ActionId::Silence, ActionTitle::SILENCE, &[KeyChord::CTRL_T]).doing(stop),
    UserAction::new(ActionId::ChooseMode, ActionTitle::MODE, &KeyChord::ICON_DIGITS)
        .when(|window| present_if(window.can_choose_mode_by_digit()))
        .doing(|window, key| {
            let at = KeyChord::ICON_DIGITS.iter().position(|digit| Some(digit) == key);
            at.map(|at| window.choose_icon(at)).unwrap_or_default()
        }),
];

/// The standing of Play or of Listen: on a page that has something of its own to listen to, Listen stands in Play's
/// place; lit while something plays.
fn play_standing(window: &UxWindow, action: ActionId) -> ActionStanding {
    let listens = window.page_address().is_listened_to();
    if listens != (action == ActionId::Listen) {
        ActionStanding::Absent
    } else if window.is_playing() {
        ActionStanding::Lit
    } else {
        ActionStanding::Applies
    }
}

fn play(window: &mut UxWindow, _: Option<&KeyChord>) -> Vec<EngineRequest> {
    window.play();
    Vec::new()
}

fn stop(window: &mut UxWindow, _: Option<&KeyChord>) -> Vec<EngineRequest> {
    window.stop();
    Vec::new()
}
