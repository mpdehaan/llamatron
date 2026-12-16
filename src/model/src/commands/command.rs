// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every command a person can give, each defined once: the text its button, menu item and keys list show, the icon its
//! button shows, where it has one, the part of the program it belongs to and where it can be used.

use llamatron_core::editing::icon::Icon;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::labels::{
    ExportLabel, PageName, MSG_NEW_SET_BUTTON, MSG_NO_BUTTON, MSG_SAVE_AS_BUTTON, MSG_YES_BUTTON,
};
use llamatron_strings::text::window::ActionTitle;

use crate::commands::availability::AvailabilityRule::{Decided, EnabledWhen, NotYet, ShownWhen};
use crate::commands::availability::CommandScope::{
    Arrange, Everywhere, InstrumentSide, Lists, Pattern, Sections, SidebarList, SidebarModes,
};
use crate::commands::availability::{
    Availability, AvailabilityRule, CommandContext, CommandScope, Fact,
};

/// A command, by the name a front end sends it back by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum Command {
    About,
    Power,
    Quit,
    Open,
    Save,
    ExportLiveSet,
    ExportStems,
    ExportMultitrack,
    ExportClips,
    ExportGeneralMidi,
    ExportWav,
    KeysList,
    ChooseInDialog,
    Cancel,
    Back,
    Jump,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    PreviewPattern,
    Play,
    Listen,
    Stop,
    Silence,
    InsertScene,
    InsertTrack,
    BlankPattern,
    Fracture,
    SceneView,
    SongSettings,
    KeyswitchMap,
    ResetPart,
    NextTab,
    InsertStep,
    RemoveStep,
    Size,
    Munge,
    LoadOver,
    Chord,
    Keyswitch,
    Grab,
    Split,
    SharpOrFlat,
    EntrySize,
    Adjust,
    SongWizard,
    SetSettings,
    Export,
    Songs,
    SaveAs,
    NewSet,
    Yes,
    No,
    Add,
    Group,
    OpenOrCloseSection,
    ChooseIcon,
    ChooseMode,
    PreviousMode,
    NextMode,
    RenameRow,
    RenameGroup,
    CopyGroup,
    Toggle,
    AddClip,
    AddPattern,
    AddTrack,
    AddScene,
    Mute,
    Solo,
    RenameTrack,
    RenameScene,
    BackToArrange,
    GlassColor,
    LargerType,
    SmallerType,
    HearVoice,
    OpenInstrument,
}

/// What a command is: its text and its button's icon; the part of the program it belongs to; where it can be used
/// while its part is shown; and the fact without which its keys do not reach it, where they reach it only somewhere it
/// can be used, as a pattern tab's own keys on that tab alone.
#[derive(Clone, Copy)]
pub struct CommandDefinition {
    pub text: &'static str,
    pub icon: Option<Icon>,
    pub scope: CommandScope,
    availability: AvailabilityRule,
    keys_reach: Option<Fact>,
}

impl CommandDefinition {
    /// A command of a scope, enabled wherever its scope is shown, its keys reaching it there.
    const fn new(text: &'static str, icon: Option<Icon>, scope: CommandScope) -> CommandDefinition {
        CommandDefinition {
            text,
            icon,
            scope,
            availability: AvailabilityRule::Always,
            keys_reach: None,
        }
    }

    /// The command, available as a rule says.
    const fn when(self, availability: AvailabilityRule) -> CommandDefinition {
        CommandDefinition { availability, ..self }
    }

    /// The command, its keys reaching it only where a fact holds.
    const fn keyed_when(self, fact: Fact) -> CommandDefinition {
        CommandDefinition { keys_reach: Some(fact), ..self }
    }
}

/// A command of the program's own.
const fn everywhere(text: &'static str, icon: Option<Icon>) -> CommandDefinition {
    CommandDefinition::new(text, icon, Everywhere)
}

/// A command of the piano roll alone: on the Roll tab, disabled on the others, its keys reaching it there alone.
const fn on_roll(text: &'static str, icon: Option<Icon>) -> CommandDefinition {
    CommandDefinition::new(text, icon, Pattern)
        .when(EnabledWhen(Fact::OnRoll))
        .keyed_when(Fact::OnRoll)
}

/// The one table of every command's definition, in the order a key is matched: by scope, and within one where two
/// commands share a key, the one listed first (Toggle and Play both Space: on a switch, Toggle).
static DEFINITIONS: [(Command, CommandDefinition); 81] = [
    (Command::About, everywhere(MSG_ABOUT_TITLE, None)),
    (Command::Power, everywhere(ActionTitle::POWER, Some(Icon::Power))),
    (Command::Quit, everywhere(PageName::QUIT, None)),
    (Command::Open, everywhere(ActionTitle::OPEN, Some(Icon::FolderOpen))),
    (Command::Save, everywhere(PageName::SAVE, Some(Icon::Floppy))),
    (Command::NewSet, everywhere(MSG_NEW_SET_BUTTON, None)),
    (Command::SaveAs, everywhere(MSG_SAVE_AS_BUTTON, None)),
    (Command::ExportLiveSet, everywhere(ExportLabel::LIVE_SET, None)),
    (Command::ExportStems, everywhere(ExportLabel::STEMS, None)),
    (Command::ExportMultitrack, everywhere(ExportLabel::MULTITRACK, None)),
    (Command::ExportClips, everywhere(ExportLabel::CLIPS, None)),
    (Command::ExportGeneralMidi, everywhere(ExportLabel::GENERAL_MIDI, None)),
    (Command::ExportWav, everywhere(ExportLabel::WAV, None)),
    (Command::SetSettings, everywhere(ActionTitle::FILE_SETTINGS, Some(Icon::Gear))),
    (Command::Export, everywhere(PageName::EXPORT, Some(Icon::FileExport))),
    (Command::SongWizard, everywhere(ActionTitle::SONG_WIZARD, Some(Icon::Wand))),
    (Command::SongSettings, everywhere(ActionTitle::SONG_SETTINGS, Some(Icon::Gear))),
    (Command::Songs, everywhere(PageName::SONGS, None)),
    (Command::Yes, everywhere(MSG_YES_BUTTON, None).when(ShownWhen(Fact::DialogAsks))),
    (Command::No, everywhere(MSG_NO_BUTTON, None).when(ShownWhen(Fact::DialogAsks))),
    // Before Play, which Space presses elsewhere: in a dialog's list, Space chooses as ENTER does.
    (Command::ChooseInDialog, everywhere(ActionTitle::OK, None).when(ShownWhen(Fact::PickerOpen))),
    (Command::Cancel, everywhere(ActionTitle::CANCEL, None).when(ShownWhen(Fact::PickerOpen))),
    (Command::GlassColor, everywhere(ActionTitle::GLASS_COLOR, Some(Icon::PaintRoller))),
    (Command::LargerType, everywhere(ActionTitle::LARGER_TYPE, None)),
    (Command::SmallerType, everywhere(ActionTitle::SMALLER_TYPE, None)),
    (Command::KeysList, everywhere(ActionTitle::HELP, Some(Icon::Question))),
    (
        Command::Back,
        everywhere(ActionTitle::BACK, Some(Icon::Cross)).when(ShownWhen(Fact::CanGoBack)),
    ),
    (Command::Jump, everywhere(ActionTitle::JUMP, None).when(ShownWhen(Fact::HasJump))),
    (Command::Undo, everywhere(ActionTitle::UNDO, None)),
    (Command::Redo, everywhere(ActionTitle::REDO, None)),
    (Command::Cut, everywhere(ActionTitle::CUT, None).when(EnabledWhen(Fact::CanCut))),
    (Command::Copy, everywhere(ActionTitle::COPY, None).when(EnabledWhen(Fact::CanCopy))),
    (Command::Paste, everywhere(ActionTitle::PASTE, None).when(EnabledWhen(Fact::CanPaste))),
    // Delete's key reaches it in a list or on what Arrange's cursor is on; on another page Backspace is the page's,
    // its Delete, of the item the page stands for, its button's and menu item's alone.
    (
        Command::Delete,
        everywhere(ActionTitle::DELETE, None)
            .when(ShownWhen(Fact::CanDelete))
            .keyed_when(Fact::DeleteKeyReaches),
    ),
    (
        Command::PreviewPattern,
        everywhere(ActionTitle::PREVIEW_PATTERN, Some(Icon::PlayCircle))
            .when(ShownWhen(Fact::OnInstrumentSide)),
    ),
    // Before Play, which Space presses elsewhere: on a switch, Space flips it as ENTER does.
    (Command::Toggle, everywhere(ActionTitle::TOGGLE, None).when(ShownWhen(Fact::OnToggle))),
    (Command::Play, everywhere(ActionTitle::PLAY, Some(Icon::Play)).when(Decided(play))),
    (Command::Listen, everywhere(ActionTitle::LISTEN, Some(Icon::Play)).when(Decided(listen))),
    (
        Command::Stop,
        everywhere(ActionTitle::STOP, Some(Icon::Stop)).when(EnabledWhen(Fact::Playing)),
    ),
    (Command::Silence, everywhere(ActionTitle::SILENCE, Some(Icon::Cross))),
    (
        Command::ChooseMode,
        everywhere(ActionTitle::MODE, None).when(ShownWhen(Fact::ModeDigitsFree)),
    ),
    (
        Command::BackToArrange,
        everywhere(ActionTitle::BACK_TO_ARRANGE, Some(Icon::Arrange)).when(Decided(over_arrange)),
    ),
    (
        Command::InsertScene,
        CommandDefinition::new(ActionTitle::INSERT_SCENE, Some(Icon::SquarePlus), Arrange)
            .when(EnabledWhen(Fact::OnSceneOrClip)),
    ),
    (
        Command::InsertTrack,
        CommandDefinition::new(ActionTitle::INSERT_TRACK, None, Arrange)
            .when(EnabledWhen(Fact::OnTrackHeading)),
    ),
    (
        Command::BlankPattern,
        CommandDefinition::new(ActionTitle::BLANK_PATTERN, None, Arrange)
            .when(EnabledWhen(Fact::OnEmptyCell)),
    ),
    (Command::Fracture, CommandDefinition::new(ActionTitle::FRACTURE, Some(Icon::Burst), Arrange)),
    (
        Command::SceneView,
        CommandDefinition::new(ActionTitle::SCENE_VIEW, Some(Icon::Eye), Arrange).when(NotYet),
    ),
    (
        Command::AddClip,
        CommandDefinition::new(ActionTitle::ADD_CLIP, None, Arrange)
            .when(EnabledWhen(Fact::OnEmptyCell)),
    ),
    (
        Command::AddPattern,
        CommandDefinition::new(ActionTitle::ADD_PATTERN, None, Arrange)
            .when(EnabledWhen(Fact::OnEmptyCell)),
    ),
    (
        Command::AddTrack,
        CommandDefinition::new(ActionTitle::ADD_TRACK, None, Arrange)
            .when(EnabledWhen(Fact::OnAddTrack)),
    ),
    (
        Command::AddScene,
        CommandDefinition::new(ActionTitle::ADD_SCENE, None, Arrange)
            .when(EnabledWhen(Fact::OnAddScene)),
    ),
    (
        Command::Mute,
        CommandDefinition::new(ActionTitle::MUTE, None, Arrange).when(EnabledWhen(Fact::OnTrack)),
    ),
    (
        Command::Solo,
        CommandDefinition::new(ActionTitle::SOLO, None, Arrange).when(EnabledWhen(Fact::OnTrack)),
    ),
    (
        Command::RenameTrack,
        CommandDefinition::new(ActionTitle::RENAME_TRACK, None, Arrange)
            .when(EnabledWhen(Fact::OnTrackHeading)),
    ),
    (
        Command::RenameScene,
        CommandDefinition::new(ActionTitle::RENAME_SCENE, None, Arrange)
            .when(EnabledWhen(Fact::OnSceneHeading)),
    ),
    (
        Command::KeyswitchMap,
        CommandDefinition::new(ActionTitle::KEYSWITCH_MAP, Some(Icon::Key), InstrumentSide),
    ),
    (
        Command::ResetPart,
        CommandDefinition::new(ActionTitle::RESET_PART, Some(Icon::RotateLeft), InstrumentSide)
            .when(EnabledWhen(Fact::OnReset)),
    ),
    (Command::NextTab, CommandDefinition::new(ActionTitle::NEXT_TAB, None, Pattern)),
    (
        Command::InsertStep,
        CommandDefinition::new(ActionTitle::INSERT_STEP, Some(Icon::SquarePlus), Pattern)
            .when(EnabledWhen(Fact::OnGrid))
            .keyed_when(Fact::OnGrid),
    ),
    (
        Command::RemoveStep,
        CommandDefinition::new(ActionTitle::REMOVE_STEP, Some(Icon::SquareMinus), Pattern)
            .when(EnabledWhen(Fact::CanRemoveStep))
            .keyed_when(Fact::OnGrid),
    ),
    (Command::Size, CommandDefinition::new(ActionTitle::SIZE, Some(Icon::Expand), Pattern)),
    (Command::Munge, CommandDefinition::new(ActionTitle::MUNGE, Some(Icon::Shuffle), Pattern)),
    (
        Command::LoadOver,
        CommandDefinition::new(ActionTitle::LOAD_OVER, Some(Icon::FileImport), Pattern),
    ),
    (Command::Chord, on_roll(ActionTitle::CHORD, Some(Icon::Layers))),
    (Command::Keyswitch, on_roll(ActionTitle::KEYSWITCH, Some(Icon::Key))),
    (Command::Grab, on_roll(ActionTitle::GRAB, Some(Icon::Hand))),
    (Command::Split, on_roll(ActionTitle::SPLIT, Some(Icon::Divide))),
    (Command::SharpOrFlat, on_roll(ActionTitle::SHARP_OR_FLAT, None)),
    (Command::EntrySize, on_roll(ActionTitle::ENTRY_SIZE, Some(Icon::Ruler))),
    (Command::Adjust, on_roll(ActionTitle::ADJUST, None)),
    (
        Command::HearVoice,
        CommandDefinition::new(ActionTitle::HEAR_VOICE, None, Pattern)
            .when(EnabledWhen(Fact::OnKit))
            .keyed_when(Fact::OnKit),
    ),
    (
        Command::OpenInstrument,
        CommandDefinition::new(ActionTitle::INSTRUMENT, None, Pattern)
            .when(EnabledWhen(Fact::HasKitInstrument))
            .keyed_when(Fact::OnKit),
    ),
    (
        Command::OpenOrCloseSection,
        CommandDefinition::new(ActionTitle::OPEN_OR_CLOSE_SECTION, None, Sections)
            .when(EnabledWhen(Fact::OnSection)),
    ),
    (
        Command::Add,
        CommandDefinition::new(ActionTitle::ADD, Some(Icon::Plus), SidebarList)
            .when(ShownWhen(Fact::ListAddedTo)),
    ),
    (
        Command::Group,
        CommandDefinition::new(ActionTitle::GROUP, Some(Icon::FolderPlus), SidebarList)
            .when(Decided(group)),
    ),
    (
        Command::ChooseIcon,
        CommandDefinition::new(ActionTitle::CHOOSE, None, SidebarModes)
            .when(ShownWhen(Fact::OnModeIcons)),
    ),
    (Command::PreviousMode, CommandDefinition::new(ActionTitle::PREVIOUS_MODE, None, SidebarModes)),
    (Command::NextMode, CommandDefinition::new(ActionTitle::NEXT_MODE, None, SidebarModes)),
    (
        Command::RenameRow,
        CommandDefinition::new(ActionTitle::RENAME, None, Lists)
            .when(ShownWhen(Fact::OffersRename)),
    ),
    (
        Command::RenameGroup,
        CommandDefinition::new(ActionTitle::RENAME_GROUP, None, Lists)
            .when(ShownWhen(Fact::OnGroupName)),
    ),
    (
        Command::CopyGroup,
        CommandDefinition::new(ActionTitle::COPY_GROUP, None, Lists)
            .when(ShownWhen(Fact::OnGroupName)),
    ),
];

impl Command {
    /// The command's definition; none for a command the table has no row of, which the walks of every command
    /// report.
    pub fn definition(self) -> Option<CommandDefinition> {
        DEFINITIONS.iter().find(|(command, _)| *command == self).map(|(_, definition)| *definition)
    }

    /// The part of the program the command belongs to.
    pub fn scope(self) -> Option<CommandScope> {
        self.definition().map(|definition| definition.scope)
    }

    /// Every command, in the order a key is matched.
    pub fn in_key_order() -> impl Iterator<Item = Command> {
        DEFINITIONS.iter().map(|(command, _)| *command)
    }

    /// Whether the command can be used where the person is: hidden where its part of the program is not shown, else
    /// as its rule says.
    pub fn availability(self, context: &CommandContext) -> Availability {
        match self.definition() {
            Some(definition) if definition.scope.is_shown(context) => {
                definition.availability.availability(context)
            }
            _ => Availability::Hidden,
        }
    }

    /// Whether the command's keys reach it where the person is, wherever it can be used.
    pub fn is_keyed(self, context: &CommandContext) -> bool {
        self.definition()
            .and_then(|definition| definition.keys_reach)
            .is_none_or(|fact| context.has(fact))
    }
}

/// Play's availability: hidden where the page has something of its own to listen to, Listen standing in its place;
/// active while something plays; enabled only from a scene, on Arrange or a scene's page, and disabled on every other
/// page, so that Space starts nothing there (the user, 2026-12-14).
fn play(context: &CommandContext) -> Availability {
    if context.has(Fact::Listens) {
        Availability::Hidden
    } else if context.has(Fact::Playing) {
        Availability::Active
    } else {
        Availability::enabled_if(context.has(Fact::FromScene))
    }
}

/// Listen's availability: shown only where the page has something of its own to listen to, active while something
/// plays.
fn listen(context: &CommandContext) -> Availability {
    if !context.has(Fact::Listens) {
        Availability::Hidden
    } else if context.has(Fact::Playing) {
        Availability::Active
    } else {
        Availability::Enabled
    }
}

/// Back to Arrange's availability: disabled on Arrange itself.
fn over_arrange(context: &CommandContext) -> Availability {
    Availability::enabled_if(!context.has(Fact::OnArrange))
}

/// Group's availability: in the Patterns mode, enabled where the sidebar's cursor is on a pattern's row; hidden in
/// every other mode.
fn group(context: &CommandContext) -> Availability {
    if context.has(Fact::InPatternsMode) {
        Availability::enabled_if(context.has(Fact::OnPatternRow))
    } else {
        Availability::Hidden
    }
}
