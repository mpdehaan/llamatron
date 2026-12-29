// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a command can be used where the person is: the facts of where the person is that a command's availability
//! reads, the part of the program whose commands a command is one of, and the rule each command declares.

/// Whether a command can be used: it can; it is on already, shown lit and taking no key, such as Play while playing;
/// it can, shown dim as a greyed one is because nothing waits for it, such as Save while nothing is unsaved; it cannot
/// until what it acts on has loaded, a turning mark shown in place of its word, such as Open while a plugin loads; it
/// is shown greyed; or it is no part of what is shown, and its button is not shown.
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
    /// enabled; where it is on, pressing it again turning it off (2568 A, 2713 A); and where it is idle, shown dim but
    /// acting all the same.
    pub fn can_act(self) -> bool {
        matches!(self, Availability::Enabled | Availability::Active | Availability::Idle)
    }
}

/// A fact of where the person is that a command's availability reads: something that takes the keys as its own, a
/// dialog open over the page or a row picked up on it, and which; what the page shown
/// is; what its cursor is on; what the sidebar shows; what plays; whether the set has unsaved changes, and
/// whether what is shown takes an undo and a redo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    HasUnsavedChanges,
    CanUndo,
    CanRedo,
    KeysTaken,
    HelpOpen,
    SongsOpen,
    OnPickedSound,
    DialogAsks,
    PickerOpen,
    CanCancel,
    NoticeOpen,
    OnDialogSettings,
    CanGoBack,
    LegendShown,
    HasJump,
    CanCut,
    CanCopy,
    CanPaste,
    CanDelete,
    CopyKeyReaches,
    DeleteKeyReaches,
    OnToggle,
    ToggleKeyReaches,
    Listens,
    Listening,
    Playing,
    FromScene,
    OnArrange,
    OnSceneOrClip,
    OnTrackHeading,
    OnSceneHeading,
    OnEmptyCell,
    OnLoopable,
    OnClips,
    OnAddTrack,
    OnAddScene,
    OnTrack,
    OnInstrumentPage,
    OpenedFromClip,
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
    OnGrid,
    OnRoll,
    OnKit,
    TypesNotes,
    CanRemoveStep,
    HasCellLength,
    HasReadyMade,
    HasReadyProgressions,
    HasKitInstrument,
    HasSections,
    HasOtherTabs,
    Scrolls,
    PagesOctaves,
    PagesSections,
    OnSection,
    CanAdd,
    AddKeyReaches,
    InPatternsMode,
    OnModeIcons,
    OffersRename,
    OnGroupHeading,
    OnNotePattern,
    RecordsKeys,
    HasChords,
    HasNoteLengths,
    HasValues,
    CanAdjust,
    CanClear,
    ClickAdjusts,
    ClickClears,
    UnderTabs,
    CanEditCell,
    HasName,
    OnMovableRow,
    CarryingRow,
    OnPending,
}

/// The facts that hold where the person is, which a front end gathers once for every command it asks of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommandContext {
    facts: u128,
}

impl CommandContext {
    /// Where the given facts hold, and no other.
    pub fn of(facts: impl IntoIterator<Item = (Fact, bool)>) -> CommandContext {
        let facts = facts
            .into_iter()
            .filter(|(_, holds)| *holds)
            .fold(0, |held, (fact, _)| held | fact.bit());
        CommandContext { facts }
    }

    /// Whether a fact holds.
    pub fn has(&self, fact: Fact) -> bool {
        self.facts & fact.bit() != 0
    }

    /// The same facts, but one holding or not as given.
    pub fn with(self, fact: Fact, holds: bool) -> CommandContext {
        let facts = if holds { self.facts | fact.bit() } else { self.facts & !fact.bit() };
        CommandContext { facts }
    }
}

impl Fact {
    /// The fact's bit among a context's facts.
    fn bit(self) -> u128 {
        1 << self as u32
    }
}

/// The part of the program whose commands a command is one of, in the order a key is matched: the program's own,
/// shown everywhere; Arrange's; a track's Instrument page's; a plugin's place the page's cursor is on, a plugin
/// instrument's Plugin tab or a plugin effect's slot; a pattern's page's; a page's with a row of steps, a
/// pattern's or a setting's own editor's; the headings that open and close, a page's sections and the sidebar's list's
/// groups; a page's with other tabs; a page's of values, its fields or a row of steps; a page's list whose rows move; the sidebar's list's; the
/// sidebar's modes', reached from its mode icons and its list alike; the lists' edits of their rows, reached from
/// the sidebar and from the songs' dropdown; and the edits of an item of the page or of a list, reached from either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandScope {
    Everywhere,
    Arrange,
    InstrumentPage,
    Plugin,
    Pattern,
    Steps,
    Sections,
    Tabs,
    Values,
    MovedRows,
    SidebarList,
    SidebarModes,
    Lists,
    Items,
}

impl CommandScope {
    /// Whether its part of the program is shown; the program's own and the sidebar's always are.
    pub fn is_shown(self, context: &CommandContext) -> bool {
        match self {
            CommandScope::Everywhere
            | CommandScope::SidebarList
            | CommandScope::SidebarModes
            | CommandScope::Lists
            | CommandScope::Items => true,
            CommandScope::Arrange => context.has(Fact::OnArrange),
            CommandScope::InstrumentPage => context.has(Fact::OnInstrumentPage),
            CommandScope::Plugin => context.has(Fact::PlaysPlugin),
            CommandScope::Pattern => context.has(Fact::OnPattern),
            CommandScope::Steps => context.has(Fact::OnPattern) || context.has(Fact::OnGrid),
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
/// hold, else enabled or disabled as the second does; disabled until it is built; or decided by its own function.
#[derive(Clone, Copy)]
pub enum AvailabilityRule {
    Always,
    ShownWhen(Fact),
    EnabledWhen(Fact),
    OfferedWhen { shown: Fact, enabled: Fact },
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
