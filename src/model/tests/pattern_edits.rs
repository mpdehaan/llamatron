// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The model's edits of a pattern's cells applied as a front end runs them: the piano roll's notes, a kit's hits, a
//! write of a step's rows, and Insert step and Remove step, each with what it refuses.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_math::rational::Rational;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::addresses::PatternRef;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::constants::file_format::{PatternRowWords, PatternWords};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::pattern::hit_edits::{
    KitPlace, FLIP_ACCENT, LOWER_HIT, PUT_HIT, PUT_OR_TAKE_HIT, RAISE_HIT, TYPE_HIT_NUMBER,
};
use llamatron_model::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::note_edits::{
    NotePlace, ERASE_NOTE, GRAB_NOTE, LENGTHEN_NOTE, PLACE_NOTE, SHARP_OR_FLAT, SHORTEN_NOTE,
    SPLIT_NOTE,
};
use llamatron_model::objects::pattern::notes::{has_sound, StepNote};
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{
    GROUPING, INSERT_STEP, MAX_STEP_SIZE, MIN_STEPS, REMOVE_STEP, STEP_SIZE, TIME_SIGNATURE,
};
use llamatron_model::objects::setlist::pattern_groups::BlankPattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;

use crate::operations::GLOBAL;

const SONG: &str = "a song";
const PATTERN: &str = "a riff";
const STEPS: i64 = 8;
const SEED: i128 = 7;
const SOUND: i64 = 36;
const VELOCITY: i64 = 90;
const FIRST_DEGREE: i64 = 1;
const OCTAVE: i64 = 4;
const FIRST_STEP: usize = 0;
/// What each test expects of an edit that is made.
const PUT: &str = "the edit is made";
const REFUSED: &str = "the edit is refused";

/// A set of one song and one blank pattern of a kind and a count of steps.
fn one_pattern(kind: TrackType, steps: i64) -> Option<Setlist> {
    let mut set = Setlist::empty().ok()?;
    set.add_starting_song(SONG).ok()?;
    let blank = BlankPattern { name: PATTERN, steps, group: None, kind };
    set.add_blank_pattern(&blank).ok()?;
    Some(set)
}

/// An operation applied to a set, on its song, with its answers.
fn apply(
    set: &mut Setlist,
    operation: &Operation,
    target: Target,
    answers: Vec<Answer>,
) -> Result<Outcome, Refused> {
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    let mut random = MersenneTwister::new(Seed::Whole(SEED));
    operation.apply(&mut scope, &Request { target, answers }, &mut random)
}

/// The piano roll's cursor on a step, on the note starting at a step or on none.
fn note_at(step: usize, note_under_cursor: Option<usize>) -> Target {
    let note = StepNote { degree: Data::whole(FIRST_DEGREE), octave: OCTAVE, accidental: None };
    let place = NotePlace {
        name: PATTERN.to_string(),
        step,
        note_under_cursor,
        covering: note_under_cursor,
        note,
    };
    Target::Note(place)
}

/// A kit's grid's cursor on the test's voice on the first step, stepping a lane.
fn hit_at(lane: KitLane) -> Target {
    let place = KitPlace {
        name: PATTERN.to_string(),
        sound: SOUND,
        step: FIRST_STEP,
        lane,
        velocity: VELOCITY,
    };
    Target::Hit(place)
}

/// Whether the first step of the test's pattern sounds.
fn sounds(set: &Setlist) -> bool {
    set.pattern(PATTERN).is_some_and(|pattern| has_sound(pattern, FIRST_STEP))
}

/// The hit of the test's voice on the first step.
fn first_hit(set: &Setlist) -> Option<KitHit> {
    set.pattern(PATTERN)?.hits().at(SOUND, FIRST_STEP)
}

#[test]
fn place_puts_a_note_where_none_is_and_takes_away_the_one_there() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    apply(&mut set, &PLACE_NOTE, note_at(FIRST_STEP, None), Vec::new()).expect(PUT);
    assert!(sounds(&set), "the step sounds");
    apply(&mut set, &PLACE_NOTE, note_at(FIRST_STEP, Some(FIRST_STEP)), Vec::new()).expect(PUT);
    assert!(!sounds(&set), "the step is a rest");
}

#[test]
fn every_edit_of_the_note_under_the_cursor_is_refused_off_a_note() {
    let rest = 3;
    for operation in [&ERASE_NOTE, &LENGTHEN_NOTE, &SHORTEN_NOTE, &SHARP_OR_FLAT, &GRAB_NOTE] {
        let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
        let refused = apply(&mut set, operation, note_at(rest, None), Vec::new());
        assert!(refused.is_err(), "{:?} is refused off a note", operation.title);
    }
}

#[test]
fn a_one_step_note_is_neither_shortened_nor_split_and_is_lengthened_into_a_rest() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    apply(&mut set, &PLACE_NOTE, note_at(FIRST_STEP, None), Vec::new()).expect(PUT);
    let on_note = || note_at(FIRST_STEP, Some(FIRST_STEP));
    assert!(apply(&mut set, &SHORTEN_NOTE, on_note(), Vec::new()).is_err(), "one step");
    assert!(apply(&mut set, &SPLIT_NOTE, on_note(), Vec::new()).is_err(), "nothing to split");
    apply(&mut set, &LENGTHEN_NOTE, on_note(), Vec::new()).expect(PUT);
}

#[test]
fn a_hit_is_put_at_the_default_velocity_stepped_from_the_places_and_accented() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &PUT_OR_TAKE_HIT, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(NEW_HIT), "a hit at the Default velocity");
    apply(&mut set, &RAISE_HIT, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    let raised = first_hit(&set).map(|hit| hit.velocity);
    let is_higher = matches!(raised, Some(HitVelocity::Own(velocity)) if velocity > VELOCITY);
    assert!(is_higher, "a velocity of its own, above the place's: {raised:?}");
    apply(&mut set, &FLIP_ACCENT, hit_at(KitLane::Accent), Vec::new()).expect(PUT);
    assert!(first_hit(&set).is_some_and(|hit| hit.accent), "the hit is accented");
}

/// Space on the Velocity or the Chance lane of a step with no hit puts one at the Default velocity, and changes
/// nothing where a hit is.
#[test]
fn put_hit_puts_a_hit_only_where_none_is() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &PUT_HIT, hit_at(KitLane::Chance), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(NEW_HIT));
    apply(&mut set, &FLIP_ACCENT, hit_at(KitLane::Accent), Vec::new()).expect(PUT);
    let accented = first_hit(&set);
    apply(&mut set, &PUT_HIT, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), accented, "the hit there stays as it was");
}

/// An accent or a chance set on a step with no hit puts a hit at the Default velocity there (2570 A); `[` or `]` on
/// the Accent lane there puts none.
#[test]
fn an_accent_or_a_chance_set_on_a_step_with_no_hit_puts_one() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &RAISE_HIT, hit_at(KitLane::Accent), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), None, "the Accent lane stepped puts no hit");
    apply(&mut set, &FLIP_ACCENT, hit_at(KitLane::Accent), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(KitHit { accent: true, ..NEW_HIT }));
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    let chance = 50;
    let typed = vec![Answer::Text(chance.to_string())];
    apply(&mut set, &TYPE_HIT_NUMBER, hit_at(KitLane::Chance), typed).expect(PUT);
    assert_eq!(first_hit(&set), Some(KitHit { chance: Some(chance), ..NEW_HIT }));
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &RAISE_HIT, hit_at(KitLane::Chance), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(NEW_HIT), "a chance stepped up from always is always");
}

/// A velocity stepped on a step with no hit puts a hit with a velocity of its own, a stride from the place's; one typed
/// there puts a hit with the velocity typed (3256).
#[test]
fn a_velocity_stepped_or_typed_on_a_step_with_no_hit_puts_one_with_that_velocity() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &LOWER_HIT, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    let stepped = KitLane::Velocity.with_number(NEW_HIT, VELOCITY - KitLane::Velocity.stride());
    assert_eq!(first_hit(&set), Some(stepped));
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    let typed_velocity = 64;
    let typed = vec![Answer::Text(typed_velocity.to_string())];
    apply(&mut set, &TYPE_HIT_NUMBER, hit_at(KitLane::Velocity), typed).expect(PUT);
    let typed_hit = KitHit { velocity: HitVelocity::Own(typed_velocity), ..NEW_HIT };
    assert_eq!(first_hit(&set), Some(typed_hit));
}

#[test]
fn a_lane_number_typed_outside_its_range_takes_its_nearer_end_and_a_word_is_refused() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &PUT_OR_TAKE_HIT, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    let typed = |text: &str| vec![Answer::Text(text.to_string())];
    let velocity = |set: &Setlist| first_hit(set).map(|hit| hit.velocity);
    let (lowest, highest) = KitLane::Velocity.range();
    for (past, end) in [(highest + 1, highest), (lowest - 1, lowest)] {
        let answer = typed(&past.to_string());
        apply(&mut set, &TYPE_HIT_NUMBER, hit_at(KitLane::Velocity), answer).expect(PUT);
        assert_eq!(velocity(&set), Some(HitVelocity::Own(end)), "{past} takes {end}");
    }
    let word = "loud";
    let refused = apply(&mut set, &TYPE_HIT_NUMBER, hit_at(KitLane::Velocity), typed(word));
    assert!(refused.is_err(), "{word} is no number");
}

#[test]
fn a_write_of_a_step_writes_its_rows_and_is_refused_past_the_last_step() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    let past_last = STEPS as usize;
    let write = |step: usize| {
        let rows = StepRows::write(PatternRowWords::DEGREE, Some(Data::whole(FIRST_DEGREE)));
        Target::Step(StepWrite { name: PATTERN.to_string(), step, rows })
    };
    apply(&mut set, &WRITE_STEP, write(FIRST_STEP), Vec::new()).expect(PUT);
    assert!(sounds(&set), "the step sounds");
    assert!(apply(&mut set, &WRITE_STEP, write(past_last), Vec::new()).is_err(), "no such step");
}

#[test]
fn insert_step_adds_a_step_and_remove_step_is_refused_on_a_patterns_only_step() {
    let mut set = one_pattern(TrackType::Normal, MIN_STEPS).expect("a pattern");
    let target = |set: &Setlist| {
        let scope = ReadScope::new(set, &GLOBAL, SONG).expect("the song");
        Target::Pattern(WholePattern::new(scope, PATTERN, FIRST_STEP).expect("the pattern"))
    };
    let steps = |set: &Setlist| set.pattern(PATTERN).map(|pattern| pattern.step_count());
    let only_step = target(&set);
    assert!(apply(&mut set, &REMOVE_STEP, only_step, Vec::new()).is_err(), "one step");
    let before_first = target(&set);
    apply(&mut set, &INSERT_STEP, before_first, Vec::new()).expect(PUT);
    assert_eq!(steps(&set), Some(MIN_STEPS as i128 + 1));
    let first_of_two = target(&set);
    apply(&mut set, &REMOVE_STEP, first_of_two, Vec::new()).expect(PUT);
    assert_eq!(steps(&set), Some(MIN_STEPS as i128));
}

/// A text that is no time signature, typed for a pattern's Time signature through its field, is refused in the
/// setting's own words with the text in parentheses, and the pattern keeps none (1719).
#[test]
fn a_time_signature_typed_that_is_none_is_refused_with_the_text_in_parentheses() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    let not_one = "7/9";
    let rows = PatternRef { name: PATTERN.to_string() };
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(&mut set, &mut global, SONG.to_string());
    let refused = rows.edit(&mut scope, TIME_SIGNATURE.id(), FieldEdit::Type(not_one));
    let lines = refused.expect_err(REFUSED).lines.concat();
    assert!(lines.contains(&format!("({not_one})")), "{lines}");
    let own = set.pattern(PATTERN).and_then(|pattern| pattern.own(&TIME_SIGNATURE));
    assert_eq!(own, None);
}

/// A pattern in 7/8 chooses its Grouping among 7/8's splits, and the set saves it and reads it back; Bksp gives it
/// back to the song, and the pattern's data then writes no grouping.
#[test]
fn a_patterns_grouping_is_saved_and_read_back_and_none_is_not_written() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    let (signature, grouping) = ("7/8", "2+3+2");
    let rows = PatternRef { name: PATTERN.to_string() };
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(&mut set, &mut global, SONG.to_string());
    rows.edit(&mut scope, TIME_SIGNATURE.id(), FieldEdit::Choose(Some(signature))).expect(PUT);
    rows.edit(&mut scope, GROUPING.id(), FieldEdit::Choose(Some(grouping))).expect(PUT);
    let again = Setlist::from_data(&set.to_data()).expect("the saved set opens");
    let own = again.pattern(PATTERN).and_then(|pattern| pattern.own(&GROUPING));
    assert_eq!(own.map(|own| own.to_text()), Some(grouping.to_string()));
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(&mut set, &mut global, SONG.to_string());
    rows.edit(&mut scope, GROUPING.id(), FieldEdit::Clear).expect(PUT);
    let data = set.pattern(PATTERN).map(|pattern| pattern.to_data());
    assert_eq!(data.as_ref().and_then(|data| data.get(PatternWords::GROUPING)), None);
}

/// A step size typed longer than the longest a step may be takes the longest, where it was refused; a word is refused
/// and the pattern keeps the step size it had.
#[test]
fn a_step_size_typed_longer_than_the_longest_takes_the_longest_and_a_word_is_refused() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    let rows = PatternRef { name: PATTERN.to_string() };
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(&mut set, &mut global, SONG.to_string());
    let past = (MAX_STEP_SIZE + 1).to_string();
    rows.edit(&mut scope, STEP_SIZE.id(), FieldEdit::Type(&past)).expect(PUT);
    let word = "long";
    let refused = rows.edit(&mut scope, STEP_SIZE.id(), FieldEdit::Type(word));
    assert!(refused.is_err(), "{word} is no length");
    let own = set.pattern(PATTERN).and_then(|pattern| pattern.own(&STEP_SIZE));
    assert_eq!(own, Some(Rational::whole(MAX_STEP_SIZE.into())));
}

/// A grouping typed that is not groups of two and three beats joined by plus signs is refused in the setting's own
/// words with the text in parentheses, and the pattern keeps none.
#[test]
fn a_grouping_typed_that_is_not_twos_and_threes_is_refused_with_the_text_in_parentheses() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    let not_one = "4+3";
    let rows = PatternRef { name: PATTERN.to_string() };
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(&mut set, &mut global, SONG.to_string());
    let refused = rows.edit(&mut scope, GROUPING.id(), FieldEdit::Type(not_one));
    let lines = refused.expect_err(REFUSED).lines.concat();
    assert!(lines.contains(&format!("({not_one})")), "{lines}");
    let own = set.pattern(PATTERN).and_then(|pattern| pattern.own(&GROUPING));
    assert_eq!(own, None);
}
