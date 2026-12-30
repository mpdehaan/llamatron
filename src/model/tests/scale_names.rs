// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale whose type a set file writes in any spelling the file may use, natural minor as well as natural_minor, is
//! the same scale everywhere: in the Scales list and in the name of a note of a pattern that plays in it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::addresses::note_ref::{NotePosition, NoteRef};
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::operation::Target;
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite, WRITE_STEP};
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song;
use llamatron_model::pages::lists::{ListRows, SCALES};
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_music_theory::constants::scales::ScaleTypeWords;

use crate::list_operations::add_pattern;
use crate::operations::{apply, one_song_set, GLOBAL, RIFF, SONG};

const SCALE: &str = "the scale";
const ROOT: &str = "A";
/// The natural minor's type as a page writes it, and the spellings a file may write it in.
const WRITTEN: &str = ScaleTypeWords::NATURAL_MINOR;
const SPELLINGS: [&str; 3] = ["natural minor", "Natural Minor", " NATURAL_MINOR "];
const DEGREE: i64 = 9;
const STEP: usize = 0;

/// A set whose song plays in a scale of the type, with a pattern holding a note past the scale's top.
fn set_in_scale(kind: &str) -> Option<Setlist> {
    let mut set = one_song_set()?;
    let scale = NamedScale::of(ROOT, kind).ok()?;
    set.add_item(SetSectionWords::SCALES, SCALE, Item::Scale(scale)).ok()?;
    let song = set.song_mut(SONG)?;
    song.set(&song::SCALE, Some(SCALE.to_string())).ok()?;
    add_pattern(&mut set, RIFF)?;
    let rows = StepRows::write(PatternRowWords::DEGREE, Some(Data::whole(DEGREE)));
    let target = Target::Step(StepWrite { name: RIFF.to_string(), step: STEP, rows });
    apply(&mut set, &WRITE_STEP, target, Vec::new()).ok()?;
    Some(set)
}

/// The scale's cells in the Scales list, its type's own spelling aside, then the name of the note.
fn shown(set: &Setlist) -> Option<(Vec<String>, Vec<String>)> {
    let scope = ReadScope::new(set, &GLOBAL, SONG)?;
    let ListRows::Every(rows) = SCALES.rows else { return None };
    let listed = rows(scope).into_iter().find(|row| row.name == SCALE)?;
    let note = NoteRef {
        pattern: RIFF.to_string(),
        position: NotePosition::Step(STEP),
        opened_from: OpenedFrom::Elsewhere,
    };
    let names = note.chord(scope)?.note_names();
    let counts =
        listed.cells.into_iter().skip_while(|cell| Rational::parse_whole::<usize>(cell).is_err());
    Some((counts.collect(), names))
}

#[test]
fn a_scale_type_in_any_spelling_a_file_may_write_is_the_same_scale() {
    let written = shown(&set_in_scale(WRITTEN).expect("a set")).expect("the scale and the note");
    for spelling in SPELLINGS {
        let set = set_in_scale(spelling).expect("the spelling is taken");
        assert_eq!(shown(&set).as_ref(), Some(&written), "{spelling:?}");
    }
}
