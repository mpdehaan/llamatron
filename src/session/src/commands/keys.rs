// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key table: the keys each command is pressed with (1675 A, 2261 A).

use llamatron_model::commands::availability::CommandScope;
use llamatron_model::commands::command::Command;
use llamatron_strings::utils::pairs::lookup;

use crate::input::key::Key;

/// A command's keys, each shown by its own name, and the other keys it is pressed with in their place on one part of
/// the program, where it has any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandKeys {
    pub keys: &'static [Key],
    pub on_part: Option<(CommandScope, &'static [Key])>,
}

impl CommandKeys {
    /// Keys each shown by its own name.
    const fn new(keys: &'static [Key]) -> CommandKeys {
        CommandKeys { keys, on_part: None }
    }

    /// The keys, others standing in their place on a part of the program.
    const fn with_keys_on(self, part: CommandScope, keys: &'static [Key]) -> CommandKeys {
        CommandKeys { on_part: Some((part, keys)), ..self }
    }

    /// Whether a key presses the command on some part of the program.
    fn has(&self, key: Key) -> bool {
        self.keys.contains(&key) || self.on_part.is_some_and(|(_, keys)| keys.contains(&key))
    }
}

/// No keys, for a command given only by its button or menu item.
const NO_KEYS: CommandKeys = CommandKeys::new(&[]);

/// The one key table: each command pressed with keys, with its keys.
static KEY_TABLE: [(Command, CommandKeys); 87] = [
    (Command::About, CommandKeys::new(&[Key::F3])),
    (Command::Quit, CommandKeys::new(&[Key::Command('q')])),
    (Command::Open, CommandKeys::new(&[Key::Control('o'), Key::Command('o')])),
    (Command::ImportMidi, CommandKeys::new(&[Key::Control('i'), Key::Command('i')])),
    (Command::Save, CommandKeys::new(&[Key::Control('s'), Key::Command('s')])),
    (Command::NewSet, CommandKeys::new(&[Key::Command('n')])),
    (Command::ChooseInDialog, CommandKeys::new(&[Key::Enter, Key::Space])),
    (Command::CloseNotice, CommandKeys::new(&[Key::Enter])),
    (Command::LargerType, CommandKeys::new(&[Key::Control('+'), Key::Command('+')])),
    (Command::SmallerType, CommandKeys::new(&[Key::Control('-'), Key::Command('-')])),
    (Command::KeysList, CommandKeys::new(&[Key::F1, Key::ShiftCommand('/')])),
    (Command::Back, CommandKeys::new(&[Key::Escape])),
    (Command::Jump, CommandKeys::new(&[Key::Character('j')])),
    (Command::Home, CommandKeys::new(&[Key::Home])),
    (Command::Undo, CommandKeys::new(&[Key::Control('z'), Key::Command('z')])),
    (Command::Redo, CommandKeys::new(&[Key::Control('y'), Key::ShiftCommand('z')])),
    (Command::Cut, CommandKeys::new(&[Key::Character('x')])),
    // A letter where Arrange's cursor copies a clip; Ctrl+C in a list or on the page of the thing copied, where
    // letters type.
    (
        Command::Copy,
        CommandKeys::new(&[Key::Control('c')])
            .with_keys_on(CommandScope::Arrange, &[Key::Character('c')]),
    ),
    (Command::Paste, CommandKeys::new(&[Key::Character('v')])),
    (Command::Delete, CommandKeys::new(&[Key::Backspace])),
    (Command::PreviewPattern, CommandKeys::new(&[Key::Character('p')])),
    (Command::PreviewWords, CommandKeys::new(&[Key::Character('p')])),
    (Command::Toggle, CommandKeys::new(&[Key::Space])),
    (Command::Play, CommandKeys::new(&[Key::Space])),
    (Command::Listen, CommandKeys::new(&[Key::Character('l')])),
    (Command::Loop, CommandKeys::new(&[Key::Character('l')])),
    (Command::Silence, CommandKeys::new(&[Key::Control('t')])),
    (Command::PatternsMode, CommandKeys::new(&[Key::Control('p')])),
    (Command::ScalesMode, CommandKeys::new(&[Key::Control('l')])),
    (Command::MixersMode, CommandKeys::new(&[Key::Control('m')])),
    (Command::DrawsMode, CommandKeys::new(&[Key::Control('d')])),
    (Command::GeneratorsMode, CommandKeys::new(&[Key::Control('g')])),
    (Command::GroovesMode, CommandKeys::new(&[Key::Control('r')])),
    (Command::BackToArrange, CommandKeys::new(&[Key::Control('a')])),
    (Command::SetSettings, CommandKeys::new(&[Key::Control('f')])),
    (Command::Export, CommandKeys::new(&[Key::Control('x')])),
    (Command::GlassColor, CommandKeys::new(&[Key::Control('k')])),
    (Command::SongWizard, CommandKeys::new(&[Key::Control('w')])),
    (Command::InsertScene, CommandKeys::new(&[Key::Character('i')])),
    (Command::InsertTrack, CommandKeys::new(&[Key::Character('i')])),
    (Command::InsertStep, CommandKeys::new(&[Key::Character('i')])),
    (Command::OpenInstrument, CommandKeys::new(&[Key::Character('i')])),
    (Command::Fracture, CommandKeys::new(&[Key::Character('f')])),
    (Command::SceneView, CommandKeys::new(&[Key::Character('w')])),
    (Command::AddClip, CommandKeys::new(&[Key::Enter])),
    (Command::AddTrack, CommandKeys::new(&[Key::Enter])),
    (Command::AddScene, CommandKeys::new(&[Key::Enter])),
    (Command::Mute, CommandKeys::new(&[Key::Character('m')])),
    (Command::Manipulate, CommandKeys::new(&[Key::Character('m')])),
    (Command::Solo, CommandKeys::new(&[Key::Character('s')])),
    (Command::Size, CommandKeys::new(&[Key::Character('s')])),
    (Command::CellLength, CommandKeys::new(&[Key::Character('s')])),
    (Command::ReadyMade, CommandKeys::new(&[Key::Character('r')])),
    (Command::PickProgression, CommandKeys::new(&[Key::Character('h')])),
    (Command::RenameTrack, CommandKeys::new(&[Key::Character('n')])),
    (Command::RenameScene, CommandKeys::new(&[Key::Character('n')])),
    (Command::RenameRow, CommandKeys::new(&[Key::Character('n')])),
    (Command::RenameGroup, CommandKeys::new(&[Key::Character('n')])),
    (Command::DeleteGroup, CommandKeys::new(&[Key::Backspace])),
    (Command::KeyswitchMap, CommandKeys::new(&[Key::Character('k')])),
    (Command::Keyswitch, CommandKeys::new(&[Key::Character('k')])),
    (Command::ResetPart, CommandKeys::new(&[Key::Character('r')])),
    (Command::SwitchTab, CommandKeys::new(&[Key::Tab, Key::ShiftTab])),
    (Command::Scroll, CommandKeys::new(&[Key::PageUp, Key::PageDown])),
    (Command::Octave, CommandKeys::new(&[Key::PageUp, Key::PageDown])),
    (Command::Section, CommandKeys::new(&[Key::PageUp, Key::PageDown])),
    (Command::RemoveStep, CommandKeys::new(&[Key::Character('d')])),
    (Command::LoadOver, CommandKeys::new(&[Key::Character('o')])),
    (Command::Chord, CommandKeys::new(&[Key::Character('h')])),
    (Command::HearVoice, CommandKeys::new(&[Key::Character('h')])),
    (Command::Grab, CommandKeys::new(&[Key::Character('g')])),
    (Command::AddGroup, CommandKeys::new(&[Key::Control('j')])),
    (Command::Split, CommandKeys::new(&[Key::Character('x')])),
    (Command::SharpOrFlat, CommandKeys::new(&[Key::Character('.')])),
    (Command::EntrySize, CommandKeys::new(&[Key::Character('e')])),
    (Command::Adjust, CommandKeys::new(&[Key::Character('['), Key::Character(']')])),
    (Command::Clear, CommandKeys::new(&[Key::Backspace])),
    (Command::EditCell, CommandKeys::new(&[Key::Space, Key::Enter])),
    (Command::Rename, CommandKeys::new(&[Key::Character('n')])),
    (Command::MoveRow, CommandKeys::new(&[Key::Character('m')])),
    (Command::CarryRow, CommandKeys::new(&[Key::Up, Key::Down])),
    (Command::DropRow, CommandKeys::new(&[Key::Enter])),
    (Command::OpenOrCloseSection, CommandKeys::new(&[Key::Space, Key::Enter])),
    (Command::Add, CommandKeys::new(&[Key::Control('n')])),
    (Command::ChooseIcon, CommandKeys::new(&[Key::Enter, Key::Space])),
    (Command::PreviousMode, CommandKeys::new(&[Key::Character('[')])),
    (Command::NextMode, CommandKeys::new(&[Key::Character(']')])),
];

/// The keys a command is pressed with; none for a command given only by its button or menu item.
pub fn command_keys(command: Command) -> CommandKeys {
    lookup(&KEY_TABLE, &command).copied().unwrap_or(NO_KEYS)
}

/// Whether some command is pressed with a key.
pub fn is_bound(key: Key) -> bool {
    pressed_by(key).next().is_some()
}

/// The commands a key presses on some part of the program, in the key table's order.
pub fn pressed_by(key: Key) -> impl Iterator<Item = Command> {
    KEY_TABLE.iter().filter(move |(_, keys)| keys.has(key)).map(|(command, _)| *command)
}
