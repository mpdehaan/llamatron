// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the bass, and every line of a bar it plays.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_strings::traits::{
    MSG_CLASH_NO_NEXT_CHORD, MSG_CLASH_THREE_PLACES, MSG_HEARD_BASS_ANTICIPATED_BASS,
    MSG_HEARD_BASS_BALLAD, MSG_HEARD_BASS_DRIVING_EIGHTHS, MSG_HEARD_BASS_FUNK,
    MSG_HEARD_BASS_LOCKED_TO_KICK, MSG_HEARD_BASS_MELODIC, MSG_HEARD_BASS_OCTAVES,
    MSG_HEARD_BASS_ROOT_AND_FIFTH, MSG_HEARD_BASS_ROOT_NOTES, MSG_HEARD_BASS_WALKING_BASS,
    MSG_RHYTHM_ACCENTED_EIGHTHS, MSG_RHYTHM_ASCENDING_QUARTERS, MSG_RHYTHM_DESCENDING_QUARTERS,
    MSG_RHYTHM_DOTTED_QUARTERS, MSG_RHYTHM_EIGHTHS_UP_AND_DOWN, MSG_RHYTHM_EIGHTHS_WITH_OCTAVE,
    MSG_RHYTHM_EVEN_OCTAVES, MSG_RHYTHM_HALF_NOTES, MSG_RHYTHM_QUARTER_NOTES,
    MSG_RHYTHM_RISING_TO_OCTAVE, MSG_RHYTHM_ROOT_FIFTH_SIXTH, MSG_RHYTHM_UP_TO_FIFTH,
    MSG_RHYTHM_UP_TO_OCTAVE, MSG_RHYTHM_WHOLE_NOTES, MSG_RHYTHM_WITH_PICKUPS,
    MSG_TRAIT_ANTICIPATED_BASS, MSG_TRAIT_BALLAD, MSG_TRAIT_DRIVING_EIGHTHS, MSG_TRAIT_FUNK,
    MSG_TRAIT_LOCKED_TO_KICK, MSG_TRAIT_MELODIC, MSG_TRAIT_OCTAVES, MSG_TRAIT_ROOT_AND_FIFTH,
    MSG_TRAIT_ROOT_NOTES, MSG_TRAIT_WALKING_BASS,
};

use crate::band::{hit, HitTone, Way, STATE_COUNT};
use crate::touch::Touch;
use crate::traits::lines::{
    DOTTED_QUARTER, EIGHTH, FOUR, FOUR_AND, HALF, ONE, ONE_AND, QUARTER, ROOT_HELD_BAR, THREE,
    THREE_AND, TRIAD_HELD_BAR, TWO, TWO_AND,
};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{chords, feel, Clash, OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// The chord's lowest note, long or on the beats.
pub static ROOT_NOTES: Trait = Trait {
    number: 47,
    key: "bass.root_notes",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ROOT_NOTES,
        heard: Some(MSG_HEARD_BASS_ROOT_NOTES),
        rhythms: [&ROOT_HELD, &ROOT_QUARTERS, &ROOT_QUARTERS, &ROOT_QUARTERS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The root on every half beat.
pub static DRIVING_EIGHTHS: Trait = Trait {
    number: 48,
    key: "bass.driving_eighths",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_DRIVING_EIGHTHS,
        heard: Some(MSG_HEARD_BASS_DRIVING_EIGHTHS),
        rhythms: [&ROOT_EIGHTHS, &ROOT_EIGHTHS, &PUMPING_EIGHTHS, &ROOT_EIGHTHS_TO_OCTAVE],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A bass note wherever the bass drum hits, and nowhere else.
pub static LOCKED_TO_KICK: Trait = Trait {
    number: 49,
    key: "bass.locked_to_kick",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_LOCKED_TO_KICK,
        heard: Some(MSG_HEARD_BASS_LOCKED_TO_KICK),
        rhythms: [&ROOT_WITH_THE_KICK; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A note on every beat, moving by step toward the next chord's root.
pub static WALKING_BASS: Trait = Trait {
    number: 50,
    key: "bass.walking_bass",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_WALKING_BASS,
        heard: Some(MSG_HEARD_BASS_WALKING_BASS),
        rhythms: [
            &WALKING_TO_EACH_CHORD,
            &WALKING_TO_EACH_CHORD,
            &WALKING_DOWN,
            &BOOGIE_UP_AND_BACK,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[Clash { with: &chords::ONE_CHORD, reason: MSG_CLASH_NO_NEXT_CHORD }],
};

/// One to three notes that step into each new chord.
pub static LEAD_IN_NOTES: Trait = Trait {
    number: 51,
    key: "bass.lead_in_notes",
    shape: TraitShape::HowMuch(Subject::Bass),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &chords::ONE_CHORD, reason: MSG_CLASH_NO_NEXT_CHORD }],
};

/// Two notes a bar: the root, then the fifth.
pub static ROOT_AND_FIFTH: Trait = Trait {
    number: 52,
    key: "bass.root_and_fifth",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ROOT_AND_FIFTH,
        heard: Some(MSG_HEARD_BASS_ROOT_AND_FIFTH),
        rhythms: [
            &TWO_FEEL,
            &ROOT_AND_FIFTH_HALVES,
            &ROOT_AND_FIFTH_WITH_PICKUPS,
            &ROOT_FIFTH_TO_OCTAVE,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Low on the beat, an octave higher between the beats.
pub static OCTAVES: Trait = Trait {
    number: 53,
    key: "bass.octaves",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OCTAVES,
        heard: Some(MSG_HEARD_BASS_OCTAVES),
        rhythms: [&OCTAVE_BASS, &OCTAVE_BASS, &OCTAVE_BASS, &OCTAVES_ON_THE_OFFBEATS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A bass note between every two kicks, none with them.
pub static OFFBEAT_BASS: Trait = Trait {
    number: 54,
    key: "bass.offbeat_bass",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short bass tune of two bars that repeats and is a hook of its own.
pub static TWO_BAR_BASS_FIGURE: Trait = Trait {
    number: 55,
    key: "bass.two_bar_bass_figure",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A long root on beat 1, a space, then a cluster of sixteenths late in the bar.
pub static FUNK: Trait = Trait {
    number: 56,
    key: "bass.funk",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_FUNK,
        heard: Some(MSG_HEARD_BASS_FUNK),
        rhythms: [&ONE_THEN_SYNCOPATED; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[
        Clash { with: &feel::SWING, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::SHUFFLE, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::TWELVE_EIGHT, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// Runs and walks between the roots; it may carry a verse alone.
pub static MELODIC: Trait = Trait {
    number: 57,
    key: "bass.melodic",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_MELODIC,
        heard: Some(MSG_HEARD_BASS_MELODIC),
        rhythms: [&MELODIC_BUSY, &MELODIC_BUSY, &MELODIC_BUSY, &MELODIC_BUSY_HIGH],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The bass plays the guitar's riff an octave lower, note for note.
pub static BASS_DOUBLES_THE_RIFF: Trait = Trait {
    number: 58,
    key: "bass.bass_doubles_the_riff",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Bass notes on 1, the "and" of 2, and 4.
pub static THREE_PLACE_BASS: Trait = Trait {
    number: 59,
    key: "bass.three_place_bass",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Notes on the long parts of the beat, with a triplet of half steps into each change.
pub static TWELVE_EIGHT_BASS: Trait = Trait {
    number: 60,
    key: "bass.twelve_eight_bass",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The bass steps down while the chord above stays.
pub static FALLING_BASS: Trait = Trait {
    number: 61,
    key: "bass.falling_bass",
    shape: TraitShape::Switch(Subject::Bass),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short, bright sound plays the bass line an octave higher.
pub static BASS_DOUBLED_AN_OCTAVE_UP: Trait = Trait {
    number: 62,
    key: "bass.bass_doubled_an_octave_up",
    shape: TraitShape::Switch(Subject::Bass),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The chord's root sixteen times a bar.
pub static SIXTEENTHS_ON_THE_ROOT: Trait = Trait {
    number: 63,
    key: "bass.sixteenths_on_the_root",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[
        Clash { with: &feel::SWING, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::SHUFFLE, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::TWELVE_EIGHT, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// Very low bass notes of a bar or more, half as fast as the drums.
pub static LONG_LOW_NOTES: Trait = Trait {
    number: 64,
    key: "bass.long_low_notes",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A syncopated bass that plays the broken kick's rhythm.
pub static BASS_ON_THE_KICKS_FIGURE: Trait = Trait {
    number: 65,
    key: "bass.bass_on_the_kicks_figure",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The bass has a harsh edge and joins the guitars' sound.
pub static DRIVEN_BASS: Trait = Trait {
    number: 66,
    key: "bass.driven_bass",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A long root on 1, a short one before 3, a half note on 3, a lead-in.
pub static BALLAD: Trait = Trait {
    number: 67,
    key: "bass.ballad",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BALLAD,
        heard: Some(MSG_HEARD_BASS_BALLAD),
        rhythms: [&ROOT_CLIMB; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A driven low line of a few pitches that is the track's main idea.
pub static BASS_IS_THE_RIFF: Trait = Trait {
    number: 68,
    key: "bass.bass_is_the_riff",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A step a bar, or a step every half bar, under the chords.
pub static BASS_THAT_WALKS_DOWN_THE_SCALE: Trait = Trait {
    number: 214,
    key: "bass.bass_that_walks_down_the_scale",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Pushes, fifths, sixths and passing notes, always changing.
pub static BUSY_BASS_NEVER_THE_SAME_BAR_TWICE: Trait = Trait {
    number: 220,
    key: "bass.busy_bass_never_the_same_bar_twice",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Short low notes with no ring, out of the kick's way.
pub static DEAD_WOODY_BASS: Trait = Trait {
    number: 223,
    key: "bass.dead_woody_bass",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A low note grows brighter and darker while it sounds, once or more a bar.
pub static BASS_THAT_OPENS_INSIDE_A_NOTE: Trait = Trait {
    number: 238,
    key: "bass.bass_that_opens_inside_a_note",
    shape: TraitShape::OneOf(TraitRow::Moves),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The bass leaves beat 1 empty and plays the fifth on the "and" of 2 and the octave on 4.
pub static ANTICIPATED_BASS: Trait = Trait {
    number: 270,
    key: "bass.anticipated_bass",
    shape: TraitShape::OneOf(TraitRow::BassPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ANTICIPATED_BASS,
        heard: Some(MSG_HEARD_BASS_ANTICIPATED_BASS),
        rhythms: [&FIFTH_THEN_OCTAVE_LATE; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The root held through the bar.
pub(crate) static ROOT_HELD: Rhythm = Rhythm {
    key: "bass.root_held",
    of: &ROOT_NOTES,
    name: Some(MSG_RHYTHM_WHOLE_NOTES),
    played: RhythmContent::Line(ROOT_HELD_BAR, None),
};

/// The root on every beat.
pub(crate) static ROOT_QUARTERS: Rhythm = Rhythm {
    key: "bass.root_quarters",
    of: &ROOT_NOTES,
    name: Some(MSG_RHYTHM_QUARTER_NOTES),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO, QUARTER, HitTone::Root, Touch::Plain),
                hit(THREE, QUARTER, HitTone::Root, Touch::Accent),
                hit(FOUR, QUARTER, HitTone::Root, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root on every eighth, pumping.
pub(crate) static ROOT_EIGHTHS: Rhythm = Rhythm {
    key: "bass.root_eighths",
    of: &DRIVING_EIGHTHS,
    name: Some(MSG_RHYTHM_ACCENTED_EIGHTHS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(TWO, EIGHTH, HitTone::Root, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(THREE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Root, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Root, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root pumping in eighths, jumping to the octave on four.
pub(crate) static ROOT_EIGHTHS_TO_OCTAVE: Rhythm = Rhythm {
    key: "bass.root_eighths_to_octave",
    of: &DRIVING_EIGHTHS,
    name: Some(MSG_RHYTHM_EIGHTHS_WITH_OCTAVE),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(TWO, EIGHTH, HitTone::Root, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(THREE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Octave, Touch::Accent),
                hit(FOUR_AND, EIGHTH, HitTone::Root, Touch::Plain),
            ],
        },
        None,
    ),
};

/// Pumping in eighths, leading into each new chord, as the Accompaniment's Style plays it over the held chord.
pub(crate) static PUMPING_EIGHTHS: Rhythm = Rhythm {
    key: "bass.pumping_eighths",
    of: &DRIVING_EIGHTHS,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::PumpingEighths)),
};

/// The root on the kick's places, one, the and of two and three: locked with the kick.
pub(crate) static ROOT_WITH_THE_KICK: Rhythm = Rhythm {
    key: "bass.root_with_the_kick",
    of: &LOCKED_TO_KICK,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(THREE, HALF, HitTone::Root, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root held for half the bar and the fifth for the other half.
pub(crate) static ROOT_AND_FIFTH_HALVES: Rhythm = Rhythm {
    key: "bass.root_and_fifth_halves",
    of: &ROOT_AND_FIFTH,
    name: Some(MSG_RHYTHM_HALF_NOTES),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, HALF, HitTone::Root, Touch::Accent),
                hit(THREE, HALF, HitTone::Fifth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root and the fifth, each a dotted quarter with a pickup of its own: the retired templates' "roots and
/// fifths".
pub(crate) static ROOT_AND_FIFTH_WITH_PICKUPS: Rhythm = Rhythm {
    key: "bass.root_and_fifth_with_pickups",
    of: &ROOT_AND_FIFTH,
    name: Some(MSG_RHYTHM_WITH_PICKUPS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
                hit(THREE, DOTTED_QUARTER, HitTone::Fifth, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
            ],
        },
        None,
    ),
};

/// The root and the fifth with a rest after each: the verse's roots and fifths, leaving space.
pub(crate) static ROOT_AND_FIFTH_SPACED: Rhythm = Rhythm {
    key: "bass.root_and_fifth_spaced",
    of: &ROOT_AND_FIFTH,
    name: Some(MSG_RHYTHM_DOTTED_QUARTERS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
                hit(THREE, DOTTED_QUARTER, HitTone::Fifth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root and the fifth, jumping to the octave at the bar's end: the chorus's roots and fifths.
pub(crate) static ROOT_FIFTH_TO_OCTAVE: Rhythm = Rhythm {
    key: "bass.root_fifth_to_octave",
    of: &ROOT_AND_FIFTH,
    name: Some(MSG_RHYTHM_RISING_TO_OCTAVE),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
                hit(THREE, QUARTER, HitTone::Fifth, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Fifth, Touch::Soft),
                hit(FOUR_AND, EIGHTH, HitTone::Octave, Touch::Accent),
            ],
        },
        None,
    ),
};

/// Two notes a bar, the root and the fifth, as the Accompaniment's Style plays it over the held chord.
pub(crate) static TWO_FEEL: Rhythm = Rhythm {
    key: "bass.two_feel",
    of: &ROOT_AND_FIFTH,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::TwoFeel)),
};

/// The root, third, fifth and sixth, one a beat: the boogie's walk.
pub(crate) static BOOGIE_WALK: Rhythm = Rhythm {
    key: "bass.boogie_walk",
    of: &WALKING_BASS,
    name: Some(MSG_RHYTHM_ASCENDING_QUARTERS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO, QUARTER, HitTone::Third, Touch::Plain),
                hit(THREE, QUARTER, HitTone::Fifth, Touch::Accent),
                hit(FOUR, QUARTER, HitTone::Sixth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The octave, seventh, sixth and fifth, one a beat: the retired sixties template's "walking down".
pub(crate) static WALKING_DOWN: Rhythm = Rhythm {
    key: "bass.walking_down",
    of: &WALKING_BASS,
    name: Some(MSG_RHYTHM_DESCENDING_QUARTERS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, QUARTER, HitTone::Octave, Touch::Accent),
                hit(TWO, QUARTER, HitTone::Seventh, Touch::Plain),
                hit(THREE, QUARTER, HitTone::Sixth, Touch::Plain),
                hit(FOUR, QUARTER, HitTone::Fifth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The boogie up to the octave and back down in eighths: the retired templates' "walking boogie" in one bar.
pub(crate) static BOOGIE_UP_AND_BACK: Rhythm = Rhythm {
    key: "bass.boogie_up_and_back",
    of: &WALKING_BASS,
    name: Some(MSG_RHYTHM_EIGHTHS_UP_AND_DOWN),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Third, Touch::Plain),
                hit(TWO, EIGHTH, HitTone::Fifth, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(THREE, EIGHTH, HitTone::Octave, Touch::Accent),
                hit(THREE_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Fifth, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Third, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root long with a pickup, then the fifth, the sixth and the fifth: the retired blues template's "slow
/// walk".
pub(crate) static SLOW_WALK: Rhythm = Rhythm {
    key: "bass.slow_walk",
    of: &WALKING_BASS,
    name: Some(MSG_RHYTHM_ROOT_FIFTH_SIXTH),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
                hit(THREE, QUARTER, HitTone::Fifth, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
            ],
        },
        None,
    ),
};

/// A note a beat, walking to the next chord, as the Accompaniment's Style plays it over the held chord.
pub(crate) static WALKING_TO_EACH_CHORD: Rhythm = Rhythm {
    key: "bass.walking_to_each_chord",
    of: &WALKING_BASS,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::WalkingBass)),
};

/// The root low on each beat and the octave high on each offbeat: the retired template's "octaves on the
/// offbeats".
pub(crate) static OCTAVES_ON_THE_OFFBEATS: Rhythm = Rhythm {
    key: "bass.octaves_on_the_offbeats",
    of: &OCTAVES,
    name: Some(MSG_RHYTHM_EVEN_OCTAVES),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Octave, Touch::Plain),
                hit(TWO, EIGHTH, HitTone::Root, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Octave, Touch::Plain),
                hit(THREE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(THREE_AND, EIGHTH, HitTone::Octave, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Root, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Octave, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The root on the beat and its octave between, as the Accompaniment's Style plays it over the held chord.
pub(crate) static OCTAVE_BASS: Rhythm = Rhythm {
    key: "bass.octave_bass",
    of: &OCTAVES,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::OctaveBass)),
};

/// The root held, then the third, the fifth and back through the sixth: the retired templates' "melodic and
/// busy".
pub(crate) static MELODIC_BUSY: Rhythm = Rhythm {
    key: "bass.melodic_busy",
    of: &MELODIC,
    name: Some(MSG_RHYTHM_UP_TO_FIFTH),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO, EIGHTH, HitTone::Root, Touch::Soft),
                hit(TWO_AND, EIGHTH, HitTone::Third, Touch::Plain),
                hit(THREE, QUARTER, HitTone::Fifth, Touch::Accent),
                hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
            ],
        },
        None,
    ),
};

/// The busy melodic line reaching up to the octave and falling back.
pub(crate) static MELODIC_BUSY_HIGH: Rhythm = Rhythm {
    key: "bass.melodic_busy_high",
    of: &MELODIC,
    name: Some(MSG_RHYTHM_UP_TO_OCTAVE),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
                hit(TWO, EIGHTH, HitTone::Fifth, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(THREE, QUARTER, HitTone::Octave, Touch::Accent),
                hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
            ],
        },
        None,
    ),
};

/// The root hit hard on the one, then a root off the beat, the octave on three and the fifth late: the
/// template's "on the one then syncopated" folded onto eighths, its flat seventh left out.
pub(crate) static ONE_THEN_SYNCOPATED: Rhythm = Rhythm {
    key: "bass.one_then_syncopated",
    of: &FUNK,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(THREE, EIGHTH, HitTone::Octave, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
            ],
        },
        None,
    ),
};

/// The root held, struck again on three, then the third and the fifth climbing into the next bar: the retired
/// template's "roots with a climb".
pub(crate) static ROOT_CLIMB: Rhythm = Rhythm {
    key: "bass.root_climb",
    of: &BALLAD,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, HALF, HitTone::Root, Touch::Accent),
                hit(THREE, QUARTER, HitTone::Root, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Third, Touch::Soft),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The first beat left empty, the fifth pushed on the and of two and held, then the octave on four: the retired
/// template's "syncopated tumbao".
pub(crate) static FIFTH_THEN_OCTAVE_LATE: Rhythm = Rhythm {
    key: "bass.fifth_then_octave_late",
    of: &ANTICIPATED_BASS,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(TWO_AND, DOTTED_QUARTER, HitTone::Fifth, Touch::Accent),
                hit(FOUR, QUARTER, HitTone::Octave, Touch::Plain),
            ],
        },
        None,
    ),
};
