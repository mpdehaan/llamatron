// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the chain builder prints.

pub(crate) const MSG_USAGE: &str =
    "usage: llamatron-chains [--figures] SCORE.krn, or llamatron-chains --motion FOLDER";
/// One bar of a score's figures, as `--figures` prints it.
pub(crate) const MSG_FIGURES_BAR: &str = "bar {bar}: {figures}";

/// The titles of the melodic motion's three tables.
pub(crate) const MSG_MOTION_MOVES: &str =
    "How the melodies move: each kind of move's share of all moves, in percent";
pub(crate) const MSG_MOTION_TURNS: &str =
    "What follows a step and a leap, and where they land, in percent";
pub(crate) const MSG_MOTION_ENDINGS: &str =
    "How phrases end and how the leaning degrees resolve, in percent, and the span";
pub(crate) const MSG_MOTION_FIGURES: &str = "Short figures found in at least 5 pieces by at least 2 composers, \
     each note as its degree of the key, its start in sixteenths from the span's start, and its role in the chord";
/// The title of one table of figures: its mode, its span, its place, and how many figures were kept.
pub(crate) const MSG_FIGURE_GROUP: &str = "{mode}, {length}, {place}: {count} kept";
pub(crate) const MSG_MAJOR: &str = "major";
pub(crate) const MSG_MINOR: &str = "minor";
pub(crate) const MSG_HALF_BAR_SPAN: &str = "half bar";
pub(crate) const MSG_BAR_SPAN: &str = "bar";
pub(crate) const MSG_OPENER: &str = "opener";
pub(crate) const MSG_MIDDLE: &str = "middle";
pub(crate) const MSG_CLOSER: &str = "closer";
/// A figure note's role in the chord under it.
pub(crate) const MSG_ROOT_ROLE: &str = "R";
pub(crate) const MSG_THIRD_ROLE: &str = "3";
pub(crate) const MSG_FIFTH_ROLE: &str = "5";
pub(crate) const MSG_SEVENTH_ROLE: &str = "7";
pub(crate) const MSG_NOT_IN_CHORD: &str = "x";
pub(crate) const MSG_NO_CHORD: &str = "?";
/// The columns of a table of figures.
pub(crate) const FIGURE_COLUMNS: [(&str, &str); 6] = [
    ("found", "how many times the figure was found"),
    ("pieces", "in how many movements"),
    ("composers", "in how many composers' collections"),
    ("degrees", "each note's degree of the key, with any accidental"),
    ("starts", "each note's start, in sixteenths from the span's start"),
    (
        "roles",
        "each note's role in the chord under it: R root, 3 third, 5 fifth, 7 seventh, x not in the chord, ? no chord heard",
    ),
];
/// A line of a table's legend.
pub(crate) const MSG_LEGEND_LINE: &str = "  {name}: {description}";
/// A cell with no value: no chance to measure it.
pub(crate) const MSG_NO_VALUE: &str = "-";
/// The two parts of each group's movements, and the row of all groups.
pub(crate) const MSG_THEME: &str = "theme";
pub(crate) const MSG_REST: &str = "rest";
pub(crate) const MSG_ALL: &str = "all";
/// The periods.
pub(crate) const MSG_BAROQUE: &str = "Baroque";
pub(crate) const MSG_CLASSICAL: &str = "Classical";
pub(crate) const MSG_CLASSICAL_TO_ROMANTIC: &str = "Classical to Romantic";
pub(crate) const MSG_ROMANTIC: &str = "Romantic";
pub(crate) const MSG_RAGTIME: &str = "Ragtime";
/// The collections' composers.
pub(crate) const MSG_VIVALDI: &str = "Vivaldi";
pub(crate) const MSG_HAYDN: &str = "Haydn";
pub(crate) const MSG_MOZART: &str = "Mozart";
pub(crate) const MSG_BEETHOVEN_SONATAS: &str = "Beethoven sonatas";
pub(crate) const MSG_BEETHOVEN_QUARTETS: &str = "Beethoven quartets";
pub(crate) const MSG_CHOPIN: &str = "Chopin";
pub(crate) const MSG_JOPLIN: &str = "Joplin";

const GROUP_COLUMN: (&str, &str) = ("group", "a composer's collection, a period, or all");
const PART_COLUMN: (&str, &str) = (
    "part",
    "theme: a movement's first eight bars; rest: the bars after them",
);
/// The columns of the moves table, each its heading and what it measures.
pub(crate) const MOVES_COLUMNS: [(&str, &str); 13] = [
    GROUP_COLUMN,
    PART_COLUMN,
    ("pieces", "movements read"),
    ("notes", "melody notes counted"),
    (
        "left out",
        "moments of the top staff left out as accompaniment, block or broken chords",
    ),
    ("repeat", "the same note again"),
    ("step dn", "down one or two half steps"),
    ("step up", "up one or two half steps"),
    ("3rd dn", "down three or four half steps"),
    ("3rd up", "up three or four half steps"),
    ("leap dn", "down five to twelve half steps"),
    ("leap up", "up five to twelve half steps"),
    ("past 8va", "more than an octave either way"),
];
/// The columns of the turns table.
pub(crate) const TURNS_COLUMNS: [(&str, &str); 9] = [
    GROUP_COLUMN,
    PART_COLUMN,
    ("steps fall", "of all steps, those going down"),
    (
        "step on up",
        "after a step up, the next move a step up again",
    ),
    (
        "step on dn",
        "after a step down, the next move a step down again",
    ),
    (
        "leap out turns",
        "after a leap landing farther from the melody's middle pitch, the next move turning back",
    ),
    (
        "leap in turns",
        "after a leap landing nearer the middle pitch, or across it, the next move turning back",
    ),
    ("leap strong", "leaps landing on a strong beat"),
    ("step strong", "steps landing on a strong beat"),
];
/// The columns of the endings table.
pub(crate) const ENDINGS_COLUMNS: [(&str, &str); 11] = [
    GROUP_COLUMN,
    PART_COLUMN,
    ("end falls", "phrases whose last move goes down"),
    ("ends 1", "phrases ending on degree 1"),
    ("ends 3", "phrases ending on degree 3"),
    ("ends 5", "phrases ending on degree 5"),
    (
        "7>1",
        "of degree 7's notes, those followed by degree 1 a step away",
    ),
    (
        "4>3",
        "of degree 4's notes, those followed by degree 3 a step away",
    ),
    (
        "2>1",
        "of degree 2's notes, those followed by degree 1 a step away",
    ),
    (
        "6>5",
        "of degree 6's notes, those followed by degree 5 a step away",
    ),
    (
        "span",
        "the median movement's span from its lowest note to its highest, in half steps",
    ),
];
