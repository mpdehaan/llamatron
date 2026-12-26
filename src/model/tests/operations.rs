// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The model's operations asked and applied as a front end runs them: the prompt each asks of its target, the outcome
//! of its answer, and what each refuses.

use std::sync::LazyLock;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::addresses::listed_generators::LIST_GENERATOR;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::addresses::{GeneratorOwner, SceneRef};
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, ProgramRequest};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::file::exports::{ExportOffer, EXPORT};
use llamatron_model::file::set_file::{SetFile, NEW_SET, OPEN, QUIT, SAVE};
use llamatron_model::objects::generators::arp::{self, ArpOrder};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::new_generator::ADD_GENERATOR;
use llamatron_model::objects::generators::registry::{
    kinds_by_label, listed_generator, GeneratorEntry, GENERATOR_REGISTRY,
};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::previews::{preview_key, OPEN_PREVIEW};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{ASK_ENTRY_SIZE, ENTRY_SIZE};
use llamatron_model::objects::setlist::new_song::NEW_SONG;
use llamatron_model::objects::setlist::pattern_groups::{
    ADD_GROUP, ADD_PATTERN, DELETE_GROUP, PUT_IN_GROUP, RENAME_GROUP,
};
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::pages::lists::ListRowId;
use llamatron_strings::named;
use llamatron_strings::text::errors::ERR_NAME_RESERVED;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::MSG_SAVE_THEN_QUIT_BUTTON;
use llamatron_strings::text::window::MSG_WINDOW_UNGROUPED;

use crate::list_operations::add_track;

pub(crate) const SONG: &str = "a song";
/// The global settings every test's scope reads, as they start.
pub(crate) static GLOBAL: LazyLock<GlobalSettings> = LazyLock::new(GlobalSettings::new);
const SECOND_SONG: &str = "a second song";
pub(crate) const RIFF: &str = "main riff";
pub(crate) const SECOND_RIFF: &str = "low riff";
const BEATS: &str = "the beats";
const BASS_LINES: &str = "bass lines";
const DRUM_LINES: &str = "drum lines";
const SEED: i128 = 7;
/// The names Add gives the first and second generators of the arpeggiator's kind, from its label.
const FIRST_ARP: &str = "arpeggiator-1";
const SECOND_ARP: &str = "arpeggiator-2";
/// Two kinds of export a program might offer, each key unlike its label.
const OFFERS: [ExportOffer; 2] = [
    ExportOffer { label: "First kind", key: "Key 1" },
    ExportOffer { label: "Second kind", key: "Key 2" },
];

/// A set of one song with its main track and first scene, as New song adds one.
pub(crate) fn one_song_set() -> Option<Setlist> {
    let mut set = Setlist::empty().ok()?;
    set.add_starting_song(SONG).ok()?;
    Some(set)
}

/// The dialog an operation asks first of a target in a set, on its song; none where it asks nothing or the set has no
/// such song.
pub(crate) fn first_prompt(
    set: &Setlist,
    operation: &Operation,
    target: Target,
) -> Result<Option<Dialog>, Refused> {
    let Some(scope) = ReadScope::new(set, &GLOBAL, SONG) else { return Ok(None) };
    operation.dialog(scope, &Request::new(target))
}

/// An operation applied to a set with its answers, on its song.
pub(crate) fn apply(
    set: &mut Setlist,
    operation: &Operation,
    target: Target,
    answers: Vec<Answer>,
) -> Result<Outcome, Refused> {
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    let mut random = MersenneTwister::new(Seed::Whole(SEED));
    let request = Request { target, answers };
    operation.apply(&mut scope, &request, &mut random)
}

#[test]
fn add_generator_offers_every_kind_by_its_label_in_the_order_of_the_alphabet() {
    let set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &ADD_GENERATOR, Target::Song).expect("not refused");
    let Some(DialogInput::Choice(choice)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("Add generator asks for a kind");
    };
    let labels: Vec<String> = choice.rows.iter().map(|row| row.cells.concat()).collect();
    let expected: Vec<&str> = kinds_by_label().iter().map(|kind| kind.label).collect();
    assert_eq!(labels, expected);
    assert_eq!(choice.chosen, None, "no kind is marked chosen");
}

#[test]
fn add_generator_adds_one_of_the_kind_chosen_named_from_it_and_opens_its_row() {
    let mut set = one_song_set().expect("a set of one song");
    for kind in GENERATOR_REGISTRY {
        let answers = vec![Answer::Word(kind.name)];
        let outcome =
            apply(&mut set, &ADD_GENERATOR, Target::Song, answers).expect("a generator added");
        let Some(FocusAfter::NewRow(name)) = outcome.focus_after else {
            panic!("{} opens the new generator's row", kind.name);
        };
        assert!(set.item(kind.section, &name).is_some(), "{} is added as {name}", kind.name);
    }
}

#[test]
fn a_second_generator_of_a_kind_takes_the_next_free_name_and_a_new_arp_plays_up() {
    let mut set = one_song_set().expect("a set of one song");
    let answers = || vec![Answer::Word(generators::ARP)];
    apply(&mut set, &ADD_GENERATOR, Target::Song, answers()).expect("the first added");
    let outcome =
        apply(&mut set, &ADD_GENERATOR, Target::Song, answers()).expect("the second added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::NewRow(SECOND_ARP.to_string())));
    let Some(Item::Generator(added)) = set.item(generators::ARPS, FIRST_ARP) else {
        panic!("the first arp is added");
    };
    assert_eq!(added.get(&arp::ORDER), ArpOrder::Up);
    assert_eq!(added.own(&arp::ORDER), None, "Up is the default, which the file leaves out");
}

#[test]
fn a_generator_whose_name_its_kind_holds_is_refused() {
    let mut set = one_song_set().expect("a set of one song");
    let kind = GeneratorEntry::of_section(generators::ARPS).expect("the arp's kind");
    set.add_generator(kind, FIRST_ARP).expect("the first arp");
    assert!(set.add_generator(kind, FIRST_ARP).is_err());
    assert!(set.add_generator(kind, &FIRST_ARP.to_uppercase()).is_err());
}

#[test]
fn export_offers_each_kind_by_its_label_and_asks_the_program_for_the_one_chosen() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &EXPORT, Target::Exports(OFFERS.to_vec())).expect("not refused");
    let Some(DialogInput::Choice(choice)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("Export asks for a kind");
    };
    let labels: Vec<String> = choice.rows.iter().map(|row| row.cells.concat()).collect();
    assert_eq!(labels, OFFERS.map(|offer| offer.label));
    let chosen = vec![choice.rows[1].answer.clone()];
    let outcome =
        apply(&mut set, &EXPORT, Target::Exports(OFFERS.to_vec()), chosen).expect("a kind chosen");
    assert_eq!(outcome.request, Some(ProgramRequest::Export(OFFERS[1].key)));
}

#[test]
fn export_asks_nothing_of_a_target_that_is_not_the_kinds_offered() {
    let set = one_song_set().expect("a set of one song");
    assert_eq!(first_prompt(&set, &EXPORT, Target::Song), Ok(None));
}

#[test]
fn new_song_asks_a_name_new_to_the_set_and_adds_the_song_named_turning_to_arrange() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &NEW_SONG, Target::Song).expect("not refused");
    let Some(DialogInput::TextInput(text_box)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("New song asks a name")
    };
    assert!(!set.song_names().contains(&text_box.first_text.as_str()), "the first name is new");
    let typed = vec![Answer::Text(SECOND_SONG.to_string())];
    let outcome = apply(&mut set, &NEW_SONG, Target::Song, typed).expect("the song added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::Arrange));
    assert!(set.song_names().contains(&SECOND_SONG));
}

#[test]
fn new_song_refuses_an_empty_name_and_one_a_song_has() {
    let mut set = one_song_set().expect("a set of one song");
    for refused in [String::new(), SONG.to_string(), SONG.to_uppercase()] {
        let typed = vec![Answer::Text(refused.clone())];
        assert!(apply(&mut set, &NEW_SONG, Target::Song, typed).is_err(), "({refused}) is refused");
    }
    assert_eq!(set.song_names(), [SONG]);
}

#[test]
fn add_pattern_adds_a_pattern_of_the_name_typed_and_refuses_one_a_pattern_has() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &ADD_PATTERN, Target::Song).expect("not refused");
    let input = asked.as_ref().and_then(Dialog::input);
    assert!(matches!(input, Some(DialogInput::TextInput(_))), "Add asks the new pattern's name");
    let typed = || vec![Answer::Text(RIFF.to_string())];
    let outcome = apply(&mut set, &ADD_PATTERN, Target::Song, typed()).expect("a pattern added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::NewRow(RIFF.to_string())));
    assert!(set.pattern(RIFF).is_some());
    assert!(apply(&mut set, &ADD_PATTERN, Target::Song, typed()).is_err());
}

/// A set of one song and two patterns, each put in a group of its own that Add Group made.
fn two_grouped_patterns() -> Option<Setlist> {
    let mut set = one_song_set()?;
    for (pattern, group) in [(RIFF, BEATS), (SECOND_RIFF, BASS_LINES)] {
        apply(&mut set, &ADD_PATTERN, Target::Song, vec![Answer::Text(pattern.to_string())])
            .ok()?;
        apply(&mut set, &ADD_GROUP, Target::Song, vec![Answer::Text(group.to_string())]).ok()?;
        let joining = vec![Answer::Name(group.to_string())];
        apply(&mut set, &PUT_IN_GROUP, listed_pattern(pattern), joining).ok()?;
    }
    Some(set)
}

/// A pattern a list shows, by its name, the song stopped.
pub(crate) fn listed_pattern(name: &str) -> Target {
    let item = ListedItem::Named { section: SetSectionWords::PATTERNS, name: name.to_string() };
    Target::Listed { item, is_playing: false }
}

/// Add Group asks the new group's name and makes the group empty, every pattern left in its own, the list's cursor
/// then on the group's heading.
#[test]
fn add_group_makes_an_empty_group_and_puts_the_cursor_on_its_heading() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let asked = first_prompt(&set, &ADD_GROUP, Target::Song).expect("not refused");
    let input = asked.as_ref().and_then(Dialog::input);
    assert!(matches!(input, Some(DialogInput::TextInput(_))), "Add Group asks the group's name");
    let patterns = |set: &Setlist| [set.patterns_in(Some(BEATS)), set.patterns_in(None)];
    let before = patterns(&set);
    let typed = vec![Answer::Text(DRUM_LINES.to_string())];
    let outcome = apply(&mut set, &ADD_GROUP, Target::Song, typed).expect("the group added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::GroupHeading(DRUM_LINES.to_string())));
    assert_eq!(set.pattern_groups(), [BASS_LINES, DRUM_LINES, BEATS]);
    assert!(set.patterns_in(Some(DRUM_LINES)).is_empty(), "the new group is empty");
    assert_eq!(patterns(&set), before, "every pattern stays where it was");
}

/// Add Group refuses a name another group has, in any capitals, and the reserved name of the patterns in no group,
/// adding nothing.
#[test]
fn add_group_refuses_a_groups_name_and_the_reserved_name() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let groups = set.pattern_groups();
    for name in [BASS_LINES.to_uppercase(), MSG_WINDOW_UNGROUPED.to_uppercase()] {
        let typed = vec![Answer::Text(name.clone())];
        assert!(apply(&mut set, &ADD_GROUP, Target::Song, typed).is_err(), "{name} refused");
        assert_eq!(set.pattern_groups(), groups);
    }
    let reserved = vec![Answer::Text(MSG_WINDOW_UNGROUPED.to_string())];
    let refused = apply(&mut set, &ADD_GROUP, Target::Song, reserved).err();
    let said = named(ERR_NAME_RESERVED, &[(fill::NAME, MSG_WINDOW_UNGROUPED.into())]);
    assert_eq!(refused, Some(Refused::said(said)), "in the user's words (3403 A)");
}

/// Rename group refuses the reserved name of the patterns in no group too.
#[test]
fn rename_group_refuses_the_reserved_name() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let reserved = vec![Answer::Text(MSG_WINDOW_UNGROUPED.to_string())];
    let beats = Target::Group(BEATS.to_string());
    assert!(apply(&mut set, &RENAME_GROUP, beats, reserved).is_err());
    assert_eq!(set.pattern_groups(), [BASS_LINES, BEATS]);
}

/// An empty group renamed keeps no pattern and takes its new name; deleted, it is gone.
#[test]
fn an_empty_group_is_renamed_and_deleted() {
    let mut set = one_song_set().expect("a set");
    apply(&mut set, &ADD_GROUP, Target::Song, vec![Answer::Text(BEATS.to_string())])
        .expect("the group added");
    let renamed = vec![Answer::Text(DRUM_LINES.to_string())];
    apply(&mut set, &RENAME_GROUP, Target::Group(BEATS.to_string()), renamed)
        .expect("the group renamed");
    assert_eq!(set.pattern_groups(), [DRUM_LINES]);
    apply(&mut set, &DELETE_GROUP, Target::Group(DRUM_LINES.to_string()), vec![Answer::Yes])
        .expect("the group deleted");
    assert!(set.pattern_groups().is_empty());
}

#[test]
fn rename_group_renames_it_and_refuses_another_groups_name() {
    let mut set = two_grouped_patterns().expect("two grouped patterns");
    let beats = || Target::Group(BEATS.to_string());
    let taken = vec![Answer::Text(BASS_LINES.to_string())];
    assert!(apply(&mut set, &RENAME_GROUP, beats(), taken).is_err());
    let renamed = vec![Answer::Text(DRUM_LINES.to_string())];
    let outcome = apply(&mut set, &RENAME_GROUP, beats(), renamed).expect("the group renamed");
    let heading = FocusAfter::GroupHeading(DRUM_LINES.to_string());
    assert_eq!(outcome.focus_after, Some(heading));
    assert_eq!(set.pattern_groups(), [BASS_LINES, DRUM_LINES]);
}

/// The set's file as the program holds it with nothing unsaved and no file yet.
fn saved_set() -> Target {
    Target::File(SetFile::default())
}

/// The set's file as the program holds it with unsaved changes and no file yet.
fn unsaved_set() -> Target {
    Target::File(SetFile { is_dirty: true, ..SetFile::default() })
}

/// The set's file as the program holds it while the song wizard's notes are open.
fn drafting_set() -> Target {
    Target::File(SetFile { is_drafting: true, ..SetFile::default() })
}

#[test]
fn save_and_new_are_refused_while_the_song_wizards_notes_are_open() {
    let set = one_song_set().expect("a set of one song");
    for operation in [&SAVE, &NEW_SET] {
        let asked = first_prompt(&set, operation, drafting_set());
        assert!(asked.is_err(), "{:?} is refused", operation.title);
    }
}

#[test]
fn save_of_a_set_with_no_file_asks_the_program_where_it_goes() {
    let mut set = one_song_set().expect("a set of one song");
    assert_eq!(first_prompt(&set, &SAVE, unsaved_set()), Ok(None));
    let outcome = apply(&mut set, &SAVE, unsaved_set(), Vec::new()).expect("a save asked");
    assert_eq!(outcome.request, Some(ProgramRequest::ChooseSavePath));
}

#[test]
fn quit_with_unsaved_changes_chooses_between_quitting_and_saving_first() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &QUIT, unsaved_set()).expect("not refused");
    let Some(DialogInput::Choice(choice)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("Quit asks first")
    };
    let saving =
        choice.rows.iter().find(|row| row.answer == Answer::Word(MSG_SAVE_THEN_QUIT_BUTTON));
    let saving = vec![saving.expect("a row that saves first").answer.clone()];
    let outcome = apply(&mut set, &QUIT, unsaved_set(), saving).expect("a quit asked");
    assert_eq!(outcome.request, Some(ProgramRequest::SaveThenQuit));
}

#[test]
fn quit_and_open_with_nothing_unsaved_ask_nothing() {
    let set = one_song_set().expect("a set of one song");
    for operation in [&QUIT, &OPEN] {
        let asked = first_prompt(&set, operation, saved_set());
        assert_eq!(asked, Ok(None), "{:?} asks nothing", operation.title);
    }
    let asked = first_prompt(&set, &OPEN, unsaved_set()).expect("not refused");
    let is_question = asked.is_some_and(|dialog| dialog.input().is_none());
    assert!(is_question, "Open asks over unsaved changes");
}

/// The song's first scene, as the holder of the generators its More Generators tab lists.
fn first_scene() -> Target {
    Target::Generators(GeneratorOwner::Scene(SceneRef { index: 0 }))
}

/// Whether the song's first scene has a generator to list.
fn has_one_to_list(set: &Setlist) -> bool {
    match (first_scene(), ReadScope::new(set, &GLOBAL, SONG)) {
        (Target::Generators(holder), Some(scope)) => holder.has_offered(scope),
        _ => false,
    }
}

#[test]
fn a_scene_has_a_generator_to_list_only_where_the_set_has_one() {
    let mut set = one_song_set().expect("a set of one song");
    assert!(!has_one_to_list(&set), "the set has no generators");
    let arp = vec![Answer::Word(generators::ARP)];
    apply(&mut set, &ADD_GENERATOR, Target::Song, arp).expect("an arp added");
    assert!(has_one_to_list(&set), "the set has an arp");
}

#[test]
fn listing_a_generator_offers_each_by_its_kind_and_name_and_lists_the_one_chosen() {
    let mut set = one_song_set().expect("a set of one song");
    let arp = vec![Answer::Word(generators::ARP)];
    apply(&mut set, &ADD_GENERATOR, Target::Song, arp).expect("an arp added");
    let shown = listed_generator(&set, FIRST_ARP);
    let asked = first_prompt(&set, &LIST_GENERATOR, first_scene()).expect("not refused");
    let Some(DialogInput::Choice(choice)) = asked.as_ref().and_then(Dialog::input) else {
        panic!("Add asks for a generator")
    };
    let row = choice.rows.iter().find(|row| row.cells.concat() == shown);
    let chosen = vec![row.expect("the arp is offered").answer.clone()];
    let outcome = apply(&mut set, &LIST_GENERATOR, first_scene(), chosen).expect("the arp listed");
    assert_eq!(outcome.focus_after, Some(FocusAfter::PageRow(ListRowId::new(&shown))));
    let Target::Generators(holder) = first_scene() else { panic!("a scene holds generators") };
    let scope = ReadScope::new(&set, &GLOBAL, SONG).expect("the song");
    assert_eq!(holder.listed(scope), [FIRST_ARP]);
}

/// A set of one song and one pattern, and the pattern as its page stands, the cursor on its first step.
fn one_pattern() -> Option<(Setlist, Target)> {
    let mut set = one_song_set()?;
    apply(&mut set, &ADD_PATTERN, Target::Song, vec![Answer::Text(RIFF.to_string())]).ok()?;
    let first_step = 0;
    let pattern = WholePattern::new(ReadScope::new(&set, &GLOBAL, SONG)?, RIFF, first_step)?;
    Some((set, Target::Pattern(pattern)))
}

#[test]
fn entry_size_is_asked_as_its_field_and_stores_the_choice_or_gives_it_back_to_the_song() {
    let (mut set, target) = one_pattern().expect("a pattern");
    let asked = first_prompt(&set, &ASK_ENTRY_SIZE, target.clone()).expect("not refused");
    let input = asked.as_ref().and_then(Dialog::input);
    let is_entry_size = |asked: &SettingId| *asked == ENTRY_SIZE.id();
    assert!(matches!(input, Some(DialogInput::Field { setting, .. }) if is_entry_size(setting)));
    assert!(asked.is_some_and(|dialog| !dialog.title.is_empty()), "titled as its field");
    let size = ENTRY_SIZE.kind().lengths().into_iter().next().expect("an entry size");
    let chosen = vec![Answer::Choice(Some(size.to_string()))];
    apply(&mut set, &ASK_ENTRY_SIZE, target.clone(), chosen).expect("the size stored");
    let own = |set: &Setlist| set.pattern(RIFF).and_then(|pattern| pattern.own(&ENTRY_SIZE));
    assert_eq!(own(&set), Some(size));
    let song_s = vec![Answer::Choice(None)];
    apply(&mut set, &ASK_ENTRY_SIZE, target, song_s).expect("the song's taken");
    assert_eq!(own(&set), None);
}

/// Preview pattern on each kind of track: the instrument given a starting preview pattern of its track's kind, a drum's
/// on a drum track and a kit's on a kit track, its page opened; opened again, the preview stays as it is.
#[test]
fn preview_pattern_makes_a_preview_of_the_tracks_kind_once_and_opens_it() {
    let mut set = one_song_set().expect("a set of one song");
    for kind in [TrackType::Normal, TrackType::Drum, TrackType::Kit] {
        let track = add_track(&mut set, kind).expect("a track added");
        let key = InstrumentOwner { song: SONG, track }.key();
        let target = || Target::Instrument(key.clone());
        let outcome = apply(&mut set, &OPEN_PREVIEW, target(), Vec::new()).expect("not refused");
        let preview = preview_key(&key);
        assert_eq!(outcome.focus_after, Some(FocusAfter::Pattern(preview.clone())), "{kind:?}");
        let made = set.pattern(&preview).cloned().expect("a preview pattern made");
        assert_eq!(made.get(&TRACK_TYPE), kind, "of the track's kind");
        apply(&mut set, &OPEN_PREVIEW, target(), Vec::new()).expect("opened again");
        assert_eq!(set.pattern(&preview), Some(&made), "{kind:?}: opened again, it stays");
    }
}

/// The answer of a text a person types.
fn typed_answer(text: &str) -> Answer {
    Answer::Text(String::from(text))
}

#[test]
fn entry_size_typed_that_is_no_length_is_refused() {
    let (mut set, target) = one_pattern().expect("a pattern");
    let typed = vec![typed_answer("3 bananas")];
    assert!(apply(&mut set, &ASK_ENTRY_SIZE, target, typed).is_err());
}
