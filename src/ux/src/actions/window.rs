// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's own actions, on every page, each with the Command key the menu bar shows it by where it has one: the
//! program's (About, F3, opening Help on its About tab; Quit; and Power, which turns the box off and quits); the
//! glass's (its color; Larger Type and Smaller Type, Control or Command with + and -, a size of its type up or down); the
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

use llamatron_session::input::key::Key;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_NEW_SET_BUTTON, MSG_NO_BUTTON,
    MSG_SAVE_AS_BUTTON, MSG_YES_BUTTON,
};
use llamatron_strings::text::legends::KeyName;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::{
    applies_if, present_if, UiActionId, UiActionScope, UiActionStanding, UiUserAction,
};
use crate::description::details::UiTabId;
use crate::subwindows::confirmation::UiAnswer;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::engine_request::UiFileChoice;
use crate::window::field_edit::UiFieldInput;
use crate::window::glass::UiTypeSizeStep;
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

/// The digits that choose the sidebar's mode icons, in their order.
pub const ICON_DIGITS: [Key; 6] = [
    Key::Character('1'),
    Key::Character('2'),
    Key::Character('3'),
    Key::Character('4'),
    Key::Character('5'),
    Key::Character('6'),
];

/// An export, which asks the system's chooser for the folder it goes to.
const fn exported(id: UiActionId, title: &'static str) -> UiUserAction {
    UiUserAction::new(id, title, &[])
        .doing(|window, _| window.choose_file(UiFileChoice::ExportFolder))
}

pub static ACTIONS: [UiUserAction; 42] = [
    UiUserAction::new(UiActionId::About, MSG_ABOUT_TITLE, &[Key::F3])
        .doing(|window, _| window.open_or_close_help(UiTabId::About)),
    UiUserAction::new(UiActionId::Power, ActionTitle::POWER, &[])
        .doing(|window, _| window.power_off()),
    UiUserAction::new(UiActionId::Quit, PageName::QUIT, &[Key::Command('q')])
        .doing(|window, _| window.quit()),
    UiUserAction::new(UiActionId::Open, ActionTitle::OPEN, &[Key::Control('o'), Key::Command('o')])
        .doing(|window, _| window.choose_file(UiFileChoice::Open)),
    UiUserAction::new(UiActionId::Save, PageName::SAVE, &[Key::Control('s'), Key::Command('s')])
        .doing(|window, _| window.save()),
    UiUserAction::new(UiActionId::NewSet, MSG_NEW_SET_BUTTON, &[Key::Command('n')])
        .doing(|window, _| window.new_set()),
    UiUserAction::new(UiActionId::SaveAs, MSG_SAVE_AS_BUTTON, &[])
        .doing(|window, _| window.ask_save_as()),
    exported(UiActionId::ExportLiveSet, MSG_EXPORT_CATEGORIES[LIVE_SET]),
    exported(UiActionId::ExportStems, MSG_MIDI_EXPORT_CHOICES[STEMS]),
    exported(UiActionId::ExportMultitrack, MSG_MIDI_EXPORT_CHOICES[MULTITRACK]),
    exported(UiActionId::ExportClips, MSG_MIDI_EXPORT_CHOICES[CLIPS]),
    exported(UiActionId::ExportGeneralMidi, MSG_MIDI_EXPORT_CHOICES[GENERAL_MIDI]),
    exported(UiActionId::ExportWav, MSG_EXPORT_CATEGORIES[WAV]),
    UiUserAction::new(UiActionId::SetSettings, ActionTitle::FILE_SETTINGS, &[])
        .doing(|window, _| window.open_or_close_set_settings()),
    UiUserAction::new(UiActionId::Export, PageName::EXPORT, &[])
        .doing(|window, _| window.open_export_picker()),
    UiUserAction::new(UiActionId::SongWizard, ActionTitle::SONG_WIZARD, &[]),
    UiUserAction::new(UiActionId::SongSettings, ActionTitle::SONG_SETTINGS, &[])
        .doing(|window, _| window.open_song_settings()),
    UiUserAction::new(UiActionId::Songs, PageName::SONGS, &[])
        .doing(|window, _| window.open_songs_picker()),
    UiUserAction::new(UiActionId::Yes, MSG_YES_BUTTON, &[])
        .when(|window| present_if(window.has_answer()))
        .doing(|window, _| window.answer(UiAnswer::Yes)),
    UiUserAction::new(UiActionId::No, MSG_NO_BUTTON, &[])
        .when(|window| present_if(window.has_answer()))
        .doing(|window, _| window.answer(UiAnswer::No)),
    // Before Play, which Space presses elsewhere: in a dialog's list, Space chooses as ENTER does.
    UiUserAction::new(UiActionId::ChooseInDialog, ActionTitle::OK, &[Key::Enter, Key::Space])
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| window.choose_under_picker_cursor()),
    UiUserAction::new(UiActionId::Cancel, ActionTitle::CANCEL, &[])
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| window.go_back()),
    UiUserAction::new(UiActionId::GlassColor, ActionTitle::GLASS_COLOR, &[])
        .doing(|window, _| window.step_glass_color()),
    UiUserAction::new(
        UiActionId::LargerType,
        ActionTitle::LARGER_TYPE,
        &[Key::Control('+'), Key::Command('+')],
    )
    .doing(|window, _| window.step_type_size(UiTypeSizeStep::Larger)),
    UiUserAction::new(
        UiActionId::SmallerType,
        ActionTitle::SMALLER_TYPE,
        &[Key::Control('-'), Key::Command('-')],
    )
    .doing(|window, _| window.step_type_size(UiTypeSizeStep::Smaller)),
    UiUserAction::new(UiActionId::KeysList, ActionTitle::HELP, &[Key::F1, Key::ShiftCommand('/')])
        .doing(|window, _| window.open_or_close_help(UiTabId::KeyboardNavigation)),
    UiUserAction::new(UiActionId::Back, ActionTitle::BACK, &[Key::Escape])
        .when(|window| present_if(window.can_go_back()))
        .doing(|window, _| window.go_back()),
    UiUserAction::new(UiActionId::Jump, ActionTitle::JUMP, &[Key::Character('j')])
        .when(|window| present_if(window.jump_target().is_some()))
        .doing(|window, _| window.jump()),
    UiUserAction::new(UiActionId::Undo, ActionTitle::UNDO, &[Key::Control('z'), Key::Command('z')])
        .doing(|window, _| window.step_history(UiHistoryDirection::Undo)),
    UiUserAction::new(
        UiActionId::Redo,
        ActionTitle::REDO,
        &[Key::Control('y'), Key::ShiftCommand('z')],
    )
    .doing(|window, _| window.step_history(UiHistoryDirection::Redo)),
    UiUserAction::new(UiActionId::Cut, ActionTitle::CUT, &[Key::Character('x')])
        .when(|window| applies_if(window.can_edit_on_page(UiEdit::Cut)))
        .doing(|window, _| window.edit_on_page(UiEdit::Cut)),
    UiUserAction::new(UiActionId::Copy, ActionTitle::COPY, &[Key::Character('c')])
        .when(|window| applies_if(window.can_copy() || window.can_edit_on_page(UiEdit::Copy)))
        .doing(|window, _| {
            if window.can_copy() {
                window.copy_row();
            } else {
                window.edit_on_page(UiEdit::Copy);
            }
        }),
    UiUserAction::new(UiActionId::Paste, ActionTitle::PASTE, &[Key::Character('v')])
        .when(|window| applies_if(window.can_edit_on_page(UiEdit::Paste)))
        .doing(|window, _| window.edit_on_page(UiEdit::Paste)),
    // Delete's key reaches it in a list or on what Arrange's cursor is on; on another page Backspace is the page's,
    // its Delete, of the item the page stands for, its button's and menu item's alone.
    UiUserAction {
        id: UiActionId::Delete,
        title: ActionTitle::DELETE,
        keys: &[Key::Backspace],
        keys_shown: None,
        applies: |window| {
            present_if(window.can_delete() || window.can_edit_on_page(UiEdit::Delete))
        },
        does: Some(|window, _| {
            if window.can_edit_on_page(UiEdit::Delete) {
                window.edit_on_page(UiEdit::Delete);
            } else {
                window.delete_row();
            }
        }),
        keyed: |window| {
            window.key_scope() != UiActionScope::Page || window.can_edit_on_page(UiEdit::Delete)
        },
    },
    UiUserAction::new(
        UiActionId::PreviewPattern,
        ActionTitle::PREVIEW_PATTERN,
        &[Key::Character('p')],
    )
    .when(|window| present_if(is_on_instrument_side(window))),
    // Before Play, which Space presses elsewhere: on a switch, Space flips it as ENTER does.
    UiUserAction::new(UiActionId::Toggle, ActionTitle::TOGGLE, &[Key::Space])
        .when(|window| present_if(window.toggle_under_cursor().is_some()))
        .doing(|window, _| {
            if let Some(name) = window.toggle_under_cursor() {
                window.edit_field(name, UiFieldInput::Flip);
            }
        }),
    UiUserAction::new(UiActionId::Play, ActionTitle::PLAY, &[Key::Space])
        .when(|window| play_standing(window, UiActionId::Play))
        .doing(|window, _| window.play()),
    UiUserAction::new(UiActionId::Listen, ActionTitle::LISTEN, &[Key::Character('l')])
        .when(|window| play_standing(window, UiActionId::Listen))
        .doing(|window, _| window.listen()),
    UiUserAction::new(UiActionId::Stop, ActionTitle::STOP, &[Key::Space, Key::Character('l')])
        .when(|window| applies_if(window.is_playing()))
        .doing(|window, _| window.stop()),
    UiUserAction::new(UiActionId::Silence, ActionTitle::SILENCE, &[Key::Control('t')])
        .doing(|window, _| window.silence()),
    UiUserAction::new(UiActionId::ChooseMode, ActionTitle::MODE, &ICON_DIGITS)
        .shown_as(KeyName::ONE_TO_SIX)
        .when(|window| present_if(window.can_choose_mode_by_digit()))
        .doing(|window, key| {
            let at = ICON_DIGITS.iter().position(|digit| Some(*digit) == key);
            if let Some(at) = at {
                window.choose_icon(at);
            }
        }),
    UiUserAction::new(UiActionId::BackToArrange, ActionTitle::BACK_TO_ARRANGE, &[])
        .when(|window| applies_if(*window.page_address() != UiPageAddress::Arrange))
        .doing(|window, _| window.show_arrange()),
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
