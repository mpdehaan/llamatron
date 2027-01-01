// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a command can be used where the person is: the facts of where the person is that a command's availability
//! reads, the part of the program whose commands a command is one of, and the rule each command declares.

use llamatron_core::editing::tab_name::TabName;

use crate::commands::command::Command;
use crate::pages::page::TabWindow;
use crate::pages::sidebar_modes::SidebarMode;

/// Whether a command can be used: it can; it is on already, shown lit, such as Play while playing; it can, shown dim as a
/// greyed one is because it only says why it is refused, such as Delete; it cannot until what it acts on has loaded, a
/// turning mark shown in place of its word, such as Open while a plugin loads; it is shown greyed; or it is no part of
/// what is shown, and its button is not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum Availability {
    Enabled,
    Active,
    Idle,
    Loading,
    Disabled,
    Hidden,
}

impl Availability {
    /// Whether a command of this availability acts when its key, its button or its menu item is pressed: where it is
    /// enabled; where it is on, pressing it again turning it off; and where it is idle, shown dim but acting all the same.
    pub fn can_act(self) -> bool {
        matches!(self, Availability::Enabled | Availability::Active | Availability::Idle)
    }
}

/// A fact of where the person is that a command's availability reads: something that takes the keys as its own, a
/// dialog open over the page or a row picked up on it, and which; what the page shown is, and whether it is in a window
/// of settings; what its cursor is on; what the sidebar shows; what plays; and whether what is shown takes an undo and a
/// redo. The facts of tabs and of values are those of the dialog while one is open, else those of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    CanUndo,
    CanRedo,
    KeysTaken,
    DialogOpen,
    HelpOpen,
    /// A window that lists the set's items of a kind, which the lists' commands edit there.
    ListWindowOpen,
    BrowsingPatterns,
    ChoosingPattern,
    CanTakePattern,
    KeyswitchMapOpen,
    DialogListens,
    DialogAsks,
    PickerOpen,
    CanCancel,
    NoticeOpen,
    OnDialogSettings,
    SettingsWindowOpen,
    OnPageInWindow,
    HasNextPart,
    KeyswitchSlotsOpen,
    NotePickerOpen,
    CanGoBack,
    LegendShown,
    HasJump,
    CanCut,
    CanCopy,
    CanPaste,
    CanDelete,
    DeleteRefused,
    CopyKeyReaches,
    DeleteKeyReaches,
    OnToggle,
    Listens,
    Listening,
    Playing,
    PlayKeyReaches,
    OnArrange,
    OnSceneOrClip,
    OnTrackHeading,
    OnSceneHeading,
    OnClip,
    OnCorner,
    OnEmptyCell,
    OnLoopable,
    OnClips,
    OnAddTrack,
    OnAddScene,
    OnTrack,
    OnTrackPage,
    HasOwnSound,
    SaysWords,
    PlaysMidi,
    PlaysMidiDevice,
    CanSaveDevice,
    HasAudioInput,
    PlaysPlugin,
    PluginLoading,
    PluginLoaded,
    OnReset,
    OnPattern,
    OnSteps,
    OnRoll,
    OnNote,
    OnKit,
    CanRemoveStep,
    HasCellLength,
    HasReadyMade,
    HasSections,
    HasOtherTabs,
    Scrolls,
    PagesOctaves,
    PagesSections,
    OnSection,
    CanAdd,
    AddKeyReaches,
    CanAddGroup,
    OffersRename,
    OnGroupHeading,
    ManipulateKeyReaches,
    RecordsKeys,
    AuditionsNotes,
    HasNoteLengths,
    HasChords,
    HasValues,
    CanAdjust,
    CanClear,
    ClearGivesDefault,
    ClickAdjusts,
    ClickClears,
    UnderTabs,
    CanEditCell,
    CanToggleCell,
    CanOpenCell,
    HasName,
    OnMovableRow,
    CarryingRow,
    CanMakeFolder,
}

/// A front end gathers it once for every command that it asks about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandContext {
    facts: u128,
    tab_windows: Vec<TabWindow>,
    open_mode: Option<SidebarMode>,
    asking_file: Option<Command>,
}

impl CommandContext {
    /// Where the given facts are true, and no other, no list of the sidebar open and no file asked for.
    pub fn of(facts: impl IntoIterator<Item = (Fact, bool)>) -> CommandContext {
        let facts = facts
            .into_iter()
            .filter(|(_, is_true)| *is_true)
            .fold(0, |bits, (fact, _)| bits | fact.bit());
        CommandContext { facts, ..CommandContext::default() }
    }

    /// The same facts, with the windows of tabs that the page on the glass offers.
    pub fn with_tab_windows(self, tab_windows: Vec<TabWindow>) -> CommandContext {
        CommandContext { tab_windows, ..self }
    }

    fn tab_window(&self, name: TabName) -> Option<&TabWindow> {
        self.tab_windows.iter().find(|window| window.name == name)
    }

    /// The same facts, with the dialog open that a command asks a file by, or none.
    pub fn with_file_asked_for(self, asking_file: Option<Command>) -> CommandContext {
        CommandContext { asking_file, ..self }
    }

    /// Whether the dialog open asks a file for a command.
    pub fn asks_file_for(&self, command: Command) -> bool {
        self.asking_file == Some(command)
    }

    /// The same facts, with the list of a mode of the sidebar open, or none.
    pub fn with_open_mode(self, open_mode: Option<SidebarMode>) -> CommandContext {
        CommandContext { open_mode, ..self }
    }

    /// Whether a fact holds.
    pub fn has(&self, fact: Fact) -> bool {
        self.facts & fact.bit() != 0
    }

    /// The same facts, but one holding or not as given.
    pub fn with(self, fact: Fact, holds: bool) -> CommandContext {
        let facts = if holds { self.facts | fact.bit() } else { self.facts & !fact.bit() };
        CommandContext { facts, ..self }
    }
}

impl Fact {
    /// Whether it is true of one kind of dialog alone, whose own commands it lets act there.
    pub(crate) fn is_of_one_dialog(self) -> bool {
        matches!(
            self,
            Fact::ListWindowOpen
                | Fact::CanTakePattern
                | Fact::CanAddGroup
                | Fact::OnGroupHeading
                | Fact::DialogListens
                | Fact::PickerOpen
                | Fact::NoticeOpen
                | Fact::HasNextPart
                | Fact::KeyswitchSlotsOpen
                | Fact::NotePickerOpen
        )
    }

    /// The fact's bit among a context's facts.
    fn bit(self) -> u128 {
        1 << self as u32
    }
}

/// The part of the program whose commands a command is one of, in the order a key is matched: the program's own,
/// shown everywhere; Arrange's; a track's page's; a plugin's place the page's cursor is on, a plugin
/// instrument's Plugin tab or a plugin effect's slot; a pattern's page's; a page's with a row of steps, a
/// pattern's or a setting's own editor's; the headings that open and close, a page's sections and the sidebar's list's
/// groups; a page's with other tabs; a page's of values, its fields or a row of steps; a page's list whose rows move; the
/// sidebar's modes', reached from its filter box and its list alike; the lists' edits of their rows, reached from the
/// sidebar and from a window that lists the set's items; and the edits of an item of the page or of a list, reached from
/// either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandScope {
    Everywhere,
    Arrange,
    TrackPage,
    Plugin,
    Pattern,
    Steps,
    Sections,
    Tabs,
    Values,
    MovedRows,
    SidebarModes,
    Lists,
    Items,
}

impl CommandScope {
    /// Whether its part of the program is shown; the program's own and the sidebar's always are.
    pub fn is_shown(self, context: &CommandContext) -> bool {
        match self {
            CommandScope::Everywhere
            | CommandScope::SidebarModes
            | CommandScope::Lists
            | CommandScope::Items => true,
            CommandScope::Arrange => context.has(Fact::OnArrange),
            CommandScope::TrackPage => context.has(Fact::OnTrackPage),
            CommandScope::Plugin => context.has(Fact::PlaysPlugin),
            CommandScope::Pattern => context.has(Fact::OnPattern),
            CommandScope::Steps => context.has(Fact::OnPattern) || context.has(Fact::OnSteps),
            CommandScope::Sections => context.has(Fact::HasSections),
            CommandScope::Tabs => context.has(Fact::HasOtherTabs),
            CommandScope::Values => context.has(Fact::HasValues),
            CommandScope::MovedRows => {
                context.has(Fact::OnMovableRow) || context.has(Fact::CarryingRow)
            }
        }
    }
}

/// A command's rule of availability where its scope is shown: enabled; enabled where a fact holds and hidden where it
/// does not; enabled where a fact holds and disabled where it does not; hidden where the first of two facts does not
/// hold, else enabled or disabled as the second does; on while the list of a mode of the sidebar is open, else enabled;
/// hidden where the page on the glass has no window of the tab, on while what the tab is of is on, else enabled;
/// disabled until it is built; or decided by its own function.
#[derive(Clone, Copy)]
pub enum AvailabilityRule {
    Always,
    ShownWhen(Fact),
    EnabledWhen(Fact),
    OfferedWhen { shown: Fact, enabled: Fact },
    OnWhileOpen(SidebarMode),
    OpensWindow(TabName),
    NotYet,
    Decided(fn(&CommandContext) -> Availability),
}

impl AvailabilityRule {
    /// The availability the rule gives where the person is.
    pub fn availability(self, context: &CommandContext) -> Availability {
        match self {
            AvailabilityRule::Always => Availability::Enabled,
            AvailabilityRule::ShownWhen(fact) => Availability::shown_if(context.has(fact)),
            AvailabilityRule::EnabledWhen(fact) => Availability::enabled_if(context.has(fact)),
            AvailabilityRule::OfferedWhen { shown, .. } if !context.has(shown) => {
                Availability::Hidden
            }
            AvailabilityRule::OfferedWhen { enabled, .. } => {
                Availability::enabled_if(context.has(enabled))
            }
            AvailabilityRule::OnWhileOpen(mode) => {
                Availability::active_if(context.open_mode == Some(mode))
            }
            AvailabilityRule::OpensWindow(tab) => context
                .tab_window(tab)
                .map_or(Availability::Hidden, |window| Availability::active_if(window.is_on)),
            AvailabilityRule::NotYet => Availability::Disabled,
            AvailabilityRule::Decided(decide) => decide(context),
        }
    }
}

impl Availability {
    /// Active where it is on, enabled where it is not.
    pub fn active_if(is_on: bool) -> Availability {
        if is_on {
            Availability::Active
        } else {
            Availability::Enabled
        }
    }

    /// Enabled where it can act, hidden where it cannot.
    pub fn shown_if(can_act: bool) -> Availability {
        if can_act {
            Availability::Enabled
        } else {
            Availability::Hidden
        }
    }

    /// Enabled where it can act, disabled where it cannot.
    pub fn enabled_if(can_act: bool) -> Availability {
        if can_act {
            Availability::Enabled
        } else {
            Availability::Disabled
        }
    }
}
