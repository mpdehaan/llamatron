// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person sets on the set's things is in the file Save writes: the set saved and opened again holds it whole.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_document::testing::fixtures::empty_set;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetlistWords;
use llamatron_model::objects::choices::fade_apply::FadeApply;
use llamatron_model::objects::choices::ramp::RampSettings;
use llamatron_model::objects::pattern::{
    Pattern, FADE_IN, FADE_IN_APPLY, FADE_OUT, FADE_OUT_APPLY,
};
use llamatron_model::objects::setlist::Setlist;
use llamatron_tests::small_set::{samples, set_with};

/// The fades a person gives the new set's pattern: in from silence over a bar each time it plays, out to a quarter over
/// half a bar.
const IN_START: i64 = 0;
const IN_END: i64 = 100;
const IN_OVER: (i128, i128) = (1, 1);
const OUT_START: i64 = 80;
const OUT_END: i64 = 25;
const OUT_OVER: (i128, i128) = (1, 2);

/// The set Save writes from a document, opened again.
fn saved_and_opened(document: &Document) -> Setlist {
    Setlist::read_text(&document.file_text()).expect("the saved set opens")
}

/// The new set's first pattern.
fn first_pattern(setlist: &Setlist) -> String {
    setlist.patterns_in(None).into_iter().next().expect("the new set has a pattern")
}

/// A length in bars from its numerator and denominator.
fn length((numerator, denominator): (i128, i128)) -> Rational {
    Rational::new(numerator, denominator)
}

/// A set's data but the program version Save writes into it.
fn without_version(setlist: &Setlist) -> Data {
    let version = Data::text(SetlistWords::VERSION);
    let pairs = setlist.to_data().pairs().to_vec();
    Data::Map(pairs.into_iter().filter(|(key, _)| *key != version).collect())
}

/// One fade of a pattern as it holds it: its start, end and length, and when it plays.
#[derive(Debug, PartialEq)]
struct OwnFade {
    start: Option<i64>,
    end: Option<i64>,
    over: Option<Rational>,
    apply: Option<FadeApply>,
}

/// How many fades a pattern has: its fade in and its fade out.
const FADE_COUNT: usize = 2;
/// A pattern's fade in and its fade out.
type HeldFades = [OwnFade; FADE_COUNT];
/// The settings of one fade of a pattern: its ramp, and when it plays.
type FadeSettings = (&'static RampSettings<WholeKind>, &'static Setting<ChoiceKind<FadeApply>>);

/// The settings of a pattern's fade in and its fade out.
fn fade_settings() -> [FadeSettings; FADE_COUNT] {
    [(&FADE_IN, &FADE_IN_APPLY), (&FADE_OUT, &FADE_OUT_APPLY)]
}

/// A pattern's fade in and fade out, as it holds them.
fn fades_of(pattern: &Pattern) -> HeldFades {
    fade_settings().map(|(ramp, apply)| OwnFade {
        start: pattern.own(&ramp.start),
        end: pattern.own(&ramp.end),
        over: pattern.own(&ramp.over),
        apply: pattern.own(apply),
    })
}

/// A pattern's fades given it as a person sets them, each part through the pattern's own setting.
fn give_fades(pattern: &mut Pattern, fades: &HeldFades) {
    for ((ramp, apply), fade) in fade_settings().into_iter().zip(fades) {
        pattern.set(&ramp.start, fade.start).expect("a fade's start");
        pattern.set(&ramp.end, fade.end).expect("a fade's end");
        pattern.set(&ramp.over, fade.over).expect("a fade's length");
        pattern.set(apply, fade.apply).expect("when a fade plays");
    }
}

/// The fades a person gives the new set's pattern.
fn given_fades() -> HeldFades {
    let each_time = Some(FadeApply::EachTime);
    [
        OwnFade {
            start: Some(IN_START),
            end: Some(IN_END),
            over: Some(length(IN_OVER)),
            apply: each_time,
        },
        OwnFade {
            start: Some(OUT_START),
            end: Some(OUT_END),
            over: Some(length(OUT_OVER)),
            apply: each_time,
        },
    ]
}

#[test]
fn a_patterns_fade_in_and_fade_out_are_whole_after_saving_and_opening_the_set() {
    let mut document = empty_set();
    let pattern = first_pattern(document.setlist());
    document.change_set(|setlist| {
        give_fades(setlist.pattern_mut(&pattern).expect("the pattern"), &given_fades());
    });
    let opened = saved_and_opened(&document);
    let read = opened.pattern(&pattern).expect("the pattern is in the opened set");
    assert_eq!(fades_of(read), given_fades());
}

/// Each setting of every object's table, written alone into the small set, is in the set saved and opened again: the
/// set opened holds what the set saved held. A setting the small set does not read is left to the test of playing
/// every setting, which names it.
#[test]
fn every_setting_is_whole_after_saving_and_opening_the_set() {
    let mut lost = Vec::new();
    for (place, name, value) in samples() {
        let Ok(setlist) = Setlist::read_data(set_with(place, name, &value)) else { continue };
        let opened = saved_and_opened(&Document::new(setlist.clone(), None));
        if without_version(&opened) != without_version(&setlist) {
            lost.push(format!("{place:?} {name}"));
        }
    }
    assert!(lost.is_empty(), "settings not whole after saving:\n{}", lost.join("\n"));
}

/// Whether the set's data lists its empty groups of patterns.
fn lists_empty_groups(setlist: &Setlist) -> bool {
    setlist.to_data().get(SetlistWords::EMPTY_PATTERN_GROUPS).is_some()
}

/// A group Add Group made, which no pattern stands in, is a group of the set saved and opened again, still empty.
#[test]
fn an_empty_group_of_patterns_is_whole_after_saving_and_opening_the_set() {
    let empty_group = "fills";
    let mut document = empty_set();
    document.change_set(|setlist| setlist.add_pattern_group(empty_group).expect("a new group"));
    let opened = saved_and_opened(&document);
    assert_eq!(opened.pattern_groups(), [empty_group]);
    assert!(opened.patterns_in(Some(empty_group)).is_empty(), "still empty");
}

/// The set's file lists its groups only while one has no pattern: once a pattern joins the empty group, its patterns
/// alone make it, and the set saved and opened again still has it, the pattern in it.
#[test]
fn a_set_lists_its_groups_only_while_one_has_no_pattern() {
    let empty_group = "fills";
    let mut document = empty_set();
    assert!(!lists_empty_groups(document.setlist()), "a new set has no group");
    document.change_set(|setlist| setlist.add_pattern_group(empty_group).expect("a new group"));
    assert!(lists_empty_groups(document.setlist()), "the empty group is listed");
    let pattern = first_pattern(document.setlist());
    document.change_set(|setlist| {
        setlist.put_in_group(std::slice::from_ref(&pattern), Some(empty_group));
    });
    assert!(!lists_empty_groups(document.setlist()), "its pattern makes it");
    let opened = saved_and_opened(&document);
    assert_eq!(opened.pattern_groups(), [empty_group]);
    assert_eq!(opened.patterns_in(Some(empty_group)), [pattern]);
}
