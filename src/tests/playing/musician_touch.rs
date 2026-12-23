// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Musician's touch, in when the notes heard start, when they end and how loud they are: how much of a part it plays,
//! how it makes room for a tune, how it plays a kind of section, and how a loose one wanders from what is written.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::timing::NoteEvent;
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::musician::{Activity, GivingWay, NoteLength, SectionForm};
use llamatron_model::objects::choices::scene_section::SceneSection;
use llamatron_model::objects::generators::musician::{
    section, set_section, ACTIVITY, GIVES_WAY, LOOSENESS, NOTES, PLAYED, TUNE_FROM,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::SECTION;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::TIME_SIGNATURE;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_playback::constants::spec;
use llamatron_tests::scenarios::{add_playing_track, rendered_from};
use llamatron_tests::test_names::TUNE;

use super::musician::{heard, musician, played_by, song_on, FLUTE};

/// A part: its steps, each a note struck, a note held on or a rest, and how many of its steps a whole note lasts.
#[derive(Clone, Copy, Debug)]
struct WrittenPart {
    steps: &'static str,
    steps_a_whole_note: i128,
}

const STRUCK: char = '#';
const HELD_ON: char = '-';
const FOUR_QUARTERS: WrittenPart = WrittenPart { steps: "####", steps_a_whole_note: 4 };
const THREE_QUARTERS: WrittenPart = WrittenPart { steps: "###", steps_a_whole_note: 4 };
const FIRST_TWO_OF_THREE: WrittenPart = WrittenPart { steps: "##.", steps_a_whole_note: 4 };
const FIRST_AND_THIRD: WrittenPart = WrittenPart { steps: "#.#.", steps_a_whole_note: 4 };
const ALL_BUT_THE_LAST: WrittenPart = WrittenPart { steps: "###.", steps_a_whole_note: 4 };
const FIRST_QUARTER: WrittenPart = WrittenPart { steps: "#---", steps_a_whole_note: 4 };
const EIGHT_EIGHTHS: WrittenPart = WrittenPart { steps: "########", steps_a_whole_note: 8 };
const SIX_EIGHTHS_WITH_EVERY_BEAT: WrittenPart =
    WrittenPart { steps: "#####.#.", steps_a_whole_note: 8 };
const WHOLE_NOTE: WrittenPart = WrittenPart { steps: "#", steps_a_whole_note: 1 };
/// A short note on the beat and one after it that lasts the rest of the bar.
const LONG_AFTER_THE_BEAT: WrittenPart = WrittenPart { steps: "##------", steps_a_whole_note: 8 };
/// A tune that rests in the middle of the bar, a part that begins in that gap and lasts into the tune, and what is
/// heard of it.
const TUNE_WITH_A_GAP: WrittenPart = WrittenPart { steps: "#..#", steps_a_whole_note: 4 };
const FROM_THE_GAP_INTO_THE_TUNE: WrittenPart =
    WrittenPart { steps: ".#--", steps_a_whole_note: 4 };
const IN_THE_GAP: WrittenPart = WrittenPart { steps: ".#-.", steps_a_whole_note: 4 };
/// A bar whose first note falls on its second beat, and that note alone.
const LATE_BAR: WrittenPart = WrittenPart { steps: ".###", steps_a_whole_note: 4 };
const SECOND_BEAT: WrittenPart = WrittenPart { steps: ".#..", steps_a_whole_note: 4 };

/// Three beats of a quarter a bar.
const THREE_FOUR: (i64, i64) = (3, 4);
/// The share of its loudness a note one step softer has left: about 6 dB less.
const SOFTER_SHARE: f64 = 0.6;
/// The loosest a Musician plays, and a time longer than a start so loose may move, as a share of a whole note: a 150th
/// lasts 13 thousandths of a second at the scenario's tempo.
const LOOSEST: i64 = 3;
const LONGER_THAN_A_MOVE: (i128, i128) = (1, 150);

impl WrittenPart {
    /// How long a step lasts.
    fn step_size(&self) -> Rational {
        Rational::new(1, self.steps_a_whole_note)
    }

    /// The part as a pattern of one repeated note.
    fn pattern(&self) -> Pattern {
        let steps = self.steps.len() as i64;
        let mut pattern =
            Pattern::blank(steps, None, TrackType::Normal, self.step_size()).expect("a pattern");
        for (step, mark) in self.steps.chars().enumerate() {
            let (row, value) = match mark {
                STRUCK => (PatternRowWords::DEGREE, Data::whole(1)),
                HELD_ON => (PatternRowWords::TIE, Data::Bool(true)),
                _ => continue,
            };
            pattern.set_value(row, step, Some(value)).expect("a step it takes");
        }
        pattern
    }

    /// The part on the flute.
    fn song(&self) -> Setlist {
        song_on(FLUTE, self.pattern())
    }

    /// When each of the part's notes starts and ends.
    fn times(&self) -> Vec<(Rational, Rational)> {
        times(&self.song())
    }
}

/// What each note the lead's clip sounds tells of itself.
fn of_each_note<T>(set: &Setlist, tell: impl Fn(&NoteEvent) -> T) -> Vec<T> {
    heard(set).iter().map(tell).collect()
}

/// When each note the lead's clip sounds starts and ends.
fn times(set: &Setlist) -> Vec<(Rational, Rational)> {
    of_each_note(set, |note| (note.start, note.end))
}

fn starts(set: &Setlist) -> Vec<Rational> {
    of_each_note(set, |note| note.start)
}

fn velocities(set: &Setlist) -> Vec<i64> {
    of_each_note(set, |note| note.velocity)
}

/// A part played by a Musician as busy as an activity says.
fn as_busy_as(activity: Activity, part: WrittenPart) -> Setlist {
    let mut player = musician();
    player.set(&ACTIVITY, Some(activity)).expect("an activity");
    played_by(part.song(), player)
}

/// A Musician that gives way to the tune in a way.
fn giving_way(gives_way: GivingWay) -> GeneratorSettings {
    let mut player = musician();
    player.set(&GIVES_WAY, Some(gives_way)).expect("a way of giving way");
    player
}

/// A part played by a Musician round a tune another track plays.
fn round_a_tune(part: WrittenPart, tune: WrittenPart, mut player: GeneratorSettings) -> Setlist {
    let mut set = part.song();
    let tune = add_playing_track(&mut set, TUNE, tune.pattern());
    player.set(&TUNE_FROM, Some(tune)).expect("the tune's track");
    played_by(set, player)
}

/// A part in a scene of a kind, played by a Musician that plays a verse in a form.
fn in_a_scene_of(kind: SceneSection, part: WrittenPart, in_verses: SectionForm) -> Setlist {
    let mut set = part.song();
    let scene = set.song_mut(spec::SONG).and_then(|song| song.scene_mut(0)).expect("the scene");
    scene.set(&SECTION, Some(kind)).expect("the scene's kind");
    let verse = SceneSection::Verse.word();
    let mut player = musician();
    let mut row = section(&player, verse);
    row.set(&PLAYED, Some(in_verses)).expect("a form");
    set_section(&mut player, verse, &row).expect("the verse's row");
    played_by(set, player)
}

/// Holds that notes softened have a share of their loudness left, to within one step of velocity.
fn assert_left(softened: &[i64], written: &[i64], share: f64) {
    let is_near = |(softened, written): (&i64, &i64)| {
        (*softened as f64 - *written as f64 * share).abs() <= 1.0
    };
    assert_eq!(softened.len(), written.len());
    assert!(softened.iter().zip(written).all(is_near), "{softened:?} of {written:?}");
}

#[test]
fn a_softer_section_and_giving_way_some_lower_every_note_by_the_same_share_of_its_loudness() {
    let in_section = |kind| velocities(&in_a_scene_of(kind, FOUR_QUARTERS, SectionForm::Softer));
    let (whole, softer) = (in_section(SceneSection::Chorus), in_section(SceneSection::Verse));
    let under_the_tune =
        |way| velocities(&round_a_tune(FOUR_QUARTERS, FOUR_QUARTERS, giving_way(way)));
    assert_eq!(whole, velocities(&FOUR_QUARTERS.song()));
    assert_left(&softer, &whole, SOFTER_SHARE);
    assert_eq!(under_the_tune(GivingWay::Some), softer);
    assert_left(&under_the_tune(GivingWay::Often), &whole, SOFTER_SHARE * SOFTER_SHARE);
}

#[test]
fn a_sparse_and_a_light_part_leave_out_the_weakest_places_of_the_bar_first() {
    let cases = [
        (Activity::Sparse, FOUR_QUARTERS, FIRST_AND_THIRD),
        (Activity::Light, FOUR_QUARTERS, ALL_BUT_THE_LAST),
        (Activity::Sparse, EIGHT_EIGHTHS, FOUR_QUARTERS),
        (Activity::Light, EIGHT_EIGHTHS, SIX_EIGHTHS_WITH_EVERY_BEAT),
        (Activity::Sparse, WHOLE_NOTE, WHOLE_NOTE),
        (Activity::Light, WHOLE_NOTE, WHOLE_NOTE),
        (Activity::AsWritten, EIGHT_EIGHTHS, EIGHT_EIGHTHS),
    ];
    for (activity, written, played) in cases {
        let heard = starts(&as_busy_as(activity, written));
        assert_eq!(heard, starts(&played.song()), "{activity:?}: {written:?}");
    }
}

#[test]
fn a_sparse_part_in_three_four_plays_fewer_notes_than_a_light_one() {
    let (beats, unit) = THREE_FOUR;
    for (activity, played) in
        [(Activity::Sparse, FIRST_TWO_OF_THREE), (Activity::Light, THREE_QUARTERS)]
    {
        let mut set = as_busy_as(activity, THREE_QUARTERS);
        let signature = TimeSignature::new(beats, unit).expect("a time signature");
        let song = set.song_mut(spec::SONG).expect("the song");
        song.set(&TIME_SIGNATURE, Some(signature)).expect("three beats a bar");
        assert_eq!(starts(&set), starts(&played.song()), "{activity:?}");
    }
}

#[test]
fn a_busy_part_strikes_a_whole_note_on_every_quarter_and_a_very_busy_one_on_every_eighth() {
    let cases = [
        (Activity::Busy, WHOLE_NOTE, FOUR_QUARTERS),
        (Activity::VeryBusy, WHOLE_NOTE, EIGHT_EIGHTHS),
        (Activity::Busy, FOUR_QUARTERS, EIGHT_EIGHTHS),
        (Activity::Busy, EIGHT_EIGHTHS, EIGHT_EIGHTHS),
    ];
    for (activity, written, played) in cases {
        let heard = times(&as_busy_as(activity, written));
        assert_eq!(heard, played.times(), "{activity:?}: {written:?}");
    }
}

#[test]
fn giving_way_often_leaves_out_every_note_off_the_beat_however_long() {
    let set = round_a_tune(LONG_AFTER_THE_BEAT, WHOLE_NOTE, giving_way(GivingWay::Often));
    assert_eq!(starts(&set), starts(&FIRST_QUARTER.song()));
}

#[test]
fn a_part_that_plays_in_the_gaps_is_silent_under_a_tune_that_never_rests() {
    let in_the_gaps = giving_way(GivingWay::PlaysInTheGaps);
    let set = round_a_tune(EIGHT_EIGHTHS, FOUR_QUARTERS, in_the_gaps);
    assert_eq!(times(&set), Vec::new());
}

#[test]
fn a_note_begun_in_a_gap_stops_where_the_tune_comes_back() {
    for notes in [NoteLength::AsWritten, NoteLength::Held] {
        let mut player = giving_way(GivingWay::PlaysInTheGaps);
        player.set(&NOTES, Some(notes)).expect("how it joins its notes");
        let set = round_a_tune(FROM_THE_GAP_INTO_THE_TUNE, TUNE_WITH_A_GAP, player);
        assert_eq!(times(&set), IN_THE_GAP.times(), "{notes:?}");
    }
}

#[test]
fn hits_play_each_bars_first_note_wherever_in_the_bar_it_falls() {
    let set = in_a_scene_of(SceneSection::Verse, LATE_BAR, SectionForm::Hits);
    assert_eq!(times(&set), SECOND_BEAT.times());
}

#[test]
fn a_loose_players_notes_wander_in_time_and_loudness_the_same_at_every_play_from_one_seed() {
    let mut player = musician();
    player.set(&LOOSENESS, Some(LOOSEST)).expect("as loose as it goes");
    let (written, loose) = (EIGHT_EIGHTHS.song(), EIGHT_EIGHTHS.song());
    let loose = played_by(loose, player);
    assert_ne!(starts(&loose), starts(&written));
    assert_ne!(velocities(&loose), velocities(&written));
    let furthest = Rational::new(LONGER_THAN_A_MOVE.0, LONGER_THAN_A_MOVE.1);
    for (heard, start) in starts(&loose).into_iter().zip(starts(&written)) {
        assert!(heard < start + furthest && start < heard + furthest, "{heard} for {start}");
    }
    let exported = |seed| {
        let grid = rendered_from(&loose, seed);
        song_file(&grid, spec::SONG, SongFileKind::Plain).expect("the file writes").1
    };
    assert_eq!(exported(TEST_SEED), exported(TEST_SEED));
    assert_ne!(exported(TEST_SEED), exported(TEST_SEED + 1));
}
