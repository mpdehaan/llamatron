// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key table: the keys each command is pressed with (1675 A, 2261 A).

use llamatron_model::commands::availability::{CommandContext, Fact};
use llamatron_model::commands::command::Command;
use llamatron_strings::utils::pairs::lookup;

use crate::input::key::Key;

const RATCHET_KEYS: [Key; 9] = [
    Key::Character('1'),
    Key::Character('2'),
    Key::Character('3'),
    Key::Character('4'),
    Key::Character('5'),
    Key::Character('6'),
    Key::Character('7'),
    Key::Character('8'),
    Key::Character('9'),
];

static KEY_TABLE: [(Command, &[Key]); 89] = [
    (Command::About, &[Key::F3]),
    (Command::Quit, &[Key::Command('q')]),
    (Command::Open, &[Key::Control('o'), Key::Command('o')]),
    (Command::ImportMidi, &[Key::Control('i'), Key::Command('i')]),
    (Command::Save, &[Key::Control('s'), Key::Command('s')]),
    (Command::NewSet, &[Key::Command('n')]),
    (Command::ChooseInDialog, &[Key::Space, Key::Enter]),
    (Command::CloseNotice, &[Key::Enter]),
    (Command::NextPart, &[Key::Tab]),
    (Command::StepNote, &[Key::Left, Key::Right]),
    (Command::StepOctave, &[Key::Up, Key::Down]),
    (Command::ChooseNote, &[Key::Enter]),
    (Command::RenameSlot, &[Key::Character('n')]),
    (Command::LargerType, &[Key::Control('+'), Key::Command('+')]),
    (Command::SmallerType, &[Key::Control('-'), Key::Command('-')]),
    (Command::KeysList, &[Key::F1, Key::ShiftCommand('/')]),
    (Command::Back, &[Key::Escape]),
    (Command::Jump, &[Key::Character('j')]),
    (Command::Home, &[Key::Home]),
    (Command::Undo, &[Key::Control('z'), Key::Command('z')]),
    (Command::Redo, &[Key::Control('y'), Key::ShiftCommand('z')]),
    (Command::Cut, &[Key::Control('x')]),
    (Command::Copy, &[Key::Control('c')]),
    (Command::Paste, &[Key::Control('v')]),
    (Command::Delete, &[Key::Backspace]),
    (Command::PreviewWords, &[Key::Character('p')]),
    (Command::Toggle, &[Key::Space]),
    (Command::Play, &[Key::Space]),
    (Command::Listen, &[Key::Character('l')]),
    (Command::Loop, &[Key::Character('l')]),
    (Command::Silence, &[Key::Control('t')]),
    (Command::PatternsMode, &[Key::Control('p')]),
    (Command::OpenPattern, &[Key::Enter]),
    (Command::ScalesMode, &[Key::Control('l')]),
    (Command::MixersMode, &[Key::Control('m')]),
    (Command::DrawsMode, &[Key::Control('d')]),
    (Command::GroovesMode, &[Key::Control('r')]),
    (Command::BackToArrange, &[Key::Control('a')]),
    (Command::GlobalSettings, &[Key::Control('f')]),
    (Command::Export, &[Key::Control('e')]),
    (Command::GlassColor, &[Key::Control('k')]),
    (Command::InsertScene, &[Key::Character('i')]),
    (Command::InsertTrack, &[Key::Character('i')]),
    (Command::InsertStep, &[Key::Character('i')]),
    (Command::Fracture, &[Key::Character('f')]),
    (Command::SceneView, &[Key::Character('w')]),
    (Command::AddClip, &[Key::Enter]),
    (Command::AddTrack, &[Key::Enter]),
    (Command::AddScene, &[Key::Enter]),
    (Command::Mute, &[Key::Character('m')]),
    (Command::Manipulate, &[Key::Character('m')]),
    (Command::Solo, &[Key::Character('s')]),
    (Command::CellLength, &[Key::Character('s')]),
    (Command::ReadyMade, &[Key::Character('r')]),
    (Command::RenameTrack, &[Key::Character('n')]),
    (Command::RenameScene, &[Key::Character('n')]),
    (Command::RenameClip, &[Key::Character('n')]),
    (Command::RenameSong, &[Key::Character('n')]),
    (Command::RenameRow, &[Key::Character('n')]),
    (Command::RenameGroup, &[Key::Character('n')]),
    (Command::DeleteGroup, &[Key::Backspace]),
    (Command::KeyswitchMap, &[Key::Character('k')]),
    (Command::ResetPart, &[Key::Character('r')]),
    (Command::SwitchTab, &[Key::Tab, Key::ShiftTab]),
    (Command::Scroll, &[Key::PageUp, Key::PageDown]),
    (Command::Octave, &[Key::PageUp, Key::PageDown]),
    (Command::Section, &[Key::PageUp, Key::PageDown]),
    (Command::RemoveStep, &[Key::Character('d')]),
    (Command::LoadOver, &[Key::Character('o')]),
    (Command::Chord, &[Key::Character('c')]),
    (Command::HearVoice, &[Key::Character('h')]),
    (Command::AddGroup, &[Key::Control('j')]),
    (Command::Split, &[Key::Character('x')]),
    (Command::Sharp, &[Key::Character('s')]),
    (Command::Flat, &[Key::Character('f')]),
    (Command::Glide, &[Key::Character('g')]),
    (Command::Accent, &[Key::Character('a')]),
    (Command::Ratchet, &RATCHET_KEYS),
    (Command::Adjust, &[Key::Character('['), Key::Character(']')]),
    (Command::Clear, &[Key::Backspace]),
    (Command::EditCell, &[Key::Space, Key::Enter]),
    (Command::Rename, &[Key::Character('n')]),
    (Command::MoveRow, &[Key::Character('m')]),
    (Command::CarryRow, &[Key::Left, Key::Right]),
    (Command::DropRow, &[Key::Enter]),
    (Command::OpenOrCloseSection, &[Key::Space, Key::Enter]),
    (Command::Add, &[Key::Control('n')]),
    (Command::PreviousMode, &[Key::Character('[')]),
    (Command::NextMode, &[Key::Character(']')]),
];

/// The keys that act only where a fact of their own is true, where another key of the command may act alone.
static KEY_FACTS: [(Command, Key, Fact); 2] = [
    (Command::EditCell, Key::Space, Fact::CanToggleCell),
    (Command::EditCell, Key::Enter, Fact::CanOpenCell),
];

/// The keys of a command that act where the person is.
pub fn acting_keys(command: Command, context: &CommandContext) -> Vec<Key> {
    let acts = |key: &Key| {
        let mut own = KEY_FACTS.iter().filter(|(of, named, _)| *of == command && named == key);
        own.all(|(_, _, fact)| context.has(*fact))
    };
    command_keys(command).iter().copied().filter(acts).collect()
}

/// None for a command given only by its button or menu item.
pub fn command_keys(command: Command) -> &'static [Key] {
    lookup(&KEY_TABLE, &command).copied().unwrap_or_default()
}

pub fn is_bound(key: Key) -> bool {
    pressed_by(key).next().is_some()
}

/// The commands a key presses on some part of the program, in the key table's order.
pub fn pressed_by(key: Key) -> impl Iterator<Item = Command> {
    KEY_TABLE.iter().filter(move |(_, keys)| keys.contains(&key)).map(|(command, _)| *command)
}
