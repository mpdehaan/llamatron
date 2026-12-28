// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the measuring of a style's songs prints for a person.

pub(super) const MSG_STYLE: &str = "{name} ({kind}), {count} songs";
pub(super) const MSG_NO_SUCH_STYLE: &str =
    "There is no style called {name}. The styles are {choices}.";
pub(super) const MSG_NOT_MADE: &str = "{name}, song {number}: {problem}";
pub(super) const MSG_KEY_AND_SCALE: &str = "{key} {scale}";
/// What a song written as notes says.
pub(super) const MSG_NAME_STYLE_AND_SEED: &str = "Name a style and a seed.";
pub(super) const MSG_NOTES_SONG: &str =
    "{name}, song {number}: {key}{text}, {tempo} beats a minute, {kind}";
pub(super) const MSG_NOTES_KEY_RISES: &str = ", rising to {key} in the last chorus";
pub(super) const MSG_NOTES_MARKS: &str =
    "A line a track: its notes' mean velocity and mean length in beats, then its bars, each note \
the beat it is written on and its name; ' a note under a fifth of a beat, ! and , one at least 15 \
louder or softer than the mean, - a silent bar, = the bar before again.";
pub(super) const MSG_NOTES_SECTION: &str =
    "{part} {number}, {bars} bars, Energy {value}: {progression}";
pub(super) const MSG_NOTES_TRACK: &str = "  {name:10}{velocity:4.0f}{value:6.2f}  {notes}";
/// What the averages of a style's songs say.
pub(super) const MSG_AVERAGES_TEMPO: &str =
    "tempo: {lowest:.0f} to {highest:.0f} beats a minute, mean {middle:.0f}";
pub(super) const MSG_AVERAGES_KEYS: &str = "\nkeys, songs in each:";
pub(super) const MSG_AVERAGES_COUNT: &str = "{count:4}  {text}";
pub(super) const MSG_AVERAGES_RISING: &str =
    "songs whose last chorus rises to another key: {count}";
pub(super) const MSG_AVERAGES_FORMS: &str = "\nforms, songs of each:";
pub(super) const MSG_AVERAGES_FORM: &str = "{kind}: {text}";
pub(super) const MSG_AVERAGES_PLAYERS: &str =
    "\nplayers, by kind of section: the share of its sections each plays in, and there its strikes \
a bar,\ntheir velocity, their pitch (lowest to highest) and their length in beats:";
pub(super) const MSG_AVERAGES_SECTIONS: &str = "{part}, {count} sections, mean Energy {value:.1f}";
pub(super) const MSG_AVERAGES_DRUM: &str =
    "  {name:10}{value:>5}{amount:6.1f} a bar  velocity{velocity:4.0f}";
pub(super) const MSG_AVERAGES_PITCHES: &str =
    "{text}  {middle:4} ({lowest} to {highest}), {value:.2f} beats";
/// What the report of changes says.
pub(super) const MSG_RECORD_LINE: &str = "line {number} of the record cannot be read: {text}";
pub(super) const MSG_RECORD_FILE: &str = "{file}: {problem}";
pub(super) const MSG_SONGS_RECORDED: &str = "{name}: {count} songs recorded in {file}";
pub(super) const MSG_NAME_ONE_STYLE: &str = "Name one style.";
pub(super) const MSG_CHANGED_SONGS: &str =
    "{name}: songs changed since they were recorded: {count} of {total}";
pub(super) const MSG_OTHER_SECTIONS: &str =
    "  songs with other sections, or sections of another length: {count}";
pub(super) const MSG_OTHER_TEMPO: &str = "  songs at another tempo: {count}";
pub(super) const MSG_OTHER_SOUND: &str = "  {name}, songs on another sound: {count}";
pub(super) const MSG_CHANGED_TRACK: &str =
    "  {name}, songs changed: {count} (notes gone {before}, new {after}; in {names})";
pub(super) const MSG_COLUMNS: &str =
    "measure                                             value    to reach";
/// What the report of the levels says.
pub(super) const MSG_DECIBELS: &str = "{value} dB";
pub(super) const MSG_LEVELS_STYLE: &str = "{name}, {count} songs played offline";
pub(super) const MSG_NAME_COUNT_AND_STYLES: &str =
    "Say how many songs of each style to play, then the styles.";
pub(super) const MSG_NAME_SONG_AND_FILE: &str = "Name a style, a seed and the WAV file to write.";
pub(super) const MSG_SONG_WRITTEN: &str = "{name}, song {number}, written to {file}";
pub(super) const MSG_JOINS: &str =
    "Joins between two sections: {count}; the middle change {middle} up or down, the largest {most}. The largest:";
pub(super) const MSG_JOIN: &str = "  song {song}, {before} to {after} (section {number}): {amount}";
pub(super) const MSG_CAUSES: &str = "velocity {velocity}, the notes played {notes}, \
players who come in or drop out {other}, the guard on a loud output {value}";
pub(super) const MSG_JOIN_SHARE: &str = "{name} {amount} (velocity {before} to {after})";
pub(super) const MSG_CHORUS_RISE: &str = "First verse to first chorus: {what}";
pub(super) const MSG_CHORUS_COLUMNS: &str = "  player    of the rise of velocity    its own rise";
pub(super) const MSG_CHORUS_PLAYER: &str = "  {name}{amount}{number}{value}";
/// A song's sections, each with its level in LUFS and the mean velocity of the band.
pub(super) const MSG_SECTIONS: &str =
    "Every section as heard, in LUFS, and the mean velocity of the band";
pub(super) const MSG_SECTIONS_OF_SONG: &str = "  song {song}: {text}";
pub(super) const MSG_SECTION_LEVEL: &str = "{part} {value} ({velocity})";
pub(super) const MSG_PLAYER_LEVELS: &str =
    "Each player alone against the band, the middle of its sections";
pub(super) const MSG_PLAYER_LEVEL: &str = "  {name}{value}  {sound}";
pub(super) const MSG_STATE_VELOCITIES: &str =
    "Mean velocity in each state: quiet, main, strong, peak";
pub(super) const MSG_STATE_VELOCITY: &str = "  {name}{numbers}";
pub(super) const MSG_DRUM_HITS: &str =
    "The drums that stand out most: velocity, over what else sounds at the hit, and \
over it from 2 to 5 kHz";
pub(super) const MSG_DRUM_HIT: &str = "  {name}{part}{velocity}{value}{amount}";
/// The low end of a style's songs.
pub(super) const MSG_BASS: &str =
    "The low end, the middle of the songs: {before} of the band's energy below 100 Hz and \
{after} from 100 to 200 Hz; in the loudest three seconds {lowest} and {highest}";
pub(super) const MSG_CONE_TRAVEL: &str =
    "How far it moves a speaker's cone: {value} against a 100 Hz tone of the same power, \
{amount} of it where two players share the moment; the guard changes a song by {other}";
pub(super) const MSG_BASS_COLUMNS: &str =
    "  player    of the cone travel   below 100 Hz, against the band   strongest, Hz";
pub(super) const MSG_BASS_PLAYER: &str = "  {name}{amount}{value}{number}";
/// A measure in the list of them all.
pub(super) const MSG_LIST_ENTRY: &str = "  {name} (to reach: {value})\n      {text}";
/// How a goal is shown beside a measure's number.
pub(super) const MSG_AT_LEAST: &str = "at least {value}";
pub(super) const MSG_AT_MOST: &str = "at most {value}";
pub(super) const MSG_BETWEEN: &str = "{lowest} to {highest}";
pub(super) const MSG_NO_GOAL: &str = "-";
pub(super) const MSG_NONE_READ: &str = "none";
/// The mark beside a number that does not reach its goal.
pub(super) const MSG_MISSED: &str = "  missed";
pub(super) const MSG_UNREACHED: &str = "{name}: state {number} is never reached";
