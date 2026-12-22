// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's own names: the word each named source of its draws is seeded by, and what joins a song's seed to
//! that word.

/// What stands between a song's seed and a source's word in the text a source is seeded from.
pub(crate) const SEED_JOIN: &str = ":";

/// The words of the sources a song's draws come from, one each, so that drawing one again leaves the rest alone.
pub(crate) struct SourceWord;

impl SourceWord {
    pub(crate) const TEMPO: &'static str = "tempo";
    pub(crate) const KEY: &'static str = "key";
    pub(crate) const VERSE_LOOP: &'static str = "verse loop";
    pub(crate) const CHORUS_LOOP: &'static str = "chorus loop";
    pub(crate) const SCALE: &'static str = "scale";
    pub(crate) const FORM: &'static str = "form";
    pub(crate) const KIND: &'static str = "kind of song";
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
    pub(crate) const ARC: &'static str = "arc";
    pub(crate) const CONTRAST: &'static str = "contrast";
    pub(crate) const KIND: &'static str = "kind";
    pub(crate) const KEY_CHANGE: &'static str = "key_change";
    pub(crate) const HEIGHT: &'static str = "height";
    pub(crate) const BUSYNESS: &'static str = "busyness";
    pub(crate) const LONG_NOTES: &'static str = "long_notes";
    pub(crate) const BAND: &'static str = "band";
    pub(crate) const BARS: &'static str = "bars";
    pub(crate) const ENERGY: &'static str = "energy";
    pub(crate) const DRUMS: &'static str = "drums";
    pub(crate) const ENTERS: &'static str = "enters";
    pub(crate) const FADE: &'static str = "fade";
    pub(crate) const CHANGE: &'static str = "change";
    pub(crate) const SECOND_CHANGE: &'static str = "second_change";
    pub(crate) const PLAYS: &'static str = "plays";
    pub(crate) const TYPE: &'static str = "type";
    pub(crate) const SOUND: &'static str = "sound";
    pub(crate) const DOUBLE: &'static str = "double";
    pub(crate) const GRID: &'static str = "grid";
    pub(crate) const SWING: &'static str = "swing";
    pub(crate) const FEEL: &'static str = "feel";
    pub(crate) const FILLS: &'static str = "fills";
    pub(crate) const WRITER: &'static str = "writer";
    pub(crate) const CHORUS_PLAN: &'static str = "chorus_plan";
    pub(crate) const VERSE_PLAN: &'static str = "verse_plan";
    pub(crate) const THREAD: &'static str = "thread";
    pub(crate) const PRE_CHORUS_PLAN: &'static str = "pre_chorus_plan";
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

/// The word of each plan of a chorus's or a verse's lines, by which a person's choice of plan is held: two plans are
/// shown by one name, so a plan's name cannot be its word.
pub(crate) struct LinePlanWord;

impl LinePlanWord {
    pub(crate) const OUT_AND_BACK: &'static str = "out_and_back";
    pub(crate) const HOOK_EVERY_LINE: &'static str = "hook_every_line";
    pub(crate) const THREE_HOOKS: &'static str = "three_hooks";
    pub(crate) const ASK_AND_ANSWER: &'static str = "ask_and_answer";
    pub(crate) const HOOK_AND_ANSWER: &'static str = "hook_and_answer";
    pub(crate) const TWO_PAIRS: &'static str = "two_pairs";
    pub(crate) const BUILD_TO_HOOK: &'static str = "build_to_hook";
    pub(crate) const CHANT: &'static str = "chant";
    pub(crate) const ENDS_ON_REFRAIN: &'static str = "ends_on_refrain";
    pub(crate) const REFRAIN_TWICE: &'static str = "refrain_twice";
    pub(crate) const LINE_AND_ANSWER: &'static str = "line_and_answer";
    pub(crate) const VERSE_TWO_PAIRS: &'static str = "verse_two_pairs";
    pub(crate) const ONE_LINE_TURNS: &'static str = "one_line_turns";
}
