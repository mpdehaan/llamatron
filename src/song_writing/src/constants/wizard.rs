// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's own names: the word each named source of its draws is seeded by, and what joins a song's seed to
//! that word.

/// What stands between a song's seed and a source's word in the text a source is seeded from.
pub(crate) const SEED_JOIN: &str = ":";

/// The words of the sources a song's draws come from, one each, so that drawing one again leaves the rest alone. A
/// song's draws follow from these words, so another word for a source would give every song other notes.
pub(crate) struct SourceWord;

impl SourceWord {
    pub(crate) const TEMPO: &'static str = "tempo";
    pub(crate) const KEY: &'static str = "key";
    pub(crate) const VERSE_LOOP: &'static str = "verse loop";
    pub(crate) const CHORUS_LOOP: &'static str = "chorus loop";
    pub(crate) const SCALE: &'static str = "scale";
    pub(crate) const FORM: &'static str = "form";
    pub(crate) const SONG_TYPE: &'static str = "kind of song";
    pub(crate) const RIFF: &'static str = "riff";
    pub(crate) const PRE_CHORUS_LOOP: &'static str = "pre-chorus loop";
    pub(crate) const PRE_CHORUS_CHANCE: &'static str = "pre-chorus chance";
    pub(crate) const DRUM_DROP: &'static str = "drum drop";
    pub(crate) const BRIDGE_LOOP: &'static str = "bridge loop";
    pub(crate) const PRE_CHORUS_TUNE: &'static str = "pre-chorus tune";
    pub(crate) const BRIDGE_TUNE: &'static str = "bridge tune";
    pub(crate) const SOLO_LINE: &'static str = "solo line";
    pub(crate) const HOOK_RHYTHM: &'static str = "hook rhythm";
    pub(crate) const HOOK_PITCHES: &'static str = "hook pitches";
    pub(crate) const HOOK_PICK: &'static str = "hook pick";
    pub(crate) const MAIN_STRUCTURE: &'static str = "main structure";
    pub(crate) const VERSE_STRUCTURE: &'static str = "verse structure";
    pub(crate) const PRE_CHORUS_STRUCTURE: &'static str = "pre-chorus structure";
    pub(crate) const CHORUS_TUNE: &'static str = "chorus tune";
    pub(crate) const CHORUS_LINES: &'static str = "chorus lines";
    pub(crate) const VERSE_TUNE: &'static str = "verse tune";
    pub(crate) const VERSE_RETURNS: &'static str = "verse returns";
    pub(crate) const KEY_CHANGE: &'static str = "key change";
}

/// The word of each kind of part a new song has settings in, which nothing shows or writes.
pub(crate) struct SongPartWord;

impl SongPartWord {
    pub(crate) const CHOICES: &'static str = "choices";
    pub(crate) const NAME: &'static str = "name";
    pub(crate) const PLAYER: &'static str = "player";
    pub(crate) const DRUMMER: &'static str = "drummer";
    pub(crate) const PLAYER_TRAITS: &'static str = "player_traits";
    pub(crate) const DRUMMER_TRAITS: &'static str = "drummer_traits";
    pub(crate) const TUNE: &'static str = "tune";
}

/// The name of each of a person's choices in the wizard, by which its object holds it.
pub(crate) struct ChoiceWord;

impl ChoiceWord {
    pub(crate) const NAME: &'static str = "name";
    pub(crate) const GENRE: &'static str = "genre";
    pub(crate) const SUBGENRE: &'static str = "subgenre";
    pub(crate) const KEY: &'static str = "key";
    pub(crate) const TEMPO: &'static str = "tempo";
    pub(crate) const SCALE: &'static str = "scale";
    pub(crate) const ENERGY_CURVE: &'static str = "energy_curve";
    pub(crate) const CONTRAST: &'static str = "contrast";
    pub(crate) const KIND: &'static str = "kind";
    pub(crate) const SONG_TYPE: &'static str = "song_type";
    pub(crate) const KEY_CHANGE: &'static str = "key_change";
    pub(crate) const REGISTER: &'static str = "register";
    pub(crate) const NOTE_DENSITY: &'static str = "note_density";
    pub(crate) const SUSTAINED_NOTES: &'static str = "sustained_notes";
    pub(crate) const INSTRUMENTATION: &'static str = "instrumentation";
    pub(crate) const BARS: &'static str = "bars";
    pub(crate) const ENERGY: &'static str = "energy";
    pub(crate) const DRUMS: &'static str = "drums";
    pub(crate) const TRANSITION: &'static str = "transition";
    pub(crate) const FADE: &'static str = "fade";
    pub(crate) const VARIATION: &'static str = "variation";
    pub(crate) const SECOND_VARIATION: &'static str = "second_variation";
    pub(crate) const PLAYERS: &'static str = "players";
    pub(crate) const PLAYS: &'static str = "plays";
    pub(crate) const TYPE: &'static str = "type";
    pub(crate) const SOUND: &'static str = "sound";
    pub(crate) const DOUBLE: &'static str = "double";
    pub(crate) const GRID: &'static str = "grid";
    pub(crate) const SWING: &'static str = "swing";
    pub(crate) const TRAIT: &'static str = "trait";
    pub(crate) const RHYTHM: &'static str = "rhythm";
    pub(crate) const MELODY_METHOD: &'static str = "melody_method";
    pub(crate) const CHORUS_STRUCTURE: &'static str = "chorus_structure";
    pub(crate) const VERSE_STRUCTURE: &'static str = "verse_structure";
    pub(crate) const VERSE_LINK: &'static str = "verse_link";
    pub(crate) const PRE_CHORUS_STRUCTURE: &'static str = "pre_chorus_structure";
    pub(crate) const CHORDS: &'static str = "chords";
}

/// The word of each chord a person may choose for a bar, by which the choice is held: the key's own on each degree, then
/// the four borrowed from the minor key; a chord's numeral depends on the key, so it cannot be its word.
pub(crate) struct ChordWord;

impl ChordWord {
    pub(crate) const I: &'static str = "i";
    pub(crate) const II: &'static str = "ii";
    pub(crate) const III: &'static str = "iii";
    pub(crate) const IV: &'static str = "iv";
    pub(crate) const V: &'static str = "v";
    pub(crate) const VI: &'static str = "vi";
    pub(crate) const VII: &'static str = "vii";
    pub(crate) const FLAT_III: &'static str = "flat_iii";
    pub(crate) const MINOR_IV: &'static str = "minor_iv";
    pub(crate) const FLAT_VI: &'static str = "flat_vi";
    pub(crate) const FLAT_VII: &'static str = "flat_vii";
}

/// The word of each phrase structure of a chorus or a verse, by which a person's choice of one is held: a chorus's and
/// a verse's may be shown by one name, so a structure's name cannot be its word.
pub(crate) struct PhraseStructureWord;

impl PhraseStructureWord {
    pub(crate) const AABA: &'static str = "aaba";
    pub(crate) const AAAA: &'static str = "aaaa";
    pub(crate) const AAAB: &'static str = "aaab";
    pub(crate) const ABAB: &'static str = "abab";
    pub(crate) const ABAC: &'static str = "abac";
    pub(crate) const AABB: &'static str = "aabb";
    pub(crate) const BUILD_TO_HOOK: &'static str = "build_to_hook";
    pub(crate) const CHANT: &'static str = "chant";
    pub(crate) const ENDS_ON_REFRAIN: &'static str = "ends_on_refrain";
    pub(crate) const ALTERNATING_REFRAIN: &'static str = "alternating_refrain";
    pub(crate) const VERSE_ABAB: &'static str = "verse_abab";
    pub(crate) const VERSE_AABB: &'static str = "verse_aabb";
    pub(crate) const VERSE_AAAA_VARIED_ENDING: &'static str = "verse_aaaa_varied_ending";
}
