// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The model's edits of a pattern's cells applied as a front end runs them: the piano roll's notes, a kit's hits, a
//! write of a step's rows, and Insert step and Remove step, each with what it refuses.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::constants::units::{PAIR, PERCENT};
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_math::rational::Rational;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::addresses::PatternRef;
use llamatron_model::commands::dialog::{Answer, DialogInput};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::constants::file_format::{PatternRowWords, PatternWords, CHORD_SYMBOLS};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::pattern::hit_edits::{
    HitCell, HitDrag, KitPlace, FLIP_ACCENT, MOVE_HIT, PUT_HIT, PUT_OR_TAKE_HIT, RESET_VELOCITY,
    TYPE_HIT_NUMBER,
};
use llamatron_model::objects::pattern::kit_hits::{KitHit, PLAIN_HIT};
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::manipulation_table::MANIPULATIONS;
use llamatron_model::objects::pattern::note_edits::{
    DragShape, NoteDrag, NotePlace, DRAG_NOTE, ERASE_NOTE, LENGTHEN_NOTE, PLACE_NOTE, SHORTEN_NOTE,
    SPLIT_NOTE, TOGGLE_ACCENT, TOGGLE_FLAT, TOGGLE_GLIDE, TOGGLE_SHARP,
};
use llamatron_model::objects::pattern::notes::{
    has_sound, note_span, note_steps, value, NoteEnd, StepNote,
};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{
    Pattern, GROUPING, INSERT_STEP, MAX_STEP_SIZE, MIN_STEPS, REMOVE_STEP, STEP_SIZE,
    TIME_SIGNATURE,
};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::labels::ManipulationLabel;

use crate::operations::GLOBAL;

const SONG: &str = "a song";
const PATTERN: &str = "a riff";
const STEPS: i64 = 8;
const SEED: i128 = 7;
const SOUND: i64 = 36;
const VELOCITY: i64 = 90;
/// The hit put at a place whose new hits have this velocity.
const NEW_HIT: KitHit = KitHit { velocity: VELOCITY, ..PLAIN_HIT };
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
    set.add_pattern(PATTERN, Pattern::blank_of_kind(steps, None, kind).ok()?).ok()?;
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
fn kit_place(lane: KitLane) -> KitPlace {
    KitPlace { name: PATTERN.to_string(), sound: SOUND, step: FIRST_STEP, lane, velocity: VELOCITY }
}

fn hit_at(lane: KitLane) -> Target {
    Target::Hit(kit_place(lane))
}

/// The hit of the test's voice on the first step stepped once in a lane, up or down.
fn step_first_hit(set: &mut Setlist, lane: KitLane, direction: i64) -> Result<(), Refused> {
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    kit_place(lane).step_hit(&mut scope, direction)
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
    let lengths = [&ERASE_NOTE, &LENGTHEN_NOTE, &SHORTEN_NOTE];
    let switches = [&TOGGLE_SHARP, &TOGGLE_FLAT, &TOGGLE_GLIDE, &TOGGLE_ACCENT];
    for operation in lengths.into_iter().chain(switches) {
        let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
        let refused = apply(&mut set, operation, note_at(rest, None), Vec::new());
        assert!(refused.is_err(), "{:?} is refused off a note", operation.title);
    }
}

#[test]
fn a_one_step_note_is_not_split_is_shortened_to_a_quarter_of_the_step_and_is_lengthened_into_a_rest(
) {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    apply(&mut set, &PLACE_NOTE, note_at(FIRST_STEP, None), Vec::new()).expect(PUT);
    let on_note = || note_at(FIRST_STEP, Some(FIRST_STEP));
    assert!(apply(&mut set, &SPLIT_NOTE, on_note(), Vec::new()).is_err(), "nothing to split");
    apply(&mut set, &SHORTEN_NOTE, on_note(), Vec::new()).expect("a half of the step");
    apply(&mut set, &SHORTEN_NOTE, on_note(), Vec::new()).expect("a quarter of the step");
    assert!(apply(&mut set, &SHORTEN_NOTE, on_note(), Vec::new()).is_err(), "the shortest");
    for longer in ["a half of the step", "the step", "two steps"] {
        apply(&mut set, &LENGTHEN_NOTE, on_note(), Vec::new()).expect(longer);
    }
}

const SIXTEENTH: Rational = Rational::from_lowest_terms(1, 16);
const THIRTY_SECOND: Rational = Rational::from_lowest_terms(1, 32);
const QUARTERS_OF_A_STEP: i128 = 4;

/// A note on the first step whose right edge is dragged.
struct DragCase {
    step_size: Rational,
    /// The step the pointer is on, and how far across it, in percent.
    pointer: (usize, i128),
    /// The step where the note's pitch starts again.
    next: Option<usize>,
    /// How many quarters of a step the note then lasts, and how many after `[`, none where it is the shortest.
    lasts: i128,
    shortened: Option<i128>,
}

static DRAG_CASES: [DragCase; 6] = [
    DragCase { step_size: SIXTEENTH, pointer: (0, 75), next: None, lasts: 3, shortened: Some(2) },
    DragCase { step_size: SIXTEENTH, pointer: (2, 30), next: None, lasts: 9, shortened: Some(5) },
    DragCase { step_size: SIXTEENTH, pointer: (2, 95), next: None, lasts: 12, shortened: Some(8) },
    DragCase {
        step_size: SIXTEENTH,
        pointer: (6, 50),
        next: Some(4),
        lasts: 16,
        shortened: Some(12),
    },
    // To the pattern's end, and to 1/64, the shortest note.
    DragCase { step_size: SIXTEENTH, pointer: (8, 50), next: None, lasts: 32, shortened: Some(28) },
    DragCase { step_size: THIRTY_SECOND, pointer: (0, 0), next: None, lasts: 2, shortened: None },
];

/// How many quarters of a step the note on the first step lasts, as the roll draws it.
fn first_note_quarters(set: &Setlist) -> Option<Rational> {
    let scope = ReadScope::new(set, &GLOBAL, SONG)?;
    let roll = Roll::of(scope, PATTERN);
    let end = roll.notes().find(|note| note.first_step() == FIRST_STEP)?.end();
    Some(end * Rational::whole(QUARTERS_OF_A_STEP))
}

#[test]
fn a_dragged_note_ends_at_the_nearest_quarter_of_a_step_and_is_shortened_from_there() {
    for case in &DRAG_CASES {
        let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
        let pattern = set.pattern_mut(PATTERN).expect("the pattern");
        pattern.set(&STEP_SIZE, Some(case.step_size)).expect(PUT);
        for step in [Some(FIRST_STEP), case.next].into_iter().flatten() {
            apply(&mut set, &PLACE_NOTE, note_at(step, None), Vec::new()).expect(PUT);
        }
        let (step, percent) = case.pointer;
        let end = NoteEnd { step, across: Rational::new(percent, PERCENT.into()) };
        let drag = NoteDrag {
            name: PATTERN.to_string(),
            before: set.pattern(PATTERN).expect("the pattern").clone(),
            shape: DragShape::Stretch { start: FIRST_STEP, end },
            is_new_pitch: false,
        };
        apply(&mut set, &DRAG_NOTE, Target::NoteDrag(Box::new(drag)), Vec::new()).expect(PUT);
        let dragged_to = case.pointer;
        let lasts = first_note_quarters(&set);
        assert_eq!(lasts, Some(Rational::whole(case.lasts)), "dragged to {dragged_to:?}");
        let on_note = note_at(FIRST_STEP, Some(FIRST_STEP));
        let is_shortened = apply(&mut set, &SHORTEN_NOTE, on_note, Vec::new()).is_ok();
        assert_eq!(is_shortened, case.shortened.is_some(), "[ after {dragged_to:?}");
        let expected = Rational::whole(case.shortened.unwrap_or(case.lasts));
        assert_eq!(first_note_quarters(&set), Some(expected), "[ after {dragged_to:?}");
    }
}

#[test]
fn a_hit_is_put_at_the_places_velocity_stepped_from_it_and_back_to_it_and_accented() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    apply(&mut set, &PUT_OR_TAKE_HIT, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(NEW_HIT), "a hit at the place's velocity");
    step_first_hit(&mut set, KitLane::Velocity, 1).expect(PUT);
    let raised = first_hit(&set).map(|hit| hit.velocity);
    assert!(raised.is_some_and(|raised| raised > VELOCITY), "above the place's: {raised:?}");
    apply(&mut set, &RESET_VELOCITY, hit_at(KitLane::Velocity), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(NEW_HIT), "Bksp gives it the place's again");
    apply(&mut set, &FLIP_ACCENT, hit_at(KitLane::Accent), Vec::new()).expect(PUT);
    assert!(first_hit(&set).is_some_and(|hit| hit.accent), "the hit is accented");
}

/// Space on the Velocity or the Chance lane of a step with no hit puts one, and changes nothing where a hit is.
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

/// An accent or a chance set on a step with no hit puts a hit there; `[` or `]` on the Accent lane there puts none.
#[test]
fn an_accent_or_a_chance_set_on_a_step_with_no_hit_puts_one() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    step_first_hit(&mut set, KitLane::Accent, 1).expect(PUT);
    assert_eq!(first_hit(&set), None, "the Accent lane stepped puts no hit");
    apply(&mut set, &FLIP_ACCENT, hit_at(KitLane::Accent), Vec::new()).expect(PUT);
    assert_eq!(first_hit(&set), Some(KitHit { accent: true, ..NEW_HIT }));
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    let chance = 50;
    let typed = vec![Answer::Text(chance.to_string())];
    apply(&mut set, &TYPE_HIT_NUMBER, hit_at(KitLane::Chance), typed).expect(PUT);
    assert_eq!(first_hit(&set), Some(KitHit { chance: Some(chance), ..NEW_HIT }));
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    step_first_hit(&mut set, KitLane::Chance, 1).expect(PUT);
    assert_eq!(first_hit(&set), Some(NEW_HIT), "a chance stepped up from always is always");
}

/// The hits of the test's kit: one with a value of its own on every lane, on the first step, and a plain one on another
/// drum's step after it.
const LOUD_ACCENTED: KitHit = KitHit { velocity: 110, accent: true, chance: Some(50) };
const DRAGGED_FROM: HitCell = HitCell { sound: SOUND, step: FIRST_STEP };
const OTHER_DRUMS_HIT: HitCell = HitCell { sound: SOUND + 2, step: FIRST_STEP + 1 };

#[test]
fn a_hit_moved_has_its_velocity_accent_and_probability_and_replaces_a_hit_there() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    let kit = set.pattern_mut(PATTERN).expect("the pattern");
    for (cell, hit) in [(DRAGGED_FROM, LOUD_ACCENTED), (OTHER_DRUMS_HIT, PLAIN_HIT)] {
        kit.set_hit(cell.sound, cell.step, Some(hit)).expect(PUT);
    }
    let before = kit.clone();
    let cases = [
        ("an empty step", HitCell { step: OTHER_DRUMS_HIT.step, ..DRAGGED_FROM }, PAIR),
        ("another drum", HitCell { sound: OTHER_DRUMS_HIT.sound, ..DRAGGED_FROM }, PAIR),
        ("a hit", OTHER_DRUMS_HIT, 1),
    ];
    for (onto, to, count) in cases {
        let (name, before) = (PATTERN.to_string(), before.clone());
        let drag = HitDrag { name, before, from: DRAGGED_FROM, to };
        apply(&mut set, &MOVE_HIT, Target::HitDrag(Box::new(drag)), Vec::new()).expect(PUT);
        let hits = set.pattern(PATTERN).expect("the pattern").hits();
        assert_eq!(hits.at(to.sound, to.step), Some(LOUD_ACCENTED), "moved onto {onto}");
        assert_eq!(hits.at(DRAGGED_FROM.sound, DRAGGED_FROM.step), None, "moved onto {onto}");
        let every = [SOUND, OTHER_DRUMS_HIT.sound].map(|sound| {
            (0..STEPS as usize).filter(|step| hits.at(sound, *step).is_some()).count()
        });
        assert_eq!(every.iter().sum::<usize>(), count, "the hits there are, moved onto {onto}");
    }
}

/// A velocity stepped on a step with no hit puts a hit with a velocity of its own, a stride from the place's; one typed
/// there puts a hit with the velocity typed (3256).
#[test]
fn a_velocity_stepped_or_typed_on_a_step_with_no_hit_puts_one_with_that_velocity() {
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    step_first_hit(&mut set, KitLane::Velocity, -1).expect(PUT);
    let stepped = KitLane::Velocity.with_number(NEW_HIT, VELOCITY - KitLane::Velocity.stride());
    assert_eq!(first_hit(&set), Some(stepped));
    let mut set = one_pattern(TrackType::Kit, STEPS).expect("a kit pattern");
    let typed_velocity = 64;
    let typed = vec![Answer::Text(typed_velocity.to_string())];
    apply(&mut set, &TYPE_HIT_NUMBER, hit_at(KitLane::Velocity), typed).expect(PUT);
    let typed_hit = KitHit { velocity: typed_velocity, ..NEW_HIT };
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
        assert_eq!(velocity(&set), Some(end), "{past} takes {end}");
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
fn a_note_or_a_grab_written_on_a_tied_step_replaces_the_tie() {
    let sounds = [
        (PatternRowWords::DEGREE, Data::whole(FIRST_DEGREE)),
        (PatternRowWords::GRAB, Data::Bool(true)),
    ];
    let tied = FIRST_STEP + 1;
    for sound in sounds {
        let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
        write_rows(&mut set, tied, vec![(PatternRowWords::TIE, Data::Bool(true))]).expect(PUT);
        write_rows(&mut set, tied, vec![sound.clone()]).expect(PUT);
        let pattern = set.pattern(PATTERN).expect("the pattern");
        assert!(has_sound(pattern, tied), "{sound:?}");
        assert_eq!(value(pattern, PatternRowWords::TIE, tied), Some(&Data::Bool(false)));
    }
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

/// The steps the tests' long note lasts, and the step it is split at.
const LONG_NOTE: usize = 4;
const SPLIT_STEP: usize = 1;

/// Some rows of a step of the test's pattern written.
fn write_rows(set: &mut Setlist, step: usize, rows: Vec<(&str, Data)>) -> Result<(), Refused> {
    let writes = rows.into_iter().map(|(row, value)| (row.to_string(), Some(value))).collect();
    let rows = StepRows { writes };
    let target = Target::Step(StepWrite { name: PATTERN.to_string(), step, rows });
    apply(set, &WRITE_STEP, target, Vec::new()).map(drop)
}

/// The steps each note of the test's pattern starts on and lasts.
fn notes_shown(set: &Setlist) -> Option<Vec<(usize, usize)>> {
    let pattern = set.pattern(PATTERN)?;
    let span = |step| (step, note_span(pattern, step, pattern.get(&STEP_SIZE)));
    Some(note_steps(pattern).into_iter().map(span).collect())
}

/// A chord with a value on many rows, as a person builds it in the window of its note.
fn chord_rows() -> Vec<(&'static str, Data)> {
    let (inversion, chance, ratchet) = (1, 50, 2);
    vec![
        (PatternRowWords::DEGREE, Data::whole(FIRST_DEGREE)),
        (PatternRowWords::OCTAVE, Data::whole(OCTAVE)),
        (PatternRowWords::CHORD, Data::text(CHORD_SYMBOLS[0])),
        (PatternRowWords::INVERSION, Data::whole(inversion)),
        (PatternRowWords::ACCENT, Data::Bool(true)),
        (PatternRowWords::PROBABILITY, Data::whole(chance)),
        (PatternRowWords::RATCHET, Data::whole(ratchet)),
    ]
}

/// A value for a step's row: the step, the row and the value.
type StepValue = (usize, &'static str, Data);

/// The writes that make the first step's note long: ties on the steps after it, or its own Gate.
fn lengthenings(set: &Setlist) -> Option<Vec<Vec<StepValue>>> {
    let ties =
        (FIRST_STEP + 1..LONG_NOTE).map(|step| (step, PatternRowWords::TIE, Data::Bool(true)));
    let gate = set.pattern(PATTERN)?.get(&STEP_SIZE) * Rational::whole(LONG_NOTE as i128);
    let by_gate = (FIRST_STEP, PatternRowWords::GATE, Data::fraction(gate));
    Some(vec![ties.collect(), vec![by_gate]])
}

/// A long chord split plays the same chord twice: its second part has every value of the first but its length, whether
/// ties or its Gate make it long, and the two together last as long as it did.
#[test]
fn a_long_note_split_has_every_value_of_the_note_on_both_parts_and_lasts_as_long() {
    let blank = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    for lengthening in lengthenings(&blank).expect("the pattern") {
        let by = format!("{lengthening:?}");
        let mut set = blank.clone();
        write_rows(&mut set, FIRST_STEP, chord_rows()).expect(PUT);
        for (step, row, value) in lengthening {
            write_rows(&mut set, step, vec![(row, value)]).expect(PUT);
        }
        assert_eq!(notes_shown(&set), Some(vec![(FIRST_STEP, LONG_NOTE)]), "long by {by}");
        let target = note_at(SPLIT_STEP, Some(FIRST_STEP));
        apply(&mut set, &SPLIT_NOTE, target, Vec::new()).expect(PUT);
        let parts = vec![(FIRST_STEP, SPLIT_STEP), (SPLIT_STEP, LONG_NOTE - SPLIT_STEP)];
        assert_eq!(notes_shown(&set), Some(parts), "long by {by}");
        let pattern = set.pattern(PATTERN).expect("the pattern");
        for (row, _) in chord_rows() {
            let on_part = |step| value(pattern, row, step);
            assert_eq!(on_part(SPLIT_STEP), on_part(FIRST_STEP), "{row}, long by {by}");
        }
    }
}

/// A manipulation that takes another pattern lists only the patterns it can take: those of the pattern's kind, and none
/// for a kit's, which it refuses.
#[test]
fn interleave_and_splice_list_only_the_patterns_they_can_take() {
    let mut set = one_pattern(TrackType::Normal, STEPS).expect("a pattern");
    let (melodic, kit) = ("a tune", "a kit part");
    let others = [
        (melodic, TrackType::Normal),
        ("a drum part", TrackType::Drum),
        (kit, TrackType::Kit),
        ("another kit part", TrackType::Kit),
    ];
    for (name, kind) in others {
        let blank = Pattern::blank_of_kind(STEPS, None, kind).expect("blank steps");
        set.add_pattern(name, blank).expect("a pattern added");
    }
    let combining = [
        ManipulationLabel::INTERLEAVE,
        ManipulationLabel::SPLICE,
        ManipulationLabel::SPLICE_BEFORE,
        ManipulationLabel::SPLICE_AT_CURSOR,
    ];
    for label in combining {
        let manipulation = MANIPULATIONS.iter().find(|manipulation| manipulation.label == label);
        let manipulation = manipulation.expect("the manipulation");
        let asked = |name: &str| {
            let scope = ReadScope::new(&set, &GLOBAL, SONG).expect("the song");
            manipulation
                .prompt(&set, &WholePattern::new(scope, name, FIRST_STEP).expect("the pattern"))
        };
        let prompt = asked(PATTERN).expect("not refused").expect("a pattern asked");
        let Some(DialogInput::Choice(choice)) = prompt.input() else { panic!("{label} lists") };
        let listed: Vec<Answer> = choice.rows.iter().map(|row| row.answer.clone()).collect();
        assert_eq!(listed, [Answer::Name(melodic.to_string())], "{label}");
        assert!(asked(kit).is_err(), "{label} takes no kit");
    }
}
