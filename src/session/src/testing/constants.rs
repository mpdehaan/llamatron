// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names in the set every case starts from, and the texts the cases type and read.

/// The patterns: the set's first, a note on the first step of each beat, which main1 plays on scene-1 and scene-2; the
/// second and the third of main1's first clip; the one that no clip plays; and the kit's.
pub const TUNE: &str = "pattern-1";
pub const BASS: &str = "bass";
pub const LEAD: &str = "lead";
pub const SOLO: &str = "solo";
pub const BEAT: &str = "drum1-1";
/// The first melodic track, the second, and a third added; and the kit's track, the name of its patterns' group too.
pub const MAIN: &str = "main1";
pub const SECOND_MAIN: &str = "main2";
pub const NEW_MAIN: &str = "main3";
pub const DRUM_GROUP: &str = "drum1";
/// The kit's track and the second scene, by their numbers.
pub(super) const DRUM_TRACK: i64 = 2;
pub(super) const SECOND_SCENE: i64 = 2;
/// The list of effects in an instrument's sound, the name of one, and the effects in the first two slots of main1's.
pub(super) const EFFECTS: &str = "effects";
pub(super) const EFFECT: &str = "effect";
pub const CHORUS: &str = "chorus";
pub const MULTITAP: &str = "multitap";
/// What the status says where a drag is refused.
pub const KIT_REFUSED: &str = "drum kit patterns cannot be applied to melodic tracks";
pub const MELODIC_REFUSED: &str = "melodic patterns cannot be applied to drum kit tracks";
pub const GROOVE_REFUSED: &str = "nothing here takes a groove";
pub const SCALE_REFUSED: &str = "nothing here takes a scale";
/// A single note, where what is heard is no pattern.
pub const NOTE_HEARD: &str = "a note";
/// The first two scales of the Common row of the scales to borrow, and the first two tensions together.
pub const MINOR_SCALE: &str = "minor";
pub const MAJOR_SCALE: &str = "major";
pub const NINTHS: &str = "b9 9";
/// The names typed for keyswitches, and two of the notes picked, as a slot shows them.
pub const LEGATO: &str = "legato";
pub const MUTE: &str = "mute";
pub const C_SHARP_NOTE: &str = "C#-2 (1)";
pub const G_NOTE: &str = "G-2 (7)";
