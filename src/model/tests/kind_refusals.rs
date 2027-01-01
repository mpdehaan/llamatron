// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of the patterns offered where a pattern is chosen, those of the kind that fits there; and of the refusal of a
//! pattern put where tracks of another kind play: pasted, dropped or its clip moved on Arrange, or dropped on a clip's
//! Patterns, for every pair of kinds, naming the pattern's kind and the tracks'.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::ClipRef;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::pattern_choice::{pattern_to_compare, PatternChoice};
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::LOAD_OVER;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::{
    DropPlace, DropTrack, ADD_CLIP, DROP_PATTERN, INSERT_CLIP_PATTERN,
};
use llamatron_model::objects::song::clipboard::{
    ArrangeItem, ArrangePlace, Taking, MOVE_CLIP, PASTE,
};
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::text::errors::ERR_NO_OTHER_PATTERNS;
use llamatron_strings::text::labels::MSG_DRUM_KINDS;
use llamatron_strings::text::messages::{MSG_PATTERN_KIND_REFUSED, MSG_SCENE_KIND_REFUSED};
use llamatron_strings::{fill, named};

use crate::list_operations::{add_pattern, add_track};
use crate::operations::{apply, one_song_set, GLOBAL, RIFF, SONG};

/// The first row of a clip's Patterns, counted from 0.
const FIRST_ROW: usize = 0;
const FIRST_SCENE: usize = 0;

/// A track of a kind, with a clip on the song's first scene playing a pattern of the kind.
struct KindTrack {
    kind: TrackType,
    track: TrackId,
    pattern: String,
}

/// An operation, what it acts on and its answers: a pattern put somewhere.
type Putting = (&'static Operation, Target, Vec<Answer>);

/// A set of one song with a track of every kind, each playing its own pattern of its kind on the first scene.
struct EveryKind {
    set: Setlist,
    scene: SceneId,
    tracks: Vec<KindTrack>,
}

/// A set of one song with a track of every kind, each playing its own pattern of its kind on the first scene.
fn set_of_every_kind() -> Option<EveryKind> {
    let mut set = one_song_set()?;
    let scene = set.song(SONG)?.scenes().first()?.id();
    let mut tracks = Vec::new();
    for &kind in TrackType::ALL {
        let track = add_track(&mut set, kind)?;
        let cell = arranged(ArrangePlace::Cell { scene, track });
        let new_pattern = vec![Answer::NewPattern(None)];
        apply(&mut set, &ADD_CLIP, cell, new_pattern).ok()?;
        let clip = ClipRef { scene: FIRST_SCENE, track };
        let pattern = clip.pattern_names(set.song(SONG)?)?.pop()?;
        tracks.push(KindTrack { kind, track, pattern });
    }
    Some(EveryKind { set, scene, tracks })
}

/// The patterns to choose from for an operation, or its refusal.
fn offered(
    set: &Setlist,
    operation: &Operation,
    target: impl Fn(ReadScope<'_>) -> Option<Target>,
) -> Option<Result<PatternChoice, Refused>> {
    let scope = ReadScope::new(set, &GLOBAL, SONG)?;
    operation.pattern_choice(scope, &Request::new(target(scope)?)).transpose()
}

#[test]
fn a_clip_and_load_over_offer_the_patterns_of_their_kind_and_compare_with_those_of_no_kit() {
    let EveryKind { mut set, scene, tracks } = set_of_every_kind().expect("a track of each kind");
    for KindTrack { kind, track, pattern } in &tracks {
        let cell = |_: ReadScope<'_>| Some(arranged(ArrangePlace::Cell { scene, track: *track }));
        let clip = offered(&set, &ADD_CLIP, cell).expect("a choice").expect("not refused");
        assert_eq!(clip.names, [pattern.as_str()], "a {kind:?} clip");
        let whole =
            |scope: ReadScope<'_>| WholePattern::new(scope, pattern, 0).map(Target::Pattern);
        let over = offered(&set, &LOAD_OVER, whole).expect("a choice");
        let none = Refused::said(ERR_NO_OTHER_PATTERNS.to_string());
        assert_eq!(over.err(), Some(none), "no other {kind:?} pattern");
    }
    add_pattern(&mut set, RIFF).expect("a second melodic pattern");
    let [melodic, voice, _] = tracks.as_slice() else { panic!("three kinds") };
    let whole =
        |scope: ReadScope<'_>| WholePattern::new(scope, &melodic.pattern, 0).map(Target::Pattern);
    let over = offered(&set, &LOAD_OVER, whole).expect("a choice").expect("not refused");
    assert_eq!(over.names, [RIFF]);
    let scope = ReadScope::new(&set, &GLOBAL, SONG).expect("the song");
    let compared = pattern_to_compare(scope, &melodic.pattern, None).names;
    assert_eq!(compared, [voice.pattern.as_str(), RIFF]);
}

/// What Arrange's cursor is on, the song stopped.
fn arranged(place: ArrangePlace) -> Target {
    Target::Arranged { place, is_playing: false }
}

/// A pattern's name as an answer.
fn named_answer(pattern: &str) -> Vec<Answer> {
    vec![Answer::Name(pattern.to_string())]
}

/// Where a pattern is dropped on Arrange: on a scene's row, on a track or a `+`.
fn dropped(scene: SceneId, track: DropTrack) -> Target {
    Target::Dropped(DropPlace { scene: Some(scene), track })
}

/// A kind's name as a sentence words it, such as "drum voice".
fn in_text(kind: TrackType) -> String {
    kind.label().to_lowercase()
}

/// The refusal a person reads, a message naming the pattern's kind and the tracks.
fn refusal(message: &str, pattern: TrackType, tracks: &str) -> Refused {
    let fills = [(fill::PATTERN, in_text(pattern).into()), (fill::TRACK, tracks.into())];
    Refused::said(named(message, &fills))
}

/// Each kind's pattern put, as a putting of it says, on each track of another kind: refused with a message naming the
/// pattern's kind and the track's, nothing changed.
fn assert_every_pair_refused(
    message: &str,
    every: EveryKind,
    putting: impl Fn(&KindTrack, &KindTrack, SceneId) -> Putting,
) {
    let EveryKind { mut set, scene, tracks } = every;
    for from in &tracks {
        for onto in tracks.iter().filter(|onto| onto.kind != from.kind) {
            let before = set.clone();
            let (operation, target, answers) = putting(from, onto, scene);
            let refused = apply(&mut set, operation, target, answers);
            let pair = (from.kind, onto.kind);
            let expected = refusal(message, from.kind, &in_text(onto.kind));
            assert_eq!(refused.err(), Some(expected), "{pair:?}");
            assert_eq!(set, before, "{pair:?}: nothing changed");
        }
    }
}

#[test]
fn a_clip_pasted_on_a_track_of_another_kind_is_refused_naming_both_kinds() {
    let every = set_of_every_kind().expect("a track of every kind");
    assert_every_pair_refused(MSG_PATTERN_KIND_REFUSED, every, |from, onto, scene| {
        let clip = ClipSlot::playing(&from.pattern).expect("a clip of the pattern");
        let after = ArrangePlace::Cell { scene, track: onto.track };
        let item = ArrangeItem::Clip(clip);
        (&PASTE, Target::Paste { item, taking: Taking::Copy, after }, Vec::new())
    });
}

/// A scene cut from a song that has a melodic track, say, where the song pasted into has a drum kit track.
#[test]
fn a_scene_pasted_with_a_clip_on_a_track_of_another_kind_is_refused_naming_both_kinds() {
    let every = set_of_every_kind().expect("a track of every kind");
    let cut_from = every.set.song(SONG).expect("the song").clone();
    assert_every_pair_refused(MSG_SCENE_KIND_REFUSED, every, |from, onto, scene| {
        let mut other_song = cut_from.clone();
        let clip = ClipSlot::playing(&from.pattern).expect("a clip of the pattern");
        other_song.replace_or_add_clip(FIRST_SCENE, onto.track, clip);
        let after = ArrangePlace::Scene(scene);
        let item = ArrangeItem::of(&other_song, after).expect("the scene");
        (&PASTE, Target::Paste { item, taking: Taking::Cut, after }, Vec::new())
    });
}

#[test]
fn a_clip_moved_to_a_track_of_another_kind_is_refused_naming_both_kinds() {
    let every = set_of_every_kind().expect("a track of every kind");
    assert_every_pair_refused(MSG_PATTERN_KIND_REFUSED, every, |from, onto, scene| {
        let [from, onto] = [from, onto].map(|each| ArrangePlace::Cell { scene, track: each.track });
        (&MOVE_CLIP, Target::MovingClip { from, onto }, Vec::new())
    });
}

#[test]
fn a_pattern_dropped_on_a_track_of_another_kind_is_refused_naming_both_kinds() {
    let every = set_of_every_kind().expect("a track of every kind");
    assert_every_pair_refused(MSG_PATTERN_KIND_REFUSED, every, |from, onto, scene| {
        let onto = dropped(scene, DropTrack::Existing(onto.track));
        (&DROP_PATTERN, onto, named_answer(&from.pattern))
    });
}

#[test]
fn a_pattern_dropped_on_a_clips_patterns_of_another_kind_is_refused_naming_both_kinds() {
    let every = set_of_every_kind().expect("a track of every kind");
    assert_every_pair_refused(MSG_PATTERN_KIND_REFUSED, every, |from, onto, scene| {
        let cell = ArrangePlace::Cell { scene, track: onto.track };
        let row = Target::Row { list: Box::new(arranged(cell)), row: FIRST_ROW };
        (&INSERT_CLIP_PATTERN, row, named_answer(&from.pattern))
    });
}

/// A pattern dropped on the `+` of the tracks of other kinds is refused, naming its kind and theirs, no track added:
/// a melodic pattern on the drum tracks' `+` ("drum tracks"), a drum voice's or a drum kit's on the melodic tracks'.
#[test]
fn a_pattern_dropped_on_the_plus_of_other_kinds_is_refused_naming_them() {
    let EveryKind { mut set, scene, tracks } = set_of_every_kind().expect("a track of every kind");
    for from in &tracks {
        let is_drums = !from.kind.is_drum();
        let onto = dropped(scene, DropTrack::New { is_drums });
        let before = set.clone();
        let refused = apply(&mut set, &DROP_PATTERN, onto, named_answer(&from.pattern));
        let others = match is_drums {
            true => MSG_DRUM_KINDS.to_string(),
            false => in_text(TrackType::Normal),
        };
        let expected = refusal(MSG_PATTERN_KIND_REFUSED, from.kind, &others);
        assert_eq!(refused.err(), Some(expected), "{:?}", from.kind);
        assert_eq!(set, before, "{:?}: no track added", from.kind);
    }
}
