// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every bar of buttons, as the user's decisions name them (`FRONT_END.md`, 1118 A, 1123, 1120 A, 1158): each its
//! commands in order, group by group, a gap before each group after the first. A button shows where its command is not
//! hidden; a command no bar and no menu lists is a key alone, as every page's own command is but a pattern's view
//! switch. The top bar's parts also stand in the order they leave it as the window narrows.

use llamatron_core::editing::listing::ListActionKind;

use crate::commands::availability::Fact;
use crate::commands::command::Command;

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

/// The top bar's first buttons, before the set's file name, on every page: Back to Arrange, greyed on Arrange, then
/// Back, greyed where ESC does nothing.
pub static TOP_BAR_ARRANGE: Bar = Bar::new(&[&[Command::BackToArrange, Command::Back]]);

/// The top bar's set's buttons, right after the set's file name, on every page: Open, Import MIDI, Save, the set's
/// File/Global page and Export.
pub static TOP_BAR_SET: Bar = Bar::new(&[&[
    Command::Open,
    Command::ImportMidi,
    Command::Save,
    Command::SetSettings,
    Command::Export,
]]);

/// The two parts of the top bar's song button: its main part, which opens the current song's settings page (the gear
/// in Arrange's corner too), and its ▾, which drops down the set's songs.
pub static TOP_BAR_SONG: Bar = Bar::new(&[&[Command::SongSettings, Command::Songs]]);

/// The Song wizard's button, after the song's button, on every page.
pub static TOP_BAR_WIZARD: Bar = Bar::new(&[&[Command::SongWizard]]);

/// The top bar's buttons filling from its right, before the clock, on every page: those that play, then the glass's
/// paint roller, the keys list and the box's power key, the bar's last.
pub static TOP_BAR: Bar = Bar::new(&[
    &[
        Command::PreviewPattern,
        Command::PreviewWords,
        Command::Play,
        Command::Stop,
        Command::Silence,
    ],
    &[Command::GlassColor, Command::KeysList, Command::Power],
]);

/// The top bar's buttons from its left, after the sidebar's mode keys: Back to Arrange, then after the set's file name
/// the set's buttons, the song's button's two parts, the Song wizard, then those filling from its right.
pub const TOP_BAR_ORDER: [Bar; 5] =
    [TOP_BAR_ARRANGE, TOP_BAR_SET, TOP_BAR_SONG, TOP_BAR_WIZARD, TOP_BAR];

/// A part of the top bar that leaves it as the window narrows: the stripe in the page's color, or a command's button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
#[cfg_attr(feature = "typescript", serde(tag = "kind"))]
pub enum TopBarPart {
    Stripe,
    Button { command: Command },
}

/// The top bar's parts in the order they leave it as the window narrows, the parts of one place leaving together; a
/// part leaves only while the bar does not fit, and every button's key still works (the user, 2026-12-18): the stripe,
/// the power button, the paint roller, Back to Arrange, Back, the set's File/Global page, the song's button whole, the
/// Song wizard, Import MIDI.
pub static TOP_BAR_LEAVING: [&[TopBarPart]; 9] = [
    &[TopBarPart::Stripe],
    &[TopBarPart::Button { command: Command::Power }],
    &[TopBarPart::Button { command: Command::GlassColor }],
    &[TopBarPart::Button { command: Command::BackToArrange }],
    &[TopBarPart::Button { command: Command::Back }],
    &[TopBarPart::Button { command: Command::SetSettings }],
    &[
        TopBarPart::Button { command: Command::SongSettings },
        TopBarPart::Button { command: Command::Songs },
    ],
    &[TopBarPart::Button { command: Command::SongWizard }],
    &[TopBarPart::Button { command: Command::ImportMidi }],
];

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

/// The buttons under the set's page's Set tab, as the text UI's File page has them: New, Open and Save, as the top
/// bar's, and Save As (the user, 2026-12-14).
pub static SET_PAGE_BUTTONS: Bar =
    Bar::new(&[&[Command::NewSet, Command::Open, Command::Save, Command::SaveAs]]);

/// The answers under a dialog that asks to confirm: YES, then NO.
pub static CONFIRM_BUTTONS: Bar = Bar::new(&[&[Command::Yes, Command::No]]);

/// The answers under a dialog that edits a thing it can delete: the first saves it, and the last leaves it as it was.
pub static EDIT_BUTTONS: Bar = Bar::new(&[&[Command::Yes, Command::DeleteEdited, Command::No]]);

/// The buttons under a page that has something of its own to listen to, a clip's, a pattern's, a scale's or an
/// instrument's: Preview pattern, or Preview words in its place, and on a track's Instrument page Keyswitch map; then
/// Listen, which stands on no other bar, and the top bar's Stop, repeated on the glass so that a person finds it there
/// (the user, 2026-12-13).
pub static LISTEN_BUTTONS: Bar = Bar::new(&[&[
    Command::PreviewPattern,
    Command::PreviewWords,
    Command::KeyswitchMap,
    Command::Listen,
    Command::Stop,
]]);

/// The buttons at the foot of a plugin's settings on its track's Instrument page: Open, which opens the plugin's own
/// window.
pub static PLUGIN_BUTTONS: Bar = Bar::new(&[&[Command::OpenPlugin]]);

/// The buttons after the Device of a track that plays a MIDI device: one that sets up a new device, and one that edits
/// the device chosen.
pub static MIDI_DEVICE_BUTTONS: Bar = Bar::new(&[&[Command::NewDevice, Command::EditDevice]]);

/// The button after the Latency of a MIDI device in its dialog, which measures it.
pub static LATENCY_BUTTONS: Bar = Bar::new(&[&[Command::MeasureLatency]]);

/// The buttons under a page whose tab has none of its own: its item's, then those that play what it shows.
pub static PAGE_BUTTONS: [&Bar; 2] = [&ITEM_BUTTONS, &LISTEN_BUTTONS];

/// The button under the tab that answers a pending object, such as the song wizard's Apply tab and an instrument's
/// Presets tab.
pub static APPLY_BUTTONS: Bar = Bar::new(&[&[Command::Apply]]);

/// The buttons under a page that stands for an item of a list, acting on that item alone (3439): Copy, under a page a
/// sidebar mode's row opened whose item its list copies, doing what the list's Copy does (3254, 3259); Delete, where
/// the page's item can be deleted, the song on the song's page included.
pub static ITEM_BUTTONS: Bar = Bar::new(&[&[Command::Copy, Command::Delete]]);
