// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Words: a line that counts until some are typed, typed as lines, stored one line each, written only once
//! they are typed or cleared, given to the first new pattern of a split alone, and kept by a pattern another is spliced
//! into.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::PatternRef;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::constants::file_format::{PatternWords, SetSectionWords};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::pattern::manipulation_table::{
    Manipulation, ManipulationInput, MANIPULATIONS,
};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::WORDS;
use llamatron_model::objects::setlist::pattern_groups::BlankPattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::labels::{ManipulationLabel, MSG_DEFAULT_WORDS};

const SONG: &str = "a song";
const PATTERN: &str = "a count";
const OTHER: &str = "an answer";
const STEPS: i64 = 8;
const SEED: i128 = 7;
const FIRST_STEP: usize = 0;
/// The steps each new pattern of a split takes, so that the pattern splits in two.
const SPLIT_STEPS: i64 = 4;
/// The steps of the pattern once the other's are spliced after its own.
const SPLICED_STEPS: i128 = 16;
/// The lines typed into Words, a blank one among them.
const TYPED: &str = "three\ntwo\n\none\ngo";
const OTHERS_WORDS: &str = "Yes";
const PUT: &str = "the edit is made";
const SET: &str = "a set of two patterns";

/// A set of one song and two blank patterns.
fn two_patterns() -> Option<Setlist> {
    let mut set = Setlist::empty().ok()?;
    set.add_starting_song(SONG).ok()?;
    for name in [PATTERN, OTHER] {
        let blank = BlankPattern { name, steps: STEPS, group: None, kind: TrackType::Normal };
        set.add_blank_pattern(&blank).ok()?;
    }
    Some(set)
}

/// An edit of a pattern's Words, as its Details tab makes it.
fn edit_words(set: &mut Setlist, pattern: &str, edit: FieldEdit<'_>) -> Result<(), Refused> {
    let rows = PatternRef { name: pattern.to_string() };
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    rows.edit(&mut scope, WORDS.id(), edit)
}

/// The text typed into a pattern's Words.
fn type_words(set: &mut Setlist, pattern: &str, typed: &str) -> Result<(), Refused> {
    edit_words(set, pattern, FieldEdit::Type(typed))
}

/// What the pattern's data writes for its Words; none where it leaves them out.
fn written_words(set: &Setlist) -> Option<Data> {
    let data = set.pattern(PATTERN).map(|pattern| pattern.to_data())?;
    data.get(PatternWords::WORDS).cloned()
}

/// A pattern's lines.
fn words(set: &Setlist, pattern: &str) -> Option<Vec<String>> {
    set.pattern(pattern).map(|pattern| pattern.get(&WORDS))
}

/// The lines a text types, one a line.
fn lines(typed: &str) -> Vec<String> {
    typed.lines().map(str::to_string).collect()
}

/// A manipulation made on the pattern, with its answer; none where the manipulation, the song or the pattern is missing
/// or the manipulation is refused.
fn manipulate(set: &mut Setlist, label: &str, answer: &Answer) -> Option<Outcome> {
    let manipulation: &Manipulation =
        MANIPULATIONS.iter().find(|manipulation| manipulation.label == label)?;
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    let target = WholePattern::new(scope.read_scope()?, PATTERN, FIRST_STEP)?;
    let mut random = MersenneTwister::new(Seed::Whole(SEED));
    manipulation.make(&mut scope, ManipulationInput::new(&target, Some(answer)), &mut random).ok()
}

/// The names of the set's patterns, in its order.
fn pattern_names(set: &Setlist) -> Vec<String> {
    set.items(SetSectionWords::PATTERNS).iter().map(|(name, _)| name.clone()).collect()
}

/// A new pattern says the line that counts, which its data leaves out, also once the very line is typed.
#[test]
fn a_new_pattern_says_a_line_that_counts_and_its_data_leaves_it_out() {
    let mut set = two_patterns().expect(SET);
    assert_eq!(words(&set, PATTERN), Some(lines(MSG_DEFAULT_WORDS)));
    assert_eq!(written_words(&set), None);
    type_words(&mut set, PATTERN, MSG_DEFAULT_WORDS).expect(PUT);
    assert_eq!(written_words(&set), None);
}

#[test]
fn each_line_typed_into_words_is_one_line_a_blank_one_among_them() {
    let mut set = two_patterns().expect(SET);
    type_words(&mut set, PATTERN, TYPED).expect(PUT);
    assert_eq!(words(&set, PATTERN), Some(lines(TYPED)));
}

#[test]
fn a_line_with_an_unknown_sound_between_slashes_is_refused_with_its_place_and_nothing_stored() {
    let mut set = two_patterns().expect(SET);
    let typed = "three\nsay /hEHQQ/";
    let refused = type_words(&mut set, PATTERN, typed).expect_err("QQ is no speech sound");
    let said =
        "line 2, character 9: a sound between slashes must be a speech sound's name, got (QQ)";
    assert_eq!(refused.lines, [said]);
    assert_eq!(words(&set, PATTERN), Some(lines(MSG_DEFAULT_WORDS)));
    type_words(&mut set, PATTERN, "say /hEHlOW/").expect("every sound between slashes is known");
}

/// Words typed away are cleared, which the pattern's data writes and reads back; the field cleared, as `Bksp` clears it,
/// says the line that counts again.
#[test]
fn words_typed_away_leave_the_pattern_none_until_the_field_is_cleared() {
    let mut set = two_patterns().expect(SET);
    type_words(&mut set, PATTERN, "").expect(PUT);
    assert_eq!(words(&set, PATTERN), Some(Vec::new()));
    assert_eq!(written_words(&set), Some(Data::Bool(false)));
    let read = Setlist::from_data(&set.to_data()).expect("the set's data reads");
    assert_eq!(words(&read, PATTERN), Some(Vec::new()), "still cleared once read");
    edit_words(&mut set, PATTERN, FieldEdit::Clear).expect(PUT);
    assert_eq!(words(&set, PATTERN), Some(lines(MSG_DEFAULT_WORDS)));
    assert_eq!(written_words(&set), None);
}

#[test]
fn a_split_gives_the_words_to_the_first_new_pattern_alone() {
    let mut set = two_patterns().expect(SET);
    type_words(&mut set, PATTERN, TYPED).expect(PUT);
    let before = pattern_names(&set);
    manipulate(&mut set, ManipulationLabel::SPLIT, &Answer::Number(SPLIT_STEPS)).expect(PUT);
    let made: Vec<String> =
        pattern_names(&set).into_iter().filter(|name| !before.contains(name)).collect();
    let made_words: Vec<Option<Vec<String>>> = made.iter().map(|name| words(&set, name)).collect();
    assert_eq!(made_words, [Some(lines(TYPED)), Some(Vec::new())]);
    assert_eq!(words(&set, PATTERN), Some(lines(TYPED)), "the split pattern is left as it was");
}

/// A split of a pattern whose Words nobody typed writes none in the patterns it makes.
#[test]
fn a_split_of_a_pattern_without_words_of_its_own_writes_none() {
    let mut set = two_patterns().expect(SET);
    manipulate(&mut set, ManipulationLabel::SPLIT, &Answer::Number(SPLIT_STEPS)).expect(PUT);
    let own = |name: &String| set.pattern(name).and_then(|pattern| pattern.own(&WORDS));
    assert!(pattern_names(&set).iter().all(|name| own(name).is_none()));
}

#[test]
fn a_pattern_another_is_spliced_into_keeps_its_own_words() {
    let mut set = two_patterns().expect(SET);
    type_words(&mut set, PATTERN, TYPED).expect(PUT);
    type_words(&mut set, OTHER, OTHERS_WORDS).expect(PUT);
    manipulate(&mut set, ManipulationLabel::SPLICE, &Answer::Name(OTHER.to_string())).expect(PUT);
    let steps = set.pattern(PATTERN).map(|pattern| pattern.step_count());
    assert_eq!(steps, Some(SPLICED_STEPS), "the other's steps are spliced in");
    assert_eq!(words(&set, PATTERN), Some(lines(TYPED)));
}
