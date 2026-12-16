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

use llamatron_model::commands::command::Command;
use llamatron_session::commands::keys::ICON_DIGITS;
use llamatron_session::navigation::page_address::PageAddress;

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::{applies_if, present_if, UiActionScope, UiActionStanding, UiUserAction};
use crate::description::details::UiTabId;
use crate::subwindows::confirmation::UiAnswer;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::engine_request::UiFileChoice;
use crate::window::field_edit::UiFieldInput;
use crate::window::glass::UiTypeSizeStep;
use crate::window::history::UiHistoryDirection;
use crate::window::UiWindow;

/// An export of a kind, which asks the system's chooser for the folder it goes to.
const fn exported(command: Command) -> UiUserAction {
    UiUserAction::new(command).doing(|window, _| window.choose_file(UiFileChoice::ExportFolder))
}

pub static ACTIONS: [UiUserAction; 42] = [
    UiUserAction::new(Command::About).doing(|window, _| window.open_or_close_help(UiTabId::About)),
    UiUserAction::new(Command::Power).doing(|window, _| window.power_off()),
    UiUserAction::new(Command::Quit).doing(|window, _| window.quit()),
    UiUserAction::new(Command::Open).doing(|window, _| window.choose_file(UiFileChoice::Open)),
    UiUserAction::new(Command::Save).doing(|window, _| window.save()),
    UiUserAction::new(Command::NewSet).doing(|window, _| window.new_set()),
    UiUserAction::new(Command::SaveAs).doing(|window, _| window.ask_save_as()),
    exported(Command::ExportLiveSet),
    exported(Command::ExportStems),
    exported(Command::ExportMultitrack),
    exported(Command::ExportClips),
    exported(Command::ExportGeneralMidi),
    exported(Command::ExportWav),
    UiUserAction::new(Command::SetSettings).doing(|window, _| window.open_or_close_set_settings()),
    UiUserAction::new(Command::Export).doing(|window, _| window.choose_export()),
    UiUserAction::new(Command::SongWizard),
    UiUserAction::new(Command::SongSettings).doing(|window, _| window.open_song_settings()),
    UiUserAction::new(Command::Songs).doing(|window, _| window.open_songs_picker()),
    UiUserAction::new(Command::Yes)
        .when(|window| present_if(window.has_answer()))
        .doing(|window, _| window.answer(UiAnswer::Yes)),
    UiUserAction::new(Command::No)
        .when(|window| present_if(window.has_answer()))
        .doing(|window, _| window.answer(UiAnswer::No)),
    // Before Play, which Space presses elsewhere: in a dialog's list, Space chooses as ENTER does.
    UiUserAction::new(Command::ChooseInDialog)
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| window.choose_under_picker_cursor()),
    UiUserAction::new(Command::Cancel)
        .when(|window| present_if(window.has_picker_dialog()))
        .doing(|window, _| window.escape()),
    UiUserAction::new(Command::GlassColor).doing(|window, _| window.step_glass_color()),
    UiUserAction::new(Command::LargerType)
        .doing(|window, _| window.step_type_size(UiTypeSizeStep::Larger)),
    UiUserAction::new(Command::SmallerType)
        .doing(|window, _| window.step_type_size(UiTypeSizeStep::Smaller)),
    UiUserAction::new(Command::KeysList)
        .doing(|window, _| window.open_or_close_help(UiTabId::KeyboardNavigation)),
    UiUserAction::new(Command::Back)
        .when(|window| present_if(window.can_go_back()))
        .doing(|window, _| window.escape()),
    UiUserAction::new(Command::Jump)
        .when(|window| present_if(window.jump_target().is_some()))
        .doing(|window, _| window.jump()),
    UiUserAction::new(Command::Undo)
        .doing(|window, _| window.step_history(UiHistoryDirection::Undo)),
    UiUserAction::new(Command::Redo)
        .doing(|window, _| window.step_history(UiHistoryDirection::Redo)),
    UiUserAction::new(Command::Cut)
        .when(|window| applies_if(window.can_edit_on_page(UiEdit::Cut)))
        .doing(|window, _| window.edit_on_page(UiEdit::Cut)),
    UiUserAction::new(Command::Copy)
        .when(|window| applies_if(window.can_copy() || window.can_edit_on_page(UiEdit::Copy)))
        .doing(|window, _| {
            if window.can_copy() {
                window.copy_row();
            } else {
                window.edit_on_page(UiEdit::Copy);
            }
        }),
    UiUserAction::new(Command::Paste)
        .when(|window| applies_if(window.can_edit_on_page(UiEdit::Paste)))
        .doing(|window, _| window.edit_on_page(UiEdit::Paste)),
    // Delete's key reaches it in a list or on what Arrange's cursor is on; on another page Backspace is the page's,
    // its Delete, of the item the page stands for, its button's and menu item's alone.
    UiUserAction {
        command: Command::Delete,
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
    UiUserAction::new(Command::PreviewPattern)
        .when(|window| present_if(is_on_instrument_side(window))),
    // Before Play, which Space presses elsewhere: on a switch, Space flips it as ENTER does.
    UiUserAction::new(Command::Toggle)
        .when(|window| present_if(window.toggle_under_cursor().is_some()))
        .doing(|window, _| {
            if let Some(name) = window.toggle_under_cursor() {
                window.edit_field(name, UiFieldInput::Flip);
            }
        }),
    UiUserAction::new(Command::Play)
        .when(|window| play_standing(window, Command::Play))
        .doing(|window, _| window.play()),
    UiUserAction::new(Command::Listen)
        .when(|window| play_standing(window, Command::Listen))
        .doing(|window, _| window.listen()),
    UiUserAction::new(Command::Stop)
        .when(|window| applies_if(window.is_playing()))
        .doing(|window, _| window.stop()),
    UiUserAction::new(Command::Silence).doing(|window, _| window.silence()),
    UiUserAction::new(Command::ChooseMode)
        .when(|window| present_if(window.can_choose_mode_by_digit()))
        .doing(|window, key| {
            let at = ICON_DIGITS.iter().position(|digit| Some(*digit) == key);
            if let Some(at) = at {
                window.choose_icon(at);
            }
        }),
    UiUserAction::new(Command::BackToArrange)
        .when(|window| applies_if(*window.page_address() != PageAddress::Arrange))
        .doing(|window, _| window.show_arrange()),
];

/// The standing of Play or of Listen: on a page that has something of its own to listen to, Listen stands in Play's
/// place; Play plays only from a scene, on Arrange or a scene's page, and is greyed on every other page, so that Space
/// starts nothing there (the user, 2026-12-14); lit while something plays.
fn play_standing(window: &UiWindow, action: Command) -> UiActionStanding {
    let listens = window.is_listened_to();
    let is_from_a_scene =
        matches!(window.page_address(), PageAddress::Arrange | PageAddress::Scene { .. });
    if listens != (action == Command::Listen) {
        UiActionStanding::Absent
    } else if window.is_playing() {
        UiActionStanding::Lit
    } else if action == Command::Play && !is_from_a_scene {
        UiActionStanding::Greyed
    } else {
        UiActionStanding::Applies
    }
}
