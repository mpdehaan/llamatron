// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every command a person can give, each defined once: the text its button, menu item and keys list show, the icon its
//! button shows, where it has one, the part of the program it belongs to and where it can be used.

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::files::MSG_NEW_FOLDER_BUTTON;
use llamatron_strings::text::labels::{
    self, ExportLabel, PageName, MSG_NEW_SET_BUTTON, MSG_NO_BUTTON, MSG_YES_BUTTON,
};
use llamatron_strings::text::legends::LegendWord;
use llamatron_strings::text::window::{
    ActionTitle, MSG_USE_PATTERN, MSG_WINDOW_KEYS_EDIT, MSG_WINDOW_KEYS_OPEN,
};
use llamatron_strings::utils::pairs::lookup;
use llamatron_synthesis::constants::systems::HAS_EXTERNAL_MIDI;

use crate::addresses::listed_item::RENAME;
use crate::addresses::sound_resets::RESET_PART;
use crate::commands::action::CommandAction::{
    Answer, Edit, HostRequest, Navigate, NotBuilt, OpenModal, Operation, Playback, PressHere, Redo,
    Undo,
};
use crate::commands::action::DialogAnswer::{Choose, NewFolder, No, Yes};
use crate::commands::action::Modal::{self, Help, Songs};
use crate::commands::action::Move::{
    Back, CarriedRow, FirstStep, Global, Home, Jump, Mode, NextMode, PreviousMode, Scroll, Section,
    SongPage, Tab, ToArrange, Window,
};
use crate::commands::action::PlaybackRequest::{Listen, Loop, OpenPlugin, Play, Silence, Stop};
use crate::commands::action::TargetKind::{
    Arranged, ArrangedClips, ArrangedItem, ArrangedTrack, Exports, GroupHeading, ListRow, NewScene,
    NewTrack, PartUnderCursor, SetFile, ShownInstrument, Song,
};
use crate::commands::action::{CommandAction, EditRequest, PlaybackRequest};
use crate::commands::availability::AvailabilityRule::{
    Decided, EnabledWhen, NotYet, OfferedWhen, OnWhileOpen, OpensWindow, ShownWhen,
};
use crate::commands::availability::CommandScope::{
    Arrange, Everywhere, Items, Lists, MovedRows, Pattern, Sections, SidebarModes, Steps, Tabs,
    TrackPage, Values,
};
use crate::commands::availability::{
    Availability, AvailabilityRule, CommandContext, CommandScope, Fact,
};
use crate::commands::outcome::ProgramRequest::{
    ChooseMidiFile, ChooseSavePath, ChooseSetFile, Export, LargerType, PowerOff, SmallerType,
};
use crate::constants::tabs::{
    ABOUT, ACCOMPANIMENT, ARP, CC_LANES, CHORDS, CLIP_SETTINGS, FADES, HELP_KEYS, RESET_DRAWS,
    TIMING,
};
use crate::file::constants::export_keys::{GENERAL_MIDI, MULTITRACK, STEMS, WAV};
use crate::file::exports::EXPORT;
use crate::file::set_file::{NEW_SET, QUIT};
use crate::objects::global::glass_color::NEXT_GLASS_COLOR;
use crate::objects::global::legend::TOGGLE_LEGEND;
use crate::objects::global::midi_marks::{CYCLE_MIDI_RECORDING, TOGGLE_AUDITION_NOTES};
use crate::objects::instrument::previews::ASK_PREVIEW_WORDS;
use crate::objects::midi_devices::operations::{DELETE_DEVICE, SAVE_DEVICE, START_DEVICE};
use crate::objects::scene::new_scene::INSERT_SCENE;
use crate::objects::setlist::pattern_groups::{ADD_GROUP, DELETE_GROUP, RENAME_GROUP};
use crate::objects::song::clip_patterns::ADD_CLIP;
use crate::objects::song::settings::ASK_TEMPO;
use crate::objects::song::{ADD_TRACK, FRACTURE};
use crate::objects::track::solo::SOLO_TRACK;
use crate::pages::sidebar_modes::SidebarMode;

/// A command, by the name a front end sends it back by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum Command {
    About,
    Power,
    Quit,
    Open,
    ImportMidi,
    Save,
    ExportStems,
    ExportMultitrack,
    ExportGeneralMidi,
    ExportWav,
    KeysList,
    ChooseInDialog,
    Cancel,
    CloseNotice,
    NextPart,
    StepNote,
    StepOctave,
    ChooseNote,
    RenameSlot,
    Back,
    Jump,
    Home,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    PreviewWords,
    Play,
    Listen,
    Loop,
    Stop,
    Silence,
    InsertScene,
    InsertTrack,
    Fracture,
    SceneView,
    SongSettings,
    KeyswitchMap,
    MidiCcs,
    ClipSettings,
    Fades,
    ResetDraws,
    Chords,
    Arp,
    Style,
    Timing,
    OpenPlugin,
    MeasureLatency,
    NewDevice,
    SaveDevice,
    DeleteDevice,
    ResetPart,
    SwitchTab,
    Scroll,
    Octave,
    Section,
    InsertStep,
    RemoveStep,
    CellLength,
    ReadyMade,
    Manipulate,
    LoadOver,
    Chord,
    Split,
    Sharp,
    Flat,
    Glide,
    Accent,
    Ratchet,
    Adjust,
    Clear,
    EditCell,
    Rename,
    MoveRow,
    CarryRow,
    DropRow,
    GlobalSettings,
    Export,
    Songs,
    Tempo,
    NewSet,
    Yes,
    No,
    NewFolder,
    Add,
    AddGroup,
    OpenOrCloseSection,
    PatternsMode,
    OpenPattern,
    ScalesMode,
    MixersMode,
    DrawsMode,
    GroovesMode,
    PreviousMode,
    NextMode,
    RenameRow,
    RenameGroup,
    DeleteGroup,
    Toggle,
    AddClip,
    AddTrack,
    AddScene,
    Mute,
    Solo,
    RenameTrack,
    RenameScene,
    RenameClip,
    RenameSong,
    BackToArrange,
    GlassColor,
    LargerType,
    SmallerType,
    Legend,
    HearVoice,
    MidiRecording,
    AuditionNotes,
}

/// What the second click of a double click on a command's button does. For a command that turns something on or off it is
/// nothing, since doing it again would undo the first click.
#[derive(Clone, Copy)]
enum SecondClick {
    SameAsFirst,
    Own(&'static CommandAction),
    Nothing,
}

/// `keys_reach` is the fact without which the command's keys do not reach it, `in_dialog` the fact that lets it act while
/// a dialog is open over the page or a row is picked up on it, and `clicked` the fact that says that a click on the page
/// does the same. `text_when` replaces `text` while its fact is true.
#[derive(Clone, Copy)]
pub struct CommandDefinition {
    pub text: &'static str,
    text_when: Option<(Fact, &'static str)>,
    pub icon: Option<Icon>,
    pub scope: CommandScope,
    availability: AvailabilityRule,
    keys_reach: Option<Fact>,
    in_dialog: Option<Fact>,
    action: &'static CommandAction,
    second_click: SecondClick,
    clicked: Option<Fact>,
}

impl CommandDefinition {
    /// A command of a scope doing an action, enabled wherever its scope is shown, its keys reaching it there.
    const fn new(
        text: &'static str,
        icon: Option<Icon>,
        scope: CommandScope,
        action: &'static CommandAction,
    ) -> CommandDefinition {
        CommandDefinition {
            text,
            text_when: None,
            icon,
            scope,
            availability: AvailabilityRule::Always,
            keys_reach: None,
            in_dialog: None,
            action,
            second_click: SecondClick::SameAsFirst,
            clicked: None,
        }
    }

    /// The command, a click on the page doing the same wherever a fact is true.
    const fn clicked_when(self, fact: Fact) -> CommandDefinition {
        CommandDefinition { clicked: Some(fact), ..self }
    }

    /// The command, available as a rule says.
    const fn when(self, availability: AvailabilityRule) -> CommandDefinition {
        CommandDefinition { availability, ..self }
    }

    /// The command, its keys reaching it only where a fact holds.
    const fn keyed_when(self, fact: Fact) -> CommandDefinition {
        CommandDefinition { keys_reach: Some(fact), ..self }
    }

    /// The command, acting while a dialog is open too, wherever a fact holds: any dialog, or one whose own it is.
    const fn in_dialog_when(self, fact: Fact) -> CommandDefinition {
        CommandDefinition { in_dialog: Some(fact), ..self }
    }

    const fn titled_when(self, fact: Fact, text: &'static str) -> CommandDefinition {
        CommandDefinition { text_when: Some((fact, text)), ..self }
    }

    const fn on_second_click(self, action: &'static CommandAction) -> CommandDefinition {
        CommandDefinition { second_click: SecondClick::Own(action), ..self }
    }

    const fn turning_on_and_off(self) -> CommandDefinition {
        CommandDefinition { second_click: SecondClick::Nothing, ..self }
    }
}

/// A command of the program's own.
const fn everywhere(
    text: &'static str,
    icon: Option<Icon>,
    action: &'static CommandAction,
) -> CommandDefinition {
    CommandDefinition::new(text, icon, Everywhere, action)
}

/// A sidebar mode shown, titled as the mode (2470 A, 3104 A), with the icon of what its list lists, and on while its
/// list is open.
const fn mode(
    text: &'static str,
    mode: SidebarMode,
    action: &'static CommandAction,
) -> CommandDefinition {
    everywhere(text, Some(mode.icon()), action).when(OnWhileOpen(mode)).turning_on_and_off()
}

/// Opens or closes the window of a tab, titled as the tab, with its icon.
const fn tab_window(tab: TabName, action: &'static CommandAction) -> CommandDefinition {
    everywhere(tab.label_pattern(), tab.icon(), action)
        .when(OpensWindow(tab))
        .in_dialog_when(Fact::SettingsWindowOpen)
        .turning_on_and_off()
}

/// A command of the piano roll alone, its keys reaching it there alone; what it does is the window's until the pattern
/// page's commands are declared here (C2).
const fn on_roll(text: &'static str, icon: Option<Icon>) -> CommandDefinition {
    CommandDefinition::new(text, icon, Pattern, &NotBuilt)
        .when(EnabledWhen(Fact::OnRoll))
        .keyed_when(Fact::OnRoll)
}

/// A command of a page or a dialog of values, whose key what the cursor is on takes, enabled where it takes it.
const fn on_values(text: &'static str, takes: Fact) -> CommandDefinition {
    CommandDefinition::new(text, None, Values, &PressHere)
        .when(EnabledWhen(takes))
        .in_dialog_when(Fact::HasValues)
}

/// A command of a part of the Keyswitch Map, whose key the part takes while it is open.
const fn on_keyswitch_map(text: &'static str, part_open: Fact) -> CommandDefinition {
    everywhere(text, None, &PressHere).when(ShownWhen(part_open)).in_dialog_when(part_open)
}

/// The one table of every command's definition, in the order a key is matched: by scope, and within one where two
/// commands share a key, the one listed first.
static DEFINITIONS: [(Command, CommandDefinition); 118] = [
    (
        Command::About,
        everywhere(MSG_ABOUT_TITLE, None, &OpenModal(Help(ABOUT))).in_dialog_when(Fact::HelpOpen),
    ),
    // The power button is only a cosmetic simulation (3402 A): it switches the box's look off and back on, never
    // quitting the program, asking about saving or changing the set.
    (Command::Power, everywhere(ActionTitle::POWER, Some(Icon::Power), &HostRequest(PowerOff))),
    (Command::Quit, everywhere(PageName::QUIT, Some(Icon::Power), &Operation(&QUIT, SetFile))),
    (
        Command::Open,
        everywhere(ActionTitle::OPEN, Some(Icon::FolderOpen), &HostRequest(ChooseSetFile)),
    ),
    (
        Command::ImportMidi,
        everywhere(ActionTitle::IMPORT_MIDI, Some(Icon::FileImport), &HostRequest(ChooseMidiFile)),
    ),
    (Command::Save, everywhere(PageName::SAVE, Some(Icon::Floppy), &HostRequest(ChooseSavePath))),
    (
        Command::NewSet,
        everywhere(MSG_NEW_SET_BUTTON, Some(Icon::Plus), &Operation(&NEW_SET, SetFile)),
    ),
    (Command::ExportStems, everywhere(ExportLabel::STEMS, None, &HostRequest(Export(STEMS)))),
    (
        Command::ExportMultitrack,
        everywhere(ExportLabel::MULTITRACK, None, &HostRequest(Export(MULTITRACK))),
    ),
    (
        Command::ExportGeneralMidi,
        everywhere(ExportLabel::GENERAL_MIDI, None, &HostRequest(Export(GENERAL_MIDI))),
    ),
    (Command::ExportWav, everywhere(ExportLabel::WAV, None, &HostRequest(Export(WAV)))),
    (
        Command::GlobalSettings,
        everywhere(PageName::GLOBAL, Some(Icon::Gear), &Navigate(Global))
            .in_dialog_when(Fact::SettingsWindowOpen)
            .turning_on_and_off(),
    ),
    (
        Command::Export,
        everywhere(PageName::EXPORT, Some(Icon::FileExport), &Operation(&EXPORT, Exports)),
    ),
    (
        Command::SongSettings,
        everywhere(ActionTitle::SONG_SETTINGS, Some(Icon::Music), &Navigate(SongPage))
            .in_dialog_when(Fact::SettingsWindowOpen)
            .turning_on_and_off(),
    ),
    (
        Command::Songs,
        everywhere(PageName::SONGS, None, &OpenModal(Songs))
            .in_dialog_when(Fact::SettingsWindowOpen)
            .turning_on_and_off(),
    ),
    (Command::Tempo, everywhere(labels::MSG_TEMPO_LABEL, None, &Operation(&ASK_TEMPO, Song))),
    (
        Command::Yes,
        everywhere(MSG_YES_BUTTON, None, &Answer(Yes))
            .when(ShownWhen(Fact::DialogAsks))
            .in_dialog_when(Fact::DialogAsks),
    ),
    (
        Command::No,
        everywhere(MSG_NO_BUTTON, None, &Answer(No))
            .when(ShownWhen(Fact::DialogAsks))
            .in_dialog_when(Fact::DialogAsks),
    ),
    (
        Command::NewFolder,
        everywhere(MSG_NEW_FOLDER_BUTTON, None, &Answer(NewFolder))
            .when(ShownWhen(Fact::CanMakeFolder))
            .in_dialog_when(Fact::CanMakeFolder),
    ),
    // Before Play, which Space presses elsewhere: in a dialog's list, Space chooses as ENTER does.
    (
        Command::ChooseInDialog,
        everywhere(ActionTitle::OK, None, &Answer(Choose))
            .when(ShownWhen(Fact::PickerOpen))
            .in_dialog_when(Fact::PickerOpen),
    ),
    (
        Command::Cancel,
        everywhere(ActionTitle::CANCEL, None, &Navigate(Back))
            .when(ShownWhen(Fact::CanCancel))
            .in_dialog_when(Fact::CanCancel),
    ),
    // A notice's OK, closing it as ESC does (2860 B).
    (
        Command::CloseNotice,
        everywhere(ActionTitle::OK, None, &Navigate(Back))
            .when(ShownWhen(Fact::NoticeOpen))
            .in_dialog_when(Fact::NoticeOpen),
    ),
    (
        Command::NextPart,
        everywhere(ActionTitle::NEXT_PART, None, &PressHere)
            .when(ShownWhen(Fact::HasNextPart))
            .in_dialog_when(Fact::HasNextPart),
    ),
    (Command::StepNote, on_keyswitch_map(ActionTitle::NOTE, Fact::NotePickerOpen)),
    (Command::StepOctave, on_keyswitch_map(ActionTitle::OCTAVE, Fact::NotePickerOpen)),
    (Command::ChooseNote, on_keyswitch_map(ActionTitle::CHOOSE, Fact::NotePickerOpen)),
    (Command::RenameSlot, on_keyswitch_map(ActionTitle::RENAME, Fact::KeyswitchSlotsOpen)),
    (
        Command::GlassColor,
        everywhere(
            ActionTitle::GLASS_COLOR,
            Some(Icon::PaintRoller),
            &Operation(&NEXT_GLASS_COLOR, Song),
        )
        .in_dialog_when(Fact::KeysTaken),
    ),
    (
        Command::LargerType,
        everywhere(ActionTitle::LARGER_TYPE, None, &HostRequest(LargerType))
            .in_dialog_when(Fact::KeysTaken),
    ),
    (
        Command::SmallerType,
        everywhere(ActionTitle::SMALLER_TYPE, None, &HostRequest(SmallerType))
            .in_dialog_when(Fact::KeysTaken),
    ),
    (
        Command::Legend,
        everywhere(ActionTitle::LEGEND, None, &Operation(&TOGGLE_LEGEND, Song))
            .when(Decided(legend))
            .turning_on_and_off(),
    ),
    (
        Command::KeysList,
        everywhere(ActionTitle::HELP, Some(Icon::Question), &OpenModal(Help(HELP_KEYS)))
            .in_dialog_when(Fact::KeysTaken),
    ),
    (
        Command::Back,
        everywhere(ActionTitle::BACK, None, &Navigate(Back))
            .when(EnabledWhen(Fact::CanGoBack))
            .in_dialog_when(Fact::KeysTaken)
            .titled_when(Fact::DialogOpen, ActionTitle::CLOSE),
    ),
    (
        Command::Jump,
        everywhere(ActionTitle::JUMP, None, &Navigate(Jump)).when(ShownWhen(Fact::HasJump)),
    ),
    (Command::Home, everywhere(ActionTitle::HOME, None, &Navigate(Home))),
    (
        Command::Scroll,
        everywhere(ActionTitle::SCROLL, None, &Navigate(Scroll))
            .keyed_when(Fact::Scrolls)
            .in_dialog_when(Fact::KeysTaken),
    ),
    // What the keys that scroll elsewhere do in a pattern's drawing, whose cursor they move.
    (
        Command::Octave,
        everywhere(ActionTitle::OCTAVE, None, &PressHere).keyed_when(Fact::PagesOctaves),
    ),
    (
        Command::Section,
        everywhere(ActionTitle::SECTION, None, &PressHere).keyed_when(Fact::PagesSections),
    ),
    (
        Command::Undo,
        everywhere(ActionTitle::UNDO, None, &Undo)
            .when(EnabledWhen(Fact::CanUndo))
            .in_dialog_when(Fact::OnDialogSettings),
    ),
    (
        Command::Redo,
        everywhere(ActionTitle::REDO, None, &Redo)
            .when(EnabledWhen(Fact::CanRedo))
            .in_dialog_when(Fact::OnDialogSettings),
    ),
    (
        Command::Cut,
        everywhere(ActionTitle::CUT, None, &Edit(EditRequest::Cut)).when(EnabledWhen(Fact::CanCut)),
    ),
    (
        Command::Copy,
        everywhere(ActionTitle::COPY, None, &Edit(EditRequest::Copy))
            .when(EnabledWhen(Fact::CanCopy))
            .keyed_when(Fact::CopyKeyReaches)
            .in_dialog_when(Fact::ListWindowOpen),
    ),
    (
        Command::Paste,
        everywhere(ActionTitle::PASTE, None, &Edit(EditRequest::Paste))
            .when(EnabledWhen(Fact::CanPaste)),
    ),
    // Delete's key reaches it in a list or on what Arrange's cursor is on; on another page Backspace is the page's,
    // its Delete, of the item the page stands for, its button's and menu item's alone.
    (
        Command::Delete,
        everywhere(ActionTitle::DELETE, None, &Edit(EditRequest::Delete))
            .when(Decided(delete))
            .keyed_when(Fact::DeleteKeyReaches)
            .in_dialog_when(Fact::ListWindowOpen),
    ),
    (
        Command::PreviewWords,
        everywhere(
            ActionTitle::PREVIEW_WORDS,
            Some(Icon::PlayCircle),
            &Operation(&ASK_PREVIEW_WORDS, ShownInstrument),
        )
        .when(ShownWhen(Fact::SaysWords)),
    ),
    (
        Command::Toggle,
        everywhere(ActionTitle::TOGGLE, None, &Edit(EditRequest::Toggle))
            .when(ShownWhen(Fact::OnToggle))
            .in_dialog_when(Fact::OnPageInWindow)
            .turning_on_and_off(),
    ),
    (
        Command::Play,
        everywhere(ActionTitle::PLAY, Some(Icon::Play), &Playback(Play))
            .when(Decided(play))
            .keyed_when(Fact::PlayKeyReaches)
            .in_dialog_when(Fact::SettingsWindowOpen)
            .turning_on_and_off(),
    ),
    (
        Command::Listen,
        everywhere(ActionTitle::LISTEN, Some(Icon::Play), &Playback(Listen))
            .when(Decided(listen))
            .in_dialog_when(Fact::DialogListens)
            .turning_on_and_off(),
    ),
    (
        Command::Loop,
        CommandDefinition::new(ActionTitle::LOOP, None, Arrange, &Playback(Loop))
            .when(Decided(loops))
            .turning_on_and_off(),
    ),
    (
        Command::Stop,
        everywhere(ActionTitle::STOP, Some(Icon::Stop), &Playback(Stop))
            .on_second_click(&Navigate(FirstStep))
            .in_dialog_when(Fact::SettingsWindowOpen),
    ),
    (
        Command::Silence,
        everywhere(ActionTitle::SILENCE, Some(Icon::Cross), &Playback(Silence))
            .in_dialog_when(Fact::KeysTaken),
    ),
    (
        Command::PatternsMode,
        everywhere(
            PageName::PATTERNS,
            Some(SidebarMode::Patterns.icon()),
            &OpenModal(Modal::Patterns),
        )
        .when(Decided(patterns))
        .in_dialog_when(Fact::SettingsWindowOpen)
        .turning_on_and_off(),
    ),
    (
        Command::OpenPattern,
        everywhere(MSG_WINDOW_KEYS_OPEN, None, &Answer(Choose))
            .when(ShownWhen(Fact::CanTakePattern))
            .in_dialog_when(Fact::CanTakePattern)
            .titled_when(Fact::ChoosingPattern, MSG_USE_PATTERN),
    ),
    (
        Command::ScalesMode,
        mode(PageName::SCALES, SidebarMode::Scales, &Navigate(Mode(SidebarMode::Scales))),
    ),
    (
        Command::MixersMode,
        mode(PageName::MIXERS, SidebarMode::Mixers, &Navigate(Mode(SidebarMode::Mixers))),
    ),
    (
        Command::DrawsMode,
        mode(PageName::DRAWS, SidebarMode::Draws, &Navigate(Mode(SidebarMode::Draws))),
    ),
    (
        Command::GroovesMode,
        mode(PageName::GROOVES, SidebarMode::Grooves, &Navigate(Mode(SidebarMode::Grooves))),
    ),
    (
        Command::BackToArrange,
        everywhere(ActionTitle::BACK_TO_ARRANGE, Some(Icon::Llama), &Navigate(ToArrange))
            .when(Decided(over_arrange)),
    ),
    (
        Command::InsertScene,
        CommandDefinition::new(
            ActionTitle::INSERT_SCENE,
            Some(Icon::SquarePlus),
            Arrange,
            &Operation(&INSERT_SCENE, NewScene),
        )
        .when(EnabledWhen(Fact::OnSceneOrClip)),
    ),
    (
        Command::InsertTrack,
        CommandDefinition::new(
            ActionTitle::INSERT_TRACK,
            None,
            Arrange,
            &Operation(&ADD_TRACK, NewTrack),
        )
        .when(EnabledWhen(Fact::OnTrackHeading)),
    ),
    (
        Command::Fracture,
        CommandDefinition::new(
            ActionTitle::FRACTURE,
            Some(Icon::Burst),
            Arrange,
            &Operation(&FRACTURE, ArrangedClips),
        )
        .when(EnabledWhen(Fact::OnClips)),
    ),
    (
        Command::SceneView,
        CommandDefinition::new(ActionTitle::SCENE_VIEW, Some(Icon::Eye), Arrange, &NotBuilt)
            .when(NotYet),
    ),
    (
        Command::AddClip,
        CommandDefinition::new(
            ActionTitle::ADD_CLIP,
            None,
            Arrange,
            &Operation(&ADD_CLIP, Arranged),
        )
        .when(EnabledWhen(Fact::OnEmptyCell)),
    ),
    (
        Command::AddTrack,
        CommandDefinition::new(
            ActionTitle::ADD_TRACK,
            None,
            Arrange,
            &Operation(&ADD_TRACK, NewTrack),
        )
        .when(EnabledWhen(Fact::OnAddTrack)),
    ),
    (
        Command::AddScene,
        CommandDefinition::new(
            ActionTitle::ADD_SCENE,
            None,
            Arrange,
            &Operation(&INSERT_SCENE, NewScene),
        )
        .when(EnabledWhen(Fact::OnAddScene)),
    ),
    (
        Command::Mute,
        CommandDefinition::new(ActionTitle::MUTE, None, Arrange, &Edit(EditRequest::Mute))
            .when(EnabledWhen(Fact::OnTrack))
            .turning_on_and_off(),
    ),
    (
        Command::Solo,
        CommandDefinition::new(
            ActionTitle::SOLO,
            None,
            Arrange,
            &Operation(&SOLO_TRACK, ArrangedTrack),
        )
        .when(EnabledWhen(Fact::OnTrack))
        .turning_on_and_off(),
    ),
    (
        Command::RenameTrack,
        CommandDefinition::new(
            ActionTitle::RENAME_TRACK,
            None,
            Arrange,
            &Operation(&RENAME, ArrangedItem),
        )
        .when(EnabledWhen(Fact::OnTrackHeading)),
    ),
    (
        Command::RenameScene,
        CommandDefinition::new(
            ActionTitle::RENAME_SCENE,
            None,
            Arrange,
            &Operation(&RENAME, ArrangedItem),
        )
        .when(EnabledWhen(Fact::OnSceneHeading)),
    ),
    (
        Command::RenameClip,
        CommandDefinition::new(
            ActionTitle::RENAME_CLIP,
            None,
            Arrange,
            &Operation(&RENAME, ArrangedItem),
        )
        .when(EnabledWhen(Fact::OnClip)),
    ),
    (
        Command::RenameSong,
        CommandDefinition::new(
            ActionTitle::RENAME_SONG,
            None,
            Arrange,
            &Operation(&RENAME, ArrangedItem),
        )
        .when(EnabledWhen(Fact::OnCorner)),
    ),
    (
        Command::KeyswitchMap,
        CommandDefinition::new(
            ActionTitle::KEYSWITCH_MAP,
            Some(Icon::Key),
            TrackPage,
            &OpenModal(Modal::KeyswitchMap),
        )
        .when(Decided(keyswitch_map))
        .clicked_when(Fact::OnTrackPage)
        .in_dialog_when(Fact::KeyswitchMapOpen)
        .turning_on_and_off(),
    ),
    (Command::MidiCcs, tab_window(CC_LANES, &Navigate(Window(CC_LANES)))),
    (Command::ClipSettings, tab_window(CLIP_SETTINGS, &Navigate(Window(CLIP_SETTINGS)))),
    (Command::Fades, tab_window(FADES, &Navigate(Window(FADES)))),
    (Command::ResetDraws, tab_window(RESET_DRAWS, &Navigate(Window(RESET_DRAWS)))),
    (Command::Chords, tab_window(CHORDS, &Navigate(Window(CHORDS)))),
    (Command::Arp, tab_window(ARP, &Navigate(Window(ARP)))),
    (Command::Style, tab_window(ACCOMPANIMENT, &Navigate(Window(ACCOMPANIMENT)))),
    (Command::Timing, tab_window(TIMING, &Navigate(Window(TIMING)))),
    (
        Command::OpenPlugin,
        CommandDefinition::new(
            ActionTitle::OPEN_PLUGIN,
            None,
            CommandScope::Plugin,
            &Playback(OpenPlugin),
        )
        .when(Decided(open_plugin)),
    ),
    (
        Command::MeasureLatency,
        CommandDefinition::new(
            ActionTitle::MEASURE_LATENCY,
            None,
            TrackPage,
            &Playback(PlaybackRequest::MeasureLatency),
        )
        .when(EnabledWhen(Fact::HasAudioInput)),
    ),
    (
        Command::NewDevice,
        CommandDefinition::new(
            ActionTitle::NEW_DEVICE,
            None,
            TrackPage,
            &Operation(&START_DEVICE, ShownInstrument),
        )
        .when(EnabledWhen(Fact::PlaysMidi)),
    ),
    (
        Command::SaveDevice,
        CommandDefinition::new(
            ActionTitle::SAVE,
            None,
            TrackPage,
            &Operation(&SAVE_DEVICE, ShownInstrument),
        )
        .when(EnabledWhen(Fact::CanSaveDevice)),
    ),
    (
        Command::DeleteDevice,
        CommandDefinition::new(
            ActionTitle::DELETE,
            None,
            TrackPage,
            &Operation(&DELETE_DEVICE, ShownInstrument),
        )
        .when(EnabledWhen(Fact::PlaysMidiDevice)),
    ),
    (
        Command::ResetPart,
        CommandDefinition::new(
            ActionTitle::RESET_PART,
            Some(Icon::RotateLeft),
            TrackPage,
            &Operation(&RESET_PART, PartUnderCursor),
        )
        .when(EnabledWhen(Fact::OnReset)),
    ),
    (
        Command::InsertStep,
        CommandDefinition::new(ActionTitle::INSERT_STEP, Some(Icon::SquarePlus), Steps, &NotBuilt)
            .when(EnabledWhen(Fact::OnSteps))
            .keyed_when(Fact::OnSteps)
            .in_dialog_when(Fact::OnPageInWindow),
    ),
    (
        Command::RemoveStep,
        CommandDefinition::new(ActionTitle::REMOVE_STEP, Some(Icon::SquareMinus), Steps, &NotBuilt)
            .when(EnabledWhen(Fact::CanRemoveStep))
            .keyed_when(Fact::OnSteps)
            .in_dialog_when(Fact::OnPageInWindow),
    ),
    (
        Command::CellLength,
        CommandDefinition::new(ActionTitle::CELL_LENGTH, None, Steps, &NotBuilt)
            .when(ShownWhen(Fact::HasCellLength))
            .keyed_when(Fact::HasCellLength),
    ),
    (
        Command::ReadyMade,
        CommandDefinition::new(ActionTitle::READY_MADE_BAR, None, Steps, &NotBuilt)
            .when(ShownWhen(Fact::HasReadyMade))
            .keyed_when(Fact::HasReadyMade),
    ),
    (
        Command::Manipulate,
        CommandDefinition::new(ActionTitle::MANIPULATE, Some(Icon::Shuffle), Pattern, &NotBuilt)
            .keyed_when(Fact::ManipulateKeyReaches),
    ),
    (
        Command::LoadOver,
        CommandDefinition::new(ActionTitle::LOAD_OVER, Some(Icon::FileImport), Pattern, &NotBuilt),
    ),
    (
        Command::Chord,
        on_roll(PageName::CHORD, None)
            .when(OfferedWhen { shown: Fact::HasChords, enabled: Fact::OnRoll })
            .keyed_when(Fact::HasChords)
            .turning_on_and_off(),
    ),
    (
        Command::Split,
        on_roll(ActionTitle::SPLIT, Some(Icon::Divide))
            .when(OfferedWhen { shown: Fact::HasNoteLengths, enabled: Fact::OnRoll }),
    ),
    (Command::Sharp, on_roll(ActionTitle::SHARP, None).when(EnabledWhen(Fact::OnNote))),
    (Command::Flat, on_roll(ActionTitle::FLAT, None).when(EnabledWhen(Fact::OnNote))),
    (
        Command::Glide,
        on_roll(labels::MSG_GLIDE_PATTERN_ROW_LABEL, None).when(EnabledWhen(Fact::OnNote)),
    ),
    (
        Command::Accent,
        on_roll(labels::MSG_ACCENT_PATTERN_ROW_LABEL, None).when(EnabledWhen(Fact::OnNote)),
    ),
    (
        Command::Ratchet,
        CommandDefinition::new(labels::MSG_RATCHET_PATTERN_ROW_LABEL, None, Pattern, &PressHere)
            .when(EnabledWhen(Fact::OnNote))
            .keyed_when(Fact::OnRoll),
    ),
    (
        Command::HearVoice,
        CommandDefinition::new(ActionTitle::HEAR_VOICE, None, Pattern, &NotBuilt)
            .when(EnabledWhen(Fact::OnKit))
            .keyed_when(Fact::OnKit),
    ),
    (
        Command::MidiRecording,
        everywhere(labels::MSG_MIDI_RECORDING_LABEL, None, &Operation(&CYCLE_MIDI_RECORDING, Song))
            .when(Decided(recording_mark)),
    ),
    (
        Command::AuditionNotes,
        everywhere(
            labels::MSG_AUDITION_NOTES_LABEL,
            None,
            &Operation(&TOGGLE_AUDITION_NOTES, Song),
        )
        .when(Decided(audition_mark))
        .turning_on_and_off(),
    ),
    (
        Command::OpenOrCloseSection,
        CommandDefinition::new(
            ActionTitle::OPEN_OR_CLOSE_SECTION,
            None,
            Sections,
            &Navigate(Section),
        )
        .when(EnabledWhen(Fact::OnSection))
        .turning_on_and_off(),
    ),
    (
        Command::SwitchTab,
        CommandDefinition::new(ActionTitle::NEXT_TAB, None, Tabs, &Navigate(Tab))
            .clicked_when(Fact::UnderTabs)
            .in_dialog_when(Fact::HasOtherTabs),
    ),
    // The common editing keys, which what the cursor is on takes: a field, a cell of a drawing or a step of a row.
    (
        Command::Adjust,
        on_values(ActionTitle::ADJUST, Fact::CanAdjust).clicked_when(Fact::ClickAdjusts),
    ),
    (
        Command::Clear,
        on_values(ActionTitle::CLEAR, Fact::CanClear)
            .clicked_when(Fact::ClickClears)
            .titled_when(Fact::ClearGivesDefault, ActionTitle::DEFAULT),
    ),
    (
        Command::EditCell,
        on_values(MSG_WINDOW_KEYS_EDIT, Fact::CanEditCell).keyed_when(Fact::CanEditCell),
    ),
    (
        Command::Rename,
        CommandDefinition::new(ActionTitle::RENAME, None, Values, &Edit(EditRequest::Rename))
            .when(ShownWhen(Fact::HasName))
            .keyed_when(Fact::HasName)
            .clicked_when(Fact::HasName),
    ),
    (
        Command::MoveRow,
        CommandDefinition::new(
            ActionTitle::MOVE_ROW,
            None,
            MovedRows,
            &Edit(EditRequest::PickUpRow),
        )
        .when(ShownWhen(Fact::OnMovableRow))
        .keyed_when(Fact::OnMovableRow),
    ),
    (
        Command::CarryRow,
        CommandDefinition::new(LegendWord::CARRY, None, MovedRows, &Navigate(CarriedRow))
            .when(ShownWhen(Fact::CarryingRow))
            .keyed_when(Fact::CarryingRow)
            .in_dialog_when(Fact::CarryingRow),
    ),
    (
        Command::DropRow,
        CommandDefinition::new(LegendWord::DROP, None, MovedRows, &Edit(EditRequest::DropRow))
            .when(ShownWhen(Fact::CarryingRow))
            .keyed_when(Fact::CarryingRow)
            .in_dialog_when(Fact::CarryingRow),
    ),
    (
        Command::Add,
        CommandDefinition::new(ActionTitle::ADD, None, Items, &Edit(EditRequest::Add))
            .when(ShownWhen(Fact::CanAdd))
            .keyed_when(Fact::AddKeyReaches)
            .clicked_when(Fact::AddKeyReaches)
            .in_dialog_when(Fact::ListWindowOpen),
    ),
    (
        Command::AddGroup,
        CommandDefinition::new(
            ActionTitle::ADD_GROUP,
            Some(Icon::FolderPlus),
            Lists,
            &Operation(&ADD_GROUP, Song),
        )
        .when(ShownWhen(Fact::CanAddGroup))
        .in_dialog_when(Fact::CanAddGroup),
    ),
    (
        Command::PreviousMode,
        CommandDefinition::new(
            ActionTitle::PREVIOUS_MODE,
            None,
            SidebarModes,
            &Navigate(PreviousMode),
        ),
    ),
    (
        Command::NextMode,
        CommandDefinition::new(ActionTitle::NEXT_MODE, None, SidebarModes, &Navigate(NextMode)),
    ),
    (
        Command::RenameRow,
        CommandDefinition::new(ActionTitle::RENAME, None, Lists, &Operation(&RENAME, ListRow))
            .when(ShownWhen(Fact::OffersRename))
            .in_dialog_when(Fact::ListWindowOpen),
    ),
    (
        Command::RenameGroup,
        CommandDefinition::new(
            ActionTitle::RENAME_GROUP,
            None,
            Lists,
            &Operation(&RENAME_GROUP, GroupHeading),
        )
        .when(ShownWhen(Fact::OnGroupHeading))
        .in_dialog_when(Fact::OnGroupHeading),
    ),
    (
        Command::DeleteGroup,
        CommandDefinition::new(
            ActionTitle::DELETE_GROUP,
            None,
            Lists,
            &Operation(&DELETE_GROUP, GroupHeading),
        )
        .when(ShownWhen(Fact::OnGroupHeading))
        .in_dialog_when(Fact::OnGroupHeading),
    ),
];

impl Command {
    /// The command's definition; none for a command the table has no row of, which the walks of every command
    /// report.
    pub fn definition(self) -> Option<&'static CommandDefinition> {
        lookup(&DEFINITIONS, &self)
    }

    /// The command's text where the person is.
    pub fn text(self, context: &CommandContext) -> &'static str {
        self.definition().map_or("", |definition| {
            let other = definition.text_when.filter(|(fact, _)| context.has(*fact));
            other.map_or(definition.text, |(_, text)| text)
        })
    }

    /// What the command does.
    pub fn action(self) -> Option<&'static CommandAction> {
        self.definition().map(|definition| definition.action)
    }

    pub fn second_click_action(self) -> Option<&'static CommandAction> {
        let definition = self.definition()?;
        match definition.second_click {
            SecondClick::SameAsFirst => Some(definition.action),
            SecondClick::Own(action) => Some(action),
            SecondClick::Nothing => None,
        }
    }

    /// Whether what the command does is built.
    pub fn is_built(self) -> bool {
        self.action().is_some_and(|action| !matches!(action, NotBuilt))
    }

    /// The part of the program the command belongs to.
    pub fn scope(self) -> Option<CommandScope> {
        self.definition().map(|definition| definition.scope)
    }

    /// Every command, in the order a key is matched.
    pub fn in_key_order() -> impl Iterator<Item = Command> {
        DEFINITIONS.iter().map(|(command, _)| *command)
    }

    /// The icon its button shows, where it has one.
    pub fn icon(self) -> Option<Icon> {
        self.definition().and_then(|definition| definition.icon)
    }

    /// Whether the command can be used where the person is: on while the dialog it asks a file by is open, hidden where
    /// its part of the program is not shown, else as its rule says.
    pub fn availability(self, context: &CommandContext) -> Availability {
        match self.definition() {
            _ if context.asks_file_for(self) => Availability::Active,
            Some(definition) if definition.scope.is_shown(context) => {
                definition.availability.availability(context)
            }
            _ => Availability::Hidden,
        }
    }

    /// The fact that lets the command act while a dialog is open over the page, where one does.
    fn in_dialog_fact(self) -> Option<Fact> {
        self.definition().and_then(|definition| definition.in_dialog)
    }

    /// Whether the command waits for the dialog open over the page to close, or the row picked up to be dropped: every
    /// one does that the dialog does not offer and that does not act over every dialog, such as Silence.
    pub fn is_behind_dialog(self, context: &CommandContext) -> bool {
        let is_offered = self.in_dialog_fact().is_some_and(|fact| context.has(fact));
        context.has(Fact::KeysTaken) && !is_offered
    }

    /// Whether the command is one of the dialog open's own.
    pub fn is_of_dialog(self, context: &CommandContext) -> bool {
        context.has(Fact::KeysTaken)
            && self
                .in_dialog_fact()
                .is_some_and(|fact| fact.is_of_one_dialog() && context.has(fact))
    }

    /// Whether a window of settings closes as the command's button, outside it, is pressed, before the command acts: not
    /// for one that acts beside such a window, nor for an operation that runs over every dialog, nor for one that closes
    /// the window itself, as Back does and the command that opened it.
    pub fn closes_settings_window(self, context: &CommandContext) -> bool {
        let is_beside_window = match self.in_dialog_fact() {
            Some(fact @ (Fact::SettingsWindowOpen | Fact::KeyswitchMapOpen)) => context.has(fact),
            Some(Fact::KeysTaken) => matches!(self.action(), Some(Operation(..))),
            _ => false,
        };
        !is_beside_window && !matches!(self.action(), Some(Navigate(Back)))
    }

    /// Whether a click on the page does what the command does where the person is, as one on a dropdown does what
    /// stepping its value does.
    pub fn is_clicked(self, context: &CommandContext) -> bool {
        self.definition()
            .and_then(|definition| definition.clicked)
            .is_some_and(|fact| context.has(fact))
    }

    /// Whether the command's keys reach it where the person is, wherever it can be used.
    pub fn is_keyed(self, context: &CommandContext) -> bool {
        self.definition()
            .and_then(|definition| definition.keys_reach)
            .is_none_or(|fact| context.has(fact))
    }
}

/// Play's availability: active while what it stops plays, else enabled, on every page. Its keys reach it only from a
/// scene, on Arrange or a scene's page with the cursor on no switch, so that Space starts and stops nothing anywhere
/// else.
fn play(context: &CommandContext) -> Availability {
    Availability::active_if(context.has(Fact::Playing))
}

/// Listen's availability: shown only where the page has something of its own to listen to, active while a Listen plays.
fn listen(context: &CommandContext) -> Availability {
    if context.has(Fact::Listens) {
        Availability::active_if(context.has(Fact::Listening))
    } else {
        Availability::Hidden
    }
}

fn patterns(context: &CommandContext) -> Availability {
    Availability::active_if(context.has(Fact::BrowsingPatterns))
}

/// The Keyswitch map's availability: shown where the page has a sound of its own to map.
fn keyswitch_map(context: &CommandContext) -> Availability {
    if context.has(Fact::HasOwnSound) {
        Availability::Enabled
    } else {
        Availability::Hidden
    }
}

/// Open's availability on a plugin: loading while the plugin named there loads, also where another is still loaded; else
/// enabled where one has loaded.
fn open_plugin(context: &CommandContext) -> Availability {
    if context.has(Fact::PluginLoading) {
        Availability::Loading
    } else {
        Availability::enabled_if(context.has(Fact::PluginLoaded))
    }
}

/// Loop's availability: active while something plays, wherever Arrange's cursor is, L then stopping it; else enabled
/// where the cursor is on what can loop.
fn loops(context: &CommandContext) -> Availability {
    if context.has(Fact::Playing) {
        Availability::Active
    } else {
        Availability::enabled_if(context.has(Fact::OnLoopable))
    }
}

/// Delete's availability: shown where there is something to delete, dim on what the set refuses to delete, where its key
/// says why.
fn delete(context: &CommandContext) -> Availability {
    if !context.has(Fact::CanDelete) {
        Availability::Hidden
    } else if context.has(Fact::DeleteRefused) {
        Availability::Idle
    } else {
        Availability::Enabled
    }
}

fn recording_mark(context: &CommandContext) -> Availability {
    if HAS_EXTERNAL_MIDI {
        Availability::active_if(context.has(Fact::RecordsKeys))
    } else {
        Availability::Hidden
    }
}

fn audition_mark(context: &CommandContext) -> Availability {
    Availability::active_if(context.has(Fact::AuditionsNotes))
}

/// The legend's square's availability: active while the legend is shown.
fn legend(context: &CommandContext) -> Availability {
    Availability::active_if(context.has(Fact::LegendShown))
}

/// Back to Arrange's availability: lit while another page is shown, disabled on Arrange itself.
fn over_arrange(context: &CommandContext) -> Availability {
    if context.has(Fact::OnArrange) {
        Availability::Disabled
    } else {
        Availability::Active
    }
}
