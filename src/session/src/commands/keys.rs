// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key table: the keys each command is pressed with, and the one label several keys share where they do (1675 A,
//! 2261 A).

use llamatron_model::commands::command::Command;
use llamatron_strings::text::legends::KeyName;

use crate::input::key::Key;

/// The digits that choose the sidebar's mode icons, in their order.
pub const ICON_DIGITS: [Key; 6] = [
    Key::Character('1'),
    Key::Character('2'),
    Key::Character('3'),
    Key::Character('4'),
    Key::Character('5'),
    Key::Character('6'),
];

/// A command's keys, and the one label they are shown by where they share one, such as 1-6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandKeys {
    pub keys: &'static [Key],
    pub label: Option<&'static str>,
}

impl CommandKeys {
    /// Keys each shown by its own name.
    const fn new(keys: &'static [Key]) -> CommandKeys {
        CommandKeys { keys, label: None }
    }

    /// Keys shown together by one label.
    const fn labelled(keys: &'static [Key], label: &'static str) -> CommandKeys {
        CommandKeys { keys, label: Some(label) }
    }
}

/// No keys, for a command given only by its button or menu item.
const NO_KEYS: CommandKeys = CommandKeys::new(&[]);

/// The one key table: each command pressed with keys, with its keys.
static KEY_TABLE: [(Command, CommandKeys); 63] = [
    (Command::About, CommandKeys::new(&[Key::F3])),
    (Command::Quit, CommandKeys::new(&[Key::Command('q')])),
    (Command::Open, CommandKeys::new(&[Key::Control('o'), Key::Command('o')])),
    (Command::Save, CommandKeys::new(&[Key::Control('s'), Key::Command('s')])),
    (Command::NewSet, CommandKeys::new(&[Key::Command('n')])),
    (Command::ChooseInDialog, CommandKeys::new(&[Key::Enter, Key::Space])),
    (Command::LargerType, CommandKeys::new(&[Key::Control('+'), Key::Command('+')])),
    (Command::SmallerType, CommandKeys::new(&[Key::Control('-'), Key::Command('-')])),
    (Command::KeysList, CommandKeys::new(&[Key::F1, Key::ShiftCommand('/')])),
    (Command::Back, CommandKeys::new(&[Key::Escape])),
    (Command::Jump, CommandKeys::new(&[Key::Character('j')])),
    (Command::Undo, CommandKeys::new(&[Key::Control('z'), Key::Command('z')])),
    (Command::Redo, CommandKeys::new(&[Key::Control('y'), Key::ShiftCommand('z')])),
    (Command::Cut, CommandKeys::new(&[Key::Character('x')])),
    (Command::Copy, CommandKeys::new(&[Key::Character('c')])),
    (Command::Paste, CommandKeys::new(&[Key::Character('v')])),
    (Command::Delete, CommandKeys::new(&[Key::Backspace])),
    (Command::PreviewPattern, CommandKeys::new(&[Key::Character('p')])),
    (Command::Toggle, CommandKeys::new(&[Key::Space])),
    (Command::Play, CommandKeys::new(&[Key::Space])),
    (Command::Listen, CommandKeys::new(&[Key::Character('l')])),
    (Command::Stop, CommandKeys::new(&[Key::Space, Key::Character('l')])),
    (Command::Silence, CommandKeys::new(&[Key::Control('t')])),
    (Command::ChooseMode, CommandKeys::labelled(&ICON_DIGITS, KeyName::ONE_TO_SIX)),
    (Command::InsertScene, CommandKeys::new(&[Key::Character('i')])),
    (Command::InsertTrack, CommandKeys::new(&[Key::Character('i')])),
    (Command::InsertStep, CommandKeys::new(&[Key::Character('i')])),
    (Command::OpenInstrument, CommandKeys::new(&[Key::Character('i')])),
    (Command::BlankPattern, CommandKeys::new(&[Key::Character('b')])),
    (Command::Fracture, CommandKeys::new(&[Key::Character('f')])),
    (Command::SceneView, CommandKeys::new(&[Key::Character('w')])),
    (Command::AddClip, CommandKeys::new(&[Key::Enter])),
    (Command::AddTrack, CommandKeys::new(&[Key::Enter])),
    (Command::AddScene, CommandKeys::new(&[Key::Enter])),
    (Command::AddPattern, CommandKeys::new(&[Key::Character('p')])),
    (Command::Mute, CommandKeys::new(&[Key::Character('m')])),
    (Command::Munge, CommandKeys::new(&[Key::Character('m')])),
    (Command::Solo, CommandKeys::new(&[Key::Character('s')])),
    (Command::Size, CommandKeys::new(&[Key::Character('s')])),
    (Command::RenameTrack, CommandKeys::new(&[Key::Character('n')])),
    (Command::RenameScene, CommandKeys::new(&[Key::Character('n')])),
    (Command::RenameRow, CommandKeys::new(&[Key::Character('n')])),
    (Command::RenameGroup, CommandKeys::new(&[Key::Character('n')])),
    (Command::KeyswitchMap, CommandKeys::new(&[Key::Character('k')])),
    (Command::Keyswitch, CommandKeys::new(&[Key::Character('k')])),
    (Command::ResetPart, CommandKeys::new(&[Key::Character('r')])),
    (Command::NextTab, CommandKeys::new(&[Key::Tab])),
    (Command::RemoveStep, CommandKeys::new(&[Key::Character('d')])),
    (Command::LoadOver, CommandKeys::new(&[Key::Character('o')])),
    (Command::Chord, CommandKeys::new(&[Key::Character('h')])),
    (Command::HearVoice, CommandKeys::new(&[Key::Character('h')])),
    (Command::Grab, CommandKeys::new(&[Key::Character('g')])),
    (Command::Group, CommandKeys::new(&[Key::Character('g')])),
    (Command::Split, CommandKeys::new(&[Key::Character('x')])),
    (Command::SharpOrFlat, CommandKeys::new(&[Key::Character('.')])),
    (Command::EntrySize, CommandKeys::new(&[Key::Character('e')])),
    (Command::Adjust, CommandKeys::new(&[Key::Character('['), Key::Character(']')])),
    (Command::OpenOrCloseSection, CommandKeys::new(&[Key::Space, Key::Enter])),
    (Command::Add, CommandKeys::new(&[Key::Character('a')])),
    (Command::ChooseIcon, CommandKeys::new(&[Key::Enter, Key::Space])),
    (Command::PreviousMode, CommandKeys::new(&[Key::Character('[')])),
    (Command::NextMode, CommandKeys::new(&[Key::Character(']')])),
    (Command::CopyGroup, CommandKeys::new(&[Key::Character('c')])),
];

/// The keys a command is pressed with; none for a command given only by its button or menu item.
pub fn command_keys(command: Command) -> CommandKeys {
    KEY_TABLE.iter().find(|(each, _)| *each == command).map_or(NO_KEYS, |(_, keys)| *keys)
}
