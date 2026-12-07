// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song analyzer's own names: its thresholds, each with its source, and the headings, legends and lines of its
//! report.

/// The lowest note any part but the bass may play while a bassist plays, MIDI 48, which llamatron names C4: the C an
/// octave under middle C (WIZ-60.8, WIZ-21.7).
pub(crate) const BASS_FLOOR: i64 = 48;
/// The highest middle note a part may have and still be guessed as the bass, MIDI 47, under the floor.
pub(crate) const BASS_CEILING: i64 = 47;
/// The General MIDI bass sounds, counted from 0 as a file holds them: acoustic bass to synth bass 2.
pub(crate) const FIRST_BASS_SOUND: i64 = 32;
pub(crate) const LAST_BASS_SOUND: i64 = 39;
/// The most notes a part may sound together on average and still be guessed as a line rather than chords.
pub(crate) const LINE_AT_ONCE: f64 = 1.5;
/// How much a later track's guess counts against it, in the score of variety, for each place later it stands.
pub(crate) const LATER_TRACK_COST: f64 = 0.5;
/// The fewest pitch classes sounding together that are read as a chord.
pub(crate) const CHORD_NOTES: usize = 3;
pub(crate) const MINOR_SEVENTH: i64 = 10;
pub(crate) const MAJOR_SEVENTH: i64 = 11;
pub(crate) const FLAT_THIRD: i64 = 3;
pub(crate) const FLAT_FIFTH: i64 = 6;
/// Shares are reported as whole percentages.
pub(crate) const PERCENT: f64 = 100.0;
/// The share of a part's offbeat onsets that must be swung for the song's feel to read as swung.
pub(crate) const SWUNG_FEEL: f64 = 0.5;
/// The share of onsets on a third of the beat for the feel to read as triplets, or twelve-eight in a bar of twelve.
pub(crate) const TRIPLET_FEEL: f64 = 0.3;
/// The bars of a hook, and of a line of a verse it is compared with (WIZ-28.5).
pub(crate) const HOOK_BARS: i128 = 2;
/// Two sections nearer than this are the same in a thing (WIZ-60.22).
pub(crate) const SAME_DISTANCE: f64 = 0.25;
/// The seeds made for each subgenre when no set is named.
pub(crate) const FIRST_SEEDS: [i64; 4] = [1, 2, 3, 4];
pub(crate) const SONG_NAME: &str = "{name} {number}";
/// The flag that adds each section's table of parts to the report.
pub(crate) const PARTS_FLAG: &str = "--parts";
/// The room between the columns of a table.
pub(crate) const COLUMN_GAP: &str = "  ";
pub(crate) const PLAYS_MARK: &str = "■";
pub(crate) const RESTS_MARK: &str = "·";

pub(crate) const SONG_HEADING: &str = "== {name} ==";
pub(crate) const SONG_LINE: &str =
    "tempo {tempo} {kind}, key {key}, {count} parts, tune {first}, bass {last}";
pub(crate) const GUESSED: &str = "{name} (guessed)";
pub(crate) const STRAIGHT: &str = "straight";
pub(crate) const SWUNG: &str = "swung";
pub(crate) const TRIPLETS: &str = "triplets";
pub(crate) const TWELVE_EIGHT: &str = "twelve-eight";
pub(crate) const NO_VALUE: &str = "-";
pub(crate) const NO_PART: &str = "(none)";
pub(crate) const SECTIONS_HEADING: &str = "sections";
pub(crate) const PLAYERS_HEADING: &str = "who plays in each section";
pub(crate) const DISTANCES_HEADING: &str = "each section against the one before";
pub(crate) const HOOK_HEADING: &str = "the hook: the tune's first two bars in chorus 1";
pub(crate) const NO_HOOK: &str = "the hook: no chorus with a tune";
pub(crate) const PARTS_HEADING: &str = "parts in {name}";
pub(crate) const VERSE_AND_CHORUS: &str = "verse 1 against chorus 1: {value}";
pub(crate) const NO_VERSE_AND_CHORUS: &str = "verse 1 against chorus 1: no verse or no chorus";
pub(crate) const LIST_JOIN: &str = ", ";
pub(crate) const ONSET_JOIN: &str = "/";
pub(crate) const COUNT_PASSED: &str = "{name} yes";
pub(crate) const COUNT_FAILED: &str = "{name} no";
pub(crate) const MORE_PLAYERS: &str = "more players";
pub(crate) const WIDER_SPAN: &str = "span 5 wider";
pub(crate) const LONGER_CHORDS: &str = "chord notes twice or half as long";
pub(crate) const BUSIER: &str = "more note starts";
pub(crate) const SAME_MARK: &str = "{value} same";
pub(crate) const BLUE_NOTES: &str = "{value} blue {percent}%";
pub(crate) const LEGEND_LINE: &str = "  {name}: {description}";

/// The section table's columns, each its heading and what it measures.
pub(crate) const SECTION_COLUMNS: [(&str, &str); 13] = [
    ("section", "the scene's name"),
    (
        "kind",
        "the section kind its scene is marked as, such as verse or chorus",
    ),
    ("bars", "how many bars it lasts"),
    (
        "energy",
        "the Energy the wizard planned for it, 1 to 10, for wizard songs",
    ),
    (
        "starts/bar",
        "notes started in each bar, every track together, drums included",
    ),
    ("velocity", "the mean velocity of those notes"),
    ("players", "how many tracks play in it"),
    (
        "low notes",
        "notes under C4 (MIDI 48) played by anything but the bass: mud",
    ),
    (
        "crowding",
        "% of accompaniment notes inside the tune's range while the tune sounds",
    ),
    ("bass+kick", "% of bass notes that start with a kick"),
    ("changes/bar", "how often the heard chord changes in a bar"),
    ("sevenths", "% of the heard chords that hold a seventh"),
    (
        "tune peak",
        "the tune's highest note, and the % of its notes that are blue notes",
    ),
];
/// The part table's columns, each its heading and what it measures.
pub(crate) const PART_COLUMNS: [(&str, &str); 14] = [
    ("part", "the track"),
    ("notes/bar", "notes started in each bar"),
    ("velocity", "the mean velocity"),
    (
        "spread",
        "the loudest velocity less the softest: under 8 sounds machine-made (WIZ-60.16)",
    ),
    ("lowest", "the lowest note"),
    ("highest", "the highest note"),
    ("beats long", "the mean length of a note, in beats"),
    ("at once", "the most notes sounding together"),
    (
        "onsets b/e/sw/s/t/o",
        "% of notes starting on the beat, the eighth, a swung eighth, a sixteenth, a triplet, off",
    ),
    (
        "syncopation",
        "how far notes push against the beat, per bar (Longuet-Higgins and Lee), in four",
    ),
    ("pitches", "how many different pitches"),
    (
        "rhythms",
        "how many different places in the bar notes start",
    ),
    (
        "same bars",
        "% of bars that repeat an earlier bar note for note",
    ),
    ("rest", "% of the section in which it plays nothing"),
];
/// The hook table's columns, each its heading and what it measures (WIZ-28.25, WIZ-60.5).
pub(crate) const HOOK_COLUMNS: [(&str, &str); 11] = [
    ("notes", "how many notes"),
    ("pitches", "how many different pitches"),
    (
        "short into long",
        "0 to 1: short notes running into a long one in the last third",
    ),
    ("leap", "0 to 1: one leap, recovered by a step back"),
    ("peak", "0 to 1: the highest note once, on a beat"),
    ("contour", "0 to 1: one turn of direction or none"),
    ("range", "0 to 1: a third to a sixth, three or four pitches"),
    ("stresses", "0 to 1: longer notes on beats 1 and 3"),
    (
        "syncopation",
        "how far its notes push against the beat, per bar, in four",
    ),
    (
        "over accomp.",
        "how much louder the hook is than the accompaniment under it, in velocity",
    ),
    (
        "checks",
        "WIZ-60.5: no verse line in its rhythm, its top note above every note before it",
    ),
];
/// The distance table's columns, each its heading and what it measures (WIZ-60.22).
pub(crate) const DISTANCE_COLUMNS: [(&str, &str); 4] = [
    ("section", "the section, against the one before it"),
    (
        "melody",
        "0 to 1: the tunes' first two bars, by onsets, contour and degrees",
    ),
    (
        "harmony",
        "0 to 1: the chord roots bar by bar, and how often they change",
    ),
    (
        "groove",
        "0 to 1: the kick, the backbeat, the hats and the bass, by where they start in the bar",
    ),
];
pub(crate) const RHYTHM_CHECK: &str = "rhythm unlike the verse";
pub(crate) const PEAK_CHECK: &str = "top note above all before";
