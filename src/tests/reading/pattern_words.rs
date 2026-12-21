// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's Words in the set's file: every line, a blank one and ones that read as numbers or words of the file
//! among them, reads back as it was typed.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::PatternRef;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::pattern::WORDS;
use llamatron_model::objects::setlist::pattern_groups::BlankPattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;

const SONG: &str = "a song";
const PATTERN: &str = "a count";
const STEPS: i64 = 8;
/// Lines that would read back as other values unquoted: numbers, a word of the file, a blank line, sounds in slashes.
const TYPED: &str = "3\n2\n1\n\ntrue\n/h EH l OW/\ngo, now: \"go\"";

/// A set of one song and one pattern whose Words were typed.
fn words_typed(typed: &str) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_starting_song(SONG).expect("a song");
    let blank = BlankPattern { name: PATTERN, steps: STEPS, group: None, kind: TrackType::Normal };
    set.add_blank_pattern(&blank).expect("a pattern");
    let rows = PatternRef { name: PATTERN.to_string() };
    let mut scope =
        EditScope { setlist: &mut set, global: &mut GlobalSettings::new(), song: SONG.to_string() };
    rows.edit(&mut scope, WORDS.id(), FieldEdit::Type(typed)).expect("the words are typed");
    set
}

/// The set as its saved file reads back.
fn saved_and_read(set: &Setlist) -> Setlist {
    let written = dump_file_layout(&as_file_layout(&set.to_data()));
    Setlist::read_text(&written).expect("a saved set reads")
}

#[test]
fn a_patterns_words_read_back_from_its_file_line_for_line() {
    let set = words_typed(TYPED);
    let read = saved_and_read(&set);
    let lines: Vec<String> = TYPED.lines().map(str::to_string).collect();
    assert_eq!(read.pattern(PATTERN).map(|pattern| pattern.get(&WORDS)), Some(lines));
}

#[test]
fn a_pattern_with_no_words_reads_back_with_none() {
    let set = words_typed("");
    let read = saved_and_read(&set);
    assert_eq!(read.pattern(PATTERN).map(|pattern| pattern.get(&WORDS)), Some(Vec::new()));
}
