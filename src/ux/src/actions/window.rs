// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's own actions, on every page: the program's (About, F3, opening Help on its About tab; Quit; and Power,
//! which turns the box's look off and on); the
//! set's (Open…, Save, and each kind of file the tracker's export offers, in its order and words; the gear opening and
//! closing the set's File/Global page, Export's dialog of those kinds,
//! the Song wizard, the current song's settings page and the dropdown of the set's songs); the song page's Save and Save
//! As, each asking first in the tracker's words, and the YES and NO that answer; a dialog's OK (ENTER or
//! Space, choosing the row under its cursor) and Cancel; the edits (Undo, Redo, and Cut and Paste,
//! which the menu bar shows as the system's own and the page passes on where no text box has the caret, each also
//! pressed with the tracker's X, C, V and Bksp: Copy and Delete act on the list's row the keys are on, Delete on the
//! item the page stands for, and all four on what Arrange's cursor is on); the top
//! bar's (Preview pattern, shown only where a pattern can be previewed; Play, which plays the song and never listens,
//! Listen standing in its place, by L alone, where the page has something of its own to listen to; Stop; Silence
//! everything); Help (F1), the keys list among its tabs; Back, closing one layer, and Back to Arrange, the top bar's
//! first button, closing every page over Arrange at once and greyed on Arrange; Focus area, which moves the keys between the page and the sidebar; and Jump,
//! which opens the page of what the cursor is on, as the tracker's J does, wherever there is one; and a digit, which
//! chooses the sidebar's mode icon of its place (1 top left), as a click does, wherever it types nothing; and Space on a
//! page's switch, which flips it as ENTER does. Undo and Redo step the set's history; until the window holds a set, Save
//! and Cut, Copy, Paste and Delete are greyed and an export asks only for its folder, which the status then names.

use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_NEW_SET_BUTTON, MSG_NO_BUTTON,
    MSG_SAVE_AS_BUTTON, MSG_YES_BUTTON,
};
use llamatron_strings::text::window::ActionTitle;

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::{
    applies_if, present_if, UiActionId, UiActionScope, UiActionStanding, UiUserAction,
};
use crate::description::details::UiTabId;
use crate::keys::chords::UiKeyChord;
use crate::subwindows::confirmation::UiAnswer;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::field_edit::UiFieldInput;
use crate::window::history::UiHistoryDirection;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

/// The tracker's export categories and its MIDI choices, by their place in its lists (`MSG_EXPORT_CATEGORIES`,
/// `MSG_MIDI_EXPORT_CHOICES`); PDF, the last category, is not offered.
const LIVE_SET: usize = 0;
const WAV: usize = 2;
const STEMS: usize = 0;
const MULTITRACK: usize = 1;
const CLIPS: usize = 2;
const GENERAL_MIDI: usize = 3;

/// An export, which asks the system's chooser for the folder it goes to.
const fn exported(id: UiActionId, title: &'static str) -> UiUserAction {
    UiUserAction::new(id, title, &[])
        .doing(|_, _| vec![UiEngineRequest::ChooseFile(UiFileChoice::ExportFolder)])
}

pub static ACTIONS: [UiUserAction; 41] = [
    UiUserAction::new(UiActionId::About, MSG_ABOUT_TITLE, &[UiKeyChord::F3]).doing(|window, _| {
        window.open_or_close_help(UiTabId::About);
        Vec::new()
    }),
    UiUserAction::new(UiActionId::Power, ActionTitle::POWER, &[]).doing(|window, _| {
        window.switch_power();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::Quit, PageName::QUIT, &[]).doing(|window, _| {
        window.quit();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::Open, ActionTitle::OPEN, &[UiKeyChord::CTRL_O]).doing(
        |window, _| {
            window.choose_file(UiFileChoice::Open);
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Save, PageName::SAVE, &[UiKeyChord::CTRL_S]).doing(
        |window, _| {
            window.save();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::NewSet, MSG_NEW_SET_BUTTON, &[]).doing(|window, _| {
        window.new_set();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::SaveAs, MSG_SAVE_AS_BUTTON, &[]).doing(|window, _| {
        window.choose_file(UiFileChoice::SaveAs);
        Vec::new()
    }),
    exported(UiActionId::ExportLiveSet, MSG_EXPORT_CATEGORIES[LIVE_SET]),
    exported(UiActionId::ExportStems, MSG_MIDI_EXPORT_CHOICES[STEMS]),
    exported(UiActionId::ExportMultitrack, MSG_MIDI_EXPORT_CHOICES[MULTITRACK]),
    exported(UiActionId::ExportClips, MSG_MIDI_EXPORT_CHOICES[CLIPS]),
    exported(UiActionId::ExportGeneralMidi, MSG_MIDI_EXPORT_CHOICES[GENERAL_MIDI]),
    exported(UiActionId::ExportWav, MSG_EXPORT_CATEGORIES[WAV]),
    UiUserAction::new(UiActionId::SetSettings, ActionTitle::FILE_SETTINGS, &[]).doing(
        |window, _| {
            window.open_or_close_set_settings();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Export, PageName::EXPORT, &[]).doing(|window, _| {
        window.open_export_picker();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::SongWizard, ActionTitle::SONG_WIZARD, &[]),
    UiUserAction::new(UiActionId::SongSettings, ActionTitle::SONG_SETTINGS, &[]).doing(
        |window, _| {
            window.open_song_settings();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Songs, PageName::SONGS, &[]).doing(|window, _| {
        window.open_songs_picker();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::Yes, MSG_YES_BUTTON, &[])
        .when(|window| present_if(window.has_confirmation()))
        .doing(|window, _| {
            window.answer(UiAnswer::Yes);
            Vec::new()
        }),
    UiUserAction::new(UiActionId::No, MSG_NO_BUTTON, &[])
        .when(|window| present_if(window.has_confirmation()))
        .doing(|window, _| {
            window.answer(UiAnswer::No);
            Vec::new()
        }),
    // Before Play, which Space presses elsewhere: in a dialog's list, Space chooses as ENTER does.
    UiUserAction::new(
        UiActionId::ChooseInDialog,
        ActionTitle::OK,
        &[UiKeyChord::ENTER, UiKeyChord::SPACE],
    )
    .when(|window| present_if(window.has_picker_dialog()))
    .doing(|window, _| window.choose_under_picker_cursor()),
    UiUserAction::new(UiActionId::Cancel, ActionTitle::CANCEL, &[])
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| {
            window.go_back();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::GlassColor, ActionTitle::GLASS_COLOR, &[]).doing(|window, _| {
        window.step_glass_color();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::ShowOrHideLegend, ActionTitle::LEGEND, &[]).doing(|window, _| {
        window.show_or_hide_legend();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::KeysList, ActionTitle::HELP, &[UiKeyChord::F1]).doing(
        |window, _| {
            window.open_or_close_help(UiTabId::KeyboardNavigation);
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Back, ActionTitle::BACK, &[UiKeyChord::ESCAPE])
        .when(|window| present_if(window.can_go_back()))
        .doing(|window, _| {
            window.go_back();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Jump, ActionTitle::JUMP, &[UiKeyChord::J])
        .when(|window| present_if(window.jump_target().is_some()))
        .doing(|window, _| {
            window.jump();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Undo, ActionTitle::UNDO, &[UiKeyChord::CTRL_Z]).doing(
        |window, _| {
            window.step_history(UiHistoryDirection::Undo);
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Redo, ActionTitle::REDO, &[UiKeyChord::CTRL_Y]).doing(
        |window, _| {
            window.step_history(UiHistoryDirection::Redo);
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Cut, ActionTitle::CUT, &[UiKeyChord::X])
        .when(|window| applies_if(window.can_edit_on_page(UiEdit::Cut)))
        .doing(|window, _| edit(window, UiEdit::Cut)),
    UiUserAction::new(UiActionId::Copy, ActionTitle::COPY, &[UiKeyChord::C])
        .when(|window| applies_if(window.can_copy() || window.can_edit_on_page(UiEdit::Copy)))
        .doing(|window, _| {
            if window.can_copy() {
                window.copy_row();
            } else {
                window.edit_on_page(UiEdit::Copy);
            }
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Paste, ActionTitle::PASTE, &[UiKeyChord::V])
        .when(|window| applies_if(window.can_edit_on_page(UiEdit::Paste)))
        .doing(|window, _| edit(window, UiEdit::Paste)),
    // Delete's key reaches it in a list or on what Arrange's cursor is on; on another page Backspace is the page's,
    // its Delete, of the item the page stands for, its button's and menu item's alone.
    UiUserAction {
        id: UiActionId::Delete,
        title: ActionTitle::DELETE,
        keys: &[UiKeyChord::BACKSPACE],
        applies: |window| {
            present_if(window.can_delete() || window.can_edit_on_page(UiEdit::Delete))
        },
        does: Some(|window, _| {
            if window.can_edit_on_page(UiEdit::Delete) {
                window.edit_on_page(UiEdit::Delete);
            } else {
                window.delete_row();
            }
            Vec::new()
        }),
        keyed: |window| {
            window.key_scope() != UiActionScope::Page || window.can_edit_on_page(UiEdit::Delete)
        },
    },
    UiUserAction::new(UiActionId::PreviewPattern, ActionTitle::PREVIEW_PATTERN, &[UiKeyChord::P])
        .when(|window| present_if(is_on_instrument_side(window))),
    // Before Play, which Space presses elsewhere: on a switch, Space flips it as ENTER does.
    UiUserAction::new(UiActionId::Toggle, ActionTitle::TOGGLE, &[UiKeyChord::SPACE])
        .when(|window| present_if(window.toggle_under_cursor().is_some()))
        .doing(|window, _| {
            if let Some(name) = window.toggle_under_cursor() {
                window.edit_field(name, UiFieldInput::Flip);
            }
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Play, ActionTitle::PLAY, &[UiKeyChord::SPACE])
        .when(|window| play_standing(window, UiActionId::Play))
        .doing(play),
    UiUserAction::new(UiActionId::Listen, ActionTitle::LISTEN, &[UiKeyChord::L])
        .when(|window| play_standing(window, UiActionId::Listen))
        .doing(listen),
    UiUserAction::new(UiActionId::Stop, ActionTitle::STOP, &[UiKeyChord::SPACE, UiKeyChord::L])
        .when(|window| applies_if(window.is_playing()))
        .doing(stop),
    UiUserAction::new(UiActionId::Silence, ActionTitle::SILENCE, &[UiKeyChord::CTRL_T])
        .doing(silence),
    UiUserAction::new(UiActionId::ChooseMode, ActionTitle::MODE, &UiKeyChord::ICON_DIGITS)
        .when(|window| present_if(window.can_choose_mode_by_digit()))
        .doing(|window, key| {
            let at = UiKeyChord::ICON_DIGITS.iter().position(|digit| Some(digit) == key);
            at.map(|at| window.choose_icon(at)).unwrap_or_default()
        }),
    UiUserAction::new(UiActionId::BackToArrange, ActionTitle::BACK_TO_ARRANGE, &[])
        .when(|window| applies_if(*window.page_address() != UiPageAddress::Arrange))
        .doing(|window, _| {
            window.show_arrange();
            Vec::new()
        }),
];

/// The standing of Play or of Listen: on a page that has something of its own to listen to, Listen stands in Play's
/// place; Play plays only from a scene, on Arrange or a scene's page, and is greyed on every other page, so that Space
/// starts nothing there (the user, 2026-12-14); lit while something plays.
fn play_standing(window: &UiWindow, action: UiActionId) -> UiActionStanding {
    let listens = window.is_listened_to();
    let is_from_a_scene =
        matches!(window.page_address(), UiPageAddress::Arrange | UiPageAddress::Scene { .. });
    if listens != (action == UiActionId::Listen) {
        UiActionStanding::Absent
    } else if window.is_playing() {
        UiActionStanding::Lit
    } else if action == UiActionId::Play && !is_from_a_scene {
        UiActionStanding::Greyed
    } else {
        UiActionStanding::Applies
    }
}

/// An edit of what the keys' cursor is on.
fn edit(window: &mut UiWindow, edit: UiEdit) -> Vec<UiEngineRequest> {
    window.edit_on_page(edit);
    Vec::new()
}

fn play(window: &mut UiWindow, _: Option<&UiKeyChord>) -> Vec<UiEngineRequest> {
    window.play();
    Vec::new()
}

fn listen(window: &mut UiWindow, _: Option<&UiKeyChord>) -> Vec<UiEngineRequest> {
    window.listen();
    Vec::new()
}

fn stop(window: &mut UiWindow, _: Option<&UiKeyChord>) -> Vec<UiEngineRequest> {
    window.stop();
    Vec::new()
}

fn silence(window: &mut UiWindow, _: Option<&UiKeyChord>) -> Vec<UiEngineRequest> {
    window.silence();
    Vec::new()
}
