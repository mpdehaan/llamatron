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

/// The top bar's set's buttons, right after the set's file name, on every page: New, Import MIDI, Open, Save and
/// Export.
pub static TOP_BAR_SET: Bar = Bar::new(&[&[
    Command::NewSet,
    Command::ImportMidi,
    Command::Open,
    Command::Save,
    Command::Export,
]]);

/// The two parts of the top bar's song button: its main part, which opens the current song's settings page (the gear
/// in Arrange's corner too), and its ▾, which drops down the set's songs.
pub static TOP_BAR_SONG: Bar = Bar::new(&[&[Command::SongSettings, Command::Songs]]);

/// The top bar's buttons filling from its right, on every page: the glass's paint roller and the box's power key, then
/// those that play, in the corner.
pub static TOP_BAR: Bar = Bar::new(&[
    &[Command::GlassColor, Command::Power],
    &[Command::Play, Command::Stop, Command::Silence],
]);

/// The top bar's buttons after the song's, one for each mode of the sidebar, which opens and closes its list.
pub static TOP_BAR_LISTS: Bar = Bar::new(&[&SidebarMode::COMMANDS]);

/// The top bar's buttons from its left, after the set's file name: the set's buttons, the song's button's two parts, the
/// sidebar's lists', then those filling from its right.
pub const TOP_BAR_ORDER: [Bar; 4] = [TOP_BAR_SET, TOP_BAR_SONG, TOP_BAR_LISTS, TOP_BAR];

/// The squares at the bottom right of the glass, on every page: the keys list, then the one that shows and hides the
/// legend, in the corner.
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

/// The buttons under the set's page's Set tab: New, Open and Save, as the top bar's, and Save As, which opens the dialog
/// that Save opens.
pub static SET_PAGE_BUTTONS: Bar =
    Bar::new(&[&[Command::NewSet, Command::Open, Command::Save, Command::SaveAs]]);

/// The answers under a dialog that asks to confirm: YES, then NO.
pub static CONFIRM_BUTTONS: Bar = Bar::new(&[&[Command::Yes, Command::No]]);

/// The answers under a dialog about a file: Cancel, then the main button.
pub static CANCEL_FIRST_BUTTONS: Bar = Bar::new(&[&[Command::No, Command::Yes]]);

/// The buttons under the dialog that asks where a file is written: New folder at the left, then Cancel and the main
/// button.
pub static WRITE_FILE_BUTTONS: Bar =
    Bar::new(&[&[Command::NewFolder], &[Command::No, Command::Yes]]);

/// The answers of a person who leaves a set with changes that are not saved: saving it first and discarding its changes
/// at the left, then Cancel.
pub static UNSAVED_SET_BUTTONS: Bar =
    Bar::new(&[&[Command::Yes, Command::Discard], &[Command::No]]);

/// The buttons under a track's Instrument page: Preview pattern, or Preview words in its place, and Keyswitch map.
pub static INSTRUMENT_BUTTONS: Bar =
    Bar::new(&[&[Command::PreviewPattern, Command::PreviewWords, Command::KeyswitchMap]]);

/// The buttons at the foot of a plugin's settings on its track's Instrument page: Open, which opens the plugin's own
/// window.
pub static PLUGIN_BUTTONS: Bar = Bar::new(&[&[Command::OpenPlugin]]);

/// The buttons at the foot of a MIDI device's settings on its track's Instrument page: one that starts a new device,
/// one that saves the track's settings as the device, and one that deletes the device.
pub static MIDI_DEVICE_BUTTONS: Bar =
    Bar::new(&[&[Command::NewDevice, Command::SaveDevice, Command::DeleteDevice]]);

/// The button under the Latency of a MIDI device, which measures it.
pub static LATENCY_BUTTONS: Bar = Bar::new(&[&[Command::MeasureLatency]]);

/// The buttons under a page whose tab has none of its own: its item's, then its instrument's.
pub static PAGE_BUTTONS: [&Bar; 2] = [&ITEM_BUTTONS, &INSTRUMENT_BUTTONS];

/// The buttons under a page that stands for an item of a list, acting on that item alone (3439): Copy, under a page a
/// sidebar mode's row opened whose item its list copies, doing what the list's Copy does (3254, 3259); Delete, where
/// the page's item can be deleted, the song on the song's page included.
pub static ITEM_BUTTONS: Bar = Bar::new(&[&[Command::Copy, Command::Delete]]);
