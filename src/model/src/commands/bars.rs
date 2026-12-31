// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every bar of buttons, as the user's decisions name them (`FRONT_END.md`, 1118 A, 1123, 1120 A, 1158): each its
//! commands in order, group by group, a gap before each group after the first. A button shows where its command is not
//! hidden; a command no bar and no menu lists is a key alone, as every page's own command is but a pattern's view
//! switch.

use llamatron_core::editing::listing::ListActionKind;

use crate::commands::availability::Fact;
use crate::commands::command::Command;
use crate::pages::sidebar_modes::SidebarMode;

/// A bar of buttons: its commands in order, group by group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    groups: &'static [&'static [Command]],
}

impl Bar {
    /// A bar of groups of commands, in order.
    const fn new(groups: &'static [&'static [Command]]) -> Bar {
        Bar { groups }
    }

    /// The bar's groups of commands, in order.
    pub fn groups(self) -> &'static [&'static [Command]] {
        self.groups
    }

    /// Every command of the bar, in order.
    pub fn commands(self) -> impl Iterator<Item = Command> {
        self.groups.iter().flat_map(|group| group.iter().copied())
    }
}

pub static TOP_BAR_SET: Bar = Bar::new(&[&[Command::NewSet, Command::Open]]);

/// Joined to the set's file name, which comes before it.
pub static TOP_BAR_SAVE: Bar = Bar::new(&[&[Command::Save]]);

pub static TOP_BAR_GLOBAL: Bar = Bar::new(&[&[Command::GlobalSettings]]);

pub static TOP_BAR_FILES: Bar = Bar::new(&[&[Command::ImportMidi, Command::Export]]);

pub static TOP_BAR_SONG: Bar =
    Bar::new(&[&[Command::SongSettings, Command::Songs, Command::Tempo]]);

pub static TOP_BAR_LISTS: Bar = Bar::new(&[&SidebarMode::COMMANDS]);

pub static TOP_BAR_PROGRAM: Bar = Bar::new(&[&[Command::GlassColor, Command::Power]]);

pub static TOP_BAR_PLAY: Bar = Bar::new(&[&[Command::Play, Command::Stop, Command::Silence]]);

/// The top bar's buttons, on every page, from its left.
pub const TOP_BAR_ORDER: [Bar; 8] = [
    TOP_BAR_SET,
    TOP_BAR_SAVE,
    TOP_BAR_GLOBAL,
    TOP_BAR_FILES,
    TOP_BAR_SONG,
    TOP_BAR_LISTS,
    TOP_BAR_PROGRAM,
    TOP_BAR_PLAY,
];

/// The squares at the right end of the context bar, on every page: the keys list, and under it the one that shows and
/// hides the legend.
pub static LEGEND_BUTTONS: Bar = Bar::new(&[&[Command::KeysList, Command::Legend]]);

/// The sidebar's foot's, each shown in the modes it belongs to: Add first, in every mode whose list adds; Copy, in
/// every mode whose list copies, dimmed where the row under the cursor cannot be copied; the Patterns mode's Add
/// Group; and Delete, where the row under the cursor can be deleted. The list has no row that adds: the foot's Add
/// alone does (the user, 2026-12-18).
pub static SIDEBAR_FOOT: Bar =
    Bar::new(&[&[Command::Add, Command::Copy, Command::AddGroup, Command::Delete]]);

/// A button that edits one item of a list, which acts on its own region's item wherever the keys are (3439): the
/// sidebar's foot's on the list's row under its cursor, a page's on what the page shows. Its command, the list's edit
/// it is, and the fact its availability reads, which holds where that item takes the edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemEdit {
    pub command: Command,
    pub kind: ListActionKind,
    pub fact: Fact,
}

/// The buttons that edit one item: on the sidebar's foot each shown only in the modes whose list offers its edit
/// (5102, 5103), under a page only where the page's item takes it.
pub static ITEM_EDITS: [ItemEdit; 2] = [
    ItemEdit { command: Command::Copy, kind: ListActionKind::Copy, fact: Fact::CanCopy },
    ItemEdit { command: Command::Delete, kind: ListActionKind::Delete, fact: Fact::CanDelete },
];

/// The buttons under a dialog's list that chooses, such as Export's: OK, then Cancel.
pub static DIALOG_BUTTONS: Bar = Bar::new(&[&[Command::ChooseInDialog, Command::Cancel]]);

/// The buttons under a notice, a titled refusal included: OK, which closes it as ESC does (2860 B).
pub static NOTICE_BUTTONS: Bar = Bar::new(&[&[Command::CloseNotice]]);

/// The button under an export's progress: Cancel, which cancels it as ESC does.
pub static PROGRESS_BUTTONS: Bar = Bar::new(&[&[Command::Cancel]]);

/// The answers under a dialog that asks to confirm: YES, then NO.
pub static CONFIRM_BUTTONS: Bar = Bar::new(&[&[Command::Yes, Command::No]]);

/// The answers under a dialog about a file: Cancel, then the main button.
pub static CANCEL_FIRST_BUTTONS: Bar = Bar::new(&[&[Command::No, Command::Yes]]);

/// The buttons under the dialog that asks where a file is written: New folder at the left, then Cancel and the main
/// button.
pub static WRITE_FILE_BUTTONS: Bar =
    Bar::new(&[&[Command::NewFolder], &[Command::No, Command::Yes]]);

/// The buttons at the foot of a plugin's settings: Open, which opens the plugin's own window.
pub static PLUGIN_BUTTONS: Bar = Bar::new(&[&[Command::OpenPlugin]]);

/// The buttons at the foot of a MIDI device's settings: one that starts a new device, one that saves the track's
/// settings as the device, and one that deletes the device.
pub static MIDI_DEVICE_BUTTONS: Bar =
    Bar::new(&[&[Command::NewDevice, Command::SaveDevice, Command::DeleteDevice]]);

/// The button under the Latency of a MIDI device, which measures it.
pub static LATENCY_BUTTONS: Bar = Bar::new(&[&[Command::MeasureLatency]]);

/// Each group of these is a row of its own, and Preview words, which few instruments have, is the last of all, so that
/// the others are at the same places on every track.
pub static TRACK_TAB_ROW: Bar = Bar::new(&[
    &[Command::Settings, Command::MidiCcs, Command::Chords, Command::Arp],
    &[
        Command::Style,
        Command::Timing,
        Command::Phrasing,
        Command::KeyswitchMap,
        Command::PreviewWords,
    ],
]);

pub static SCENE_TAB_ROW: Bar =
    Bar::new(&[&[Command::Settings, Command::Fades, Command::ResetDraws]]);

/// Each button that opens a window of the clip, then the two marks of the global MIDI Input.
pub static CLIP_TAB_ROW: Bar = Bar::new(&[
    &[
        Command::Fades,
        Command::Chords,
        Command::Arp,
        Command::Style,
        Command::Phrasing,
        Command::Timing,
    ],
    &[Command::MidiRecording, Command::AuditionNotes],
]);

pub static PATTERN_TAB_ROW: Bar =
    Bar::new(&[&[Command::Details], &[Command::MidiRecording, Command::AuditionNotes]]);

/// The button after a clip's row of patterns, which opens the settings of the pattern chosen in it.
pub static CLIP_PATTERN_BUTTONS: Bar = Bar::new(&[&[Command::Details]]);

/// The buttons under a page that names none of its own.
pub static PAGE_BUTTONS: [&Bar; 1] = [&ITEM_BUTTONS];

/// The buttons under a page that stands for an item of a list, acting on that item alone (3439): Copy, under a page a
/// sidebar mode's row opened whose item its list copies, doing what the list's Copy does (3254, 3259); Delete, where
/// the page's item can be deleted.
pub static ITEM_BUTTONS: Bar = Bar::new(&[&[Command::Copy, Command::Delete]]);
