// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Band tab as a person uses it: the players listed, each player's panel beside them, a row's trait
//! chosen and then one of its rhythms, a choice given back or undone, a level that follows another, the rows' headings,
//! the line that says which sections play a level, and the song Apply makes from what was chosen.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, HARD_ROCK, JUMP_BLUES};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_song_writing::band::RhythmPlayer;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::trait_choice::{RHYTHM, TRAIT};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::testing::{given_rhythms, GivenRhythm, MadeFrom};
use llamatron_song_writing::traits::rhythm::Rhythm;
use llamatron_song_writing::traits::row_levels::{RowLevel, DRUMMER_ROWS, PLAYER_ROWS};
use llamatron_song_writing::traits::{guitar, horns, kick};
use llamatron_strings::song_wizard::MSG_WIZARD_GUITAR_TRACK;
use llamatron_strings::synths::MSG_PLAYS_LABEL;
use llamatron_strings::text::traits;
use llamatron_strings::{labels, named, text::fill};

use crate::description::details::{
    UiColumnFrame, UiDetailsDescription, UiFieldControl, UiFieldDescription,
};
use crate::testing::constants::{REDO_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::song_wizard::{
    apply, assert_applies, open_picker, set_of_songs, setlist, show_tab, value, wizard_at,
};

/// The seed of the songs these tests make, that of a set's first song.
const SEED: i64 = 1;
/// The place of arena rock's guitar in its band.
const GUITAR_PLACE: usize = 0;
/// The names of arena rock's players and of the drums as the list shows them.
pub(super) const GUITAR: &str = "GUITAR";
const VOICES: &str = "VOICES";
const DRUMS: &str = "DRUMS";
/// The kick's row at the strong level.
const STRONG_KICK: &str = labels::MSG_WIZARD_STRONG_KICK_LABEL;
/// An Energy only a song's peak reaches, as a person types it.
const PEAK_ENERGY: i64 = 10;
/// What is between a value from above and the name of what gives it.
const FROM_ABOVE: &str = "(from ";
/// What is between the two values of a line.
const BETWEEN_VALUES: &str = "  ";

/// The wizard open on arena rock at the first song's seed, its Band tab shown by the key.
fn band_tab() -> UiDescriptionReader {
    let mut reader = wizard_at(SEED, &set_of_songs(1));
    while reader.chosen_tab() != Some(labels::MSG_WIZARD_BAND_TAB) {
        let before = reader.chosen_tab().map(str::to_string);
        reader.press(Key::Tab);
        assert_ne!(reader.chosen_tab().map(str::to_string), before, "Tab shows the next tab");
    }
    reader
}

/// The cursor on a row of the panel of a player chosen in the list.
pub(super) fn go_to(reader: &mut UiDescriptionReader, player: &str, label: &str) {
    assert!(reader.click_tab_item(player), "the list names {player}");
    reader.press(Key::Right);
    assert!(reader.move_to(label), "{player}'s panel shows {label}");
}

/// A trait chosen in a row of a player's panel, by keys and a click on its name in the list.
fn choose_trait(reader: &mut UiDescriptionReader, player: &str, label: &str, name: &str) {
    go_to(reader, player, label);
    reader.press(Key::Enter);
    assert!(reader.click_subwindow_row(name), "{label} offers {name}");
}

/// The list of rhythms of a row of a player's panel, opened by Right and ENTER.
fn open_rhythms(reader: &mut UiDescriptionReader, player: &str, label: &str) {
    go_to(reader, player, label);
    reader.press(Key::Right);
    reader.press(Key::Enter);
}

/// What a row's line reads.
fn line(reader: &UiDescriptionReader, label: &str) -> String {
    reader.line(label).unwrap_or_else(|| panic!("the page shows {label}"))
}

/// The choices of a song of arena rock at the tests' seed.
fn arena_rock_choices() -> WizardChoices {
    WizardChoices::new(style(ARENA_ROCK), SEED)
}

fn style(name: &str) -> &'static Subgenre {
    SUBGENRES.iter().find(|each| each.name == name).expect("the wizard writes the style")
}

/// The place of a row in its table, by its label.
fn row_place(rows: &[RowLevel], label: &str) -> usize {
    rows.iter().position(|row| row.label == label).expect("the table has the row")
}

/// The rows of a player's panel or of the drummer's.
fn rows_of(playing: RhythmPlayer) -> &'static [RowLevel] {
    match playing {
        RhythmPlayer::Member(_) => &PLAYER_ROWS,
        RhythmPlayer::Drummer => &DRUMMER_ROWS,
    }
}

/// A row set in the choices to a rhythm, as a person sets both of its cells, or its trait alone.
fn set_rhythm(choices: &mut WizardChoices, playing: RhythmPlayer, label: &str, to: &Rhythm) {
    let row = row_place(rows_of(playing), label);
    let rows = choices.traits_mut(playing).expect("the band has the player");
    let choice = rows.at_mut(row);
    choice.set(&TRAIT, Some(to.of.key.to_string())).expect("a trait of the row");
    if to.of.has_several_rhythms() {
        choice.set(&RHYTHM, Some(to.key.to_string())).expect("a rhythm of the trait");
    }
}

/// Which rhythms the song Apply adds does not play in the sections at their levels, though it has such sections.
fn rhythms_missing(set: &Setlist, choices: &WizardChoices, given: &[GivenRhythm]) -> Vec<String> {
    let song = set.song_names().last().and_then(|name| set.song(name));
    let chart = Chart::write(choices);
    let made = MadeFrom { chart: &chart, set, song: song.expect("the applied song") };
    let missing = given.iter().filter(|each| made.reaches(each) && !made.plays(each));
    missing.map(|each| format!("{}, {:?}", each.rhythm.key, each.level)).collect()
}

/// Holds that the song Apply adds plays a rhythm in every section at the level of a row, which it has.
fn assert_played(set: &Setlist, choices: &WizardChoices, given: &GivenRhythm) {
    assert_eq!(rhythms_missing(set, choices, std::slice::from_ref(given)), Vec::<String>::new());
}

/// A rhythm at the level of a row of a player, to look for in a made song.
fn rhythm_at(playing: RhythmPlayer, label: &str, rhythm: &'static Rhythm) -> GivenRhythm {
    let rows = rows_of(playing);
    let level = rows[row_place(rows, label)].level;
    let row = rhythm.of.row().expect("a trait of a row");
    GivenRhythm { playing, row, level, rhythm }
}

#[test]
fn the_band_tab_lists_the_players_and_shows_the_chosen_ones_rows_beside_them() {
    let mut reader = band_tab();
    let band = labels::MSG_WIZARD_BAND_HEADING;
    assert_eq!(reader.tab_items(), [band, GUITAR, "ORGAN", "LEAD", VOICES, "BASS", DRUMS]);
    assert!(reader.click_tab_item(GUITAR));
    assert_eq!(
        value(&reader, labels::MSG_WIZARD_ROLE_LABEL),
        labels::MSG_WIZARD_PLAYER_ROLE_CHORDS
    );
    let part = line(&reader, labels::MSG_WIZARD_PART_LABEL);
    assert_eq!(part, traits::MSG_TRAIT_PALM_MUTES);
    let peak = line(&reader, labels::MSG_WIZARD_PEAK_PART_LABEL);
    let sustained = [traits::MSG_TRAIT_SUSTAINED_CHORDS, traits::MSG_RHYTHM_3_3_2];
    assert_eq!(peak, sustained.join(BETWEEN_VALUES));
    let voicing = line(&reader, labels::MSG_WIZARD_VOICING_LABEL);
    assert_eq!(voicing, traits::MSG_TRAIT_POWER_CHORDS);

    while reader.cursor_name().as_deref() != Some(DRUMS) {
        let before = reader.cursor();
        reader.press(Key::Down);
        assert_ne!(reader.cursor(), before, "Down reaches the drums");
        let cursor = reader.cursor_name().expect("the cursor's player");
        assert_eq!(reader.details().and_then(panel_heading), Some(cursor), "shown without ENTER");
    }
    let of_drums = [
        (labels::MSG_WIZARD_KICK_LABEL, [traits::MSG_TRAIT_PUSHED, "1, 3, 3&"]),
        (labels::MSG_WIZARD_SNARE_LABEL, [traits::MSG_TRAIT_BACKBEAT, "2, 4"]),
        (labels::MSG_WIZARD_CYMBALS_LABEL, [traits::MSG_TRAIT_EIGHTH_NOTE_HI_HAT, "eighths"]),
    ];
    for (label, words) in of_drums {
        assert_eq!(line(&reader, label), words.join(BETWEEN_VALUES));
    }
    let role = value(&reader, labels::MSG_WIZARD_ROLE_LABEL);
    assert_eq!(role, labels::MSG_WIZARD_DRUMS_NODE);
}

/// The line of the band as a whole, on its own item's panel.
fn band_line(reader: &mut UiDescriptionReader) -> String {
    assert!(reader.click_tab_item(labels::MSG_WIZARD_BAND_HEADING));
    let columns = reader.details().into_iter().flat_map(|page| &page.groups);
    let mut columns = columns.flat_map(|group| &group.columns);
    let heading = Some(labels::MSG_WIZARD_BAND_HEADING);
    let panel = columns.find(|column| column.heading.as_deref() == heading).expect("its panel");
    panel.fields.first().expect("its line").value_text.clone()
}

#[test]
fn the_bands_own_row_counts_its_players_and_names_what_they_play_the_drums_last() {
    let mut reader = band_tab();
    let whole = "6 players: chords, texture, lead fills, backing harmony, bass, drums";
    assert_eq!(band_line(&mut reader), whole);
    go_to(&mut reader, "BASS", MSG_PLAYS_LABEL);
    reader.press(Key::Space);
    let without_bass = "5 players: chords, texture, lead fills, backing harmony, drums";
    assert_eq!(band_line(&mut reader), without_bass);
    reader.press(UNDO_KEY);
    assert_eq!(band_line(&mut reader), whole);
}

#[test]
fn a_level_starts_at_the_energy_typed_for_it_until_bksp_gives_it_back() {
    let mut reader = band_tab();
    let starts = labels::MSG_WIZARD_STRONG_START_LABEL;
    let strong = labels::MSG_WIZARD_STRONG_PART_LABEL;
    go_to(&mut reader, GUITAR, starts);
    let seen = |reader: &UiDescriptionReader| {
        (line(reader, starts), reader.remark(strong).map(str::to_string))
    };
    let (own, played) = seen(&reader);
    let peak = PEAK_ENERGY.to_string();
    assert_ne!(own, peak);
    reader.press(Key::Enter);
    assert!(reader.type_in_box(&peak));
    reader.press(Key::Enter);
    let raised = seen(&reader);
    assert_eq!(raised.0, peak);
    assert_ne!(raised.1, played, "other sections play the strong part");
    reader.press(Key::Backspace);
    assert_eq!(seen(&reader), (own, played));
    reader.press(UNDO_KEY);
    assert_eq!(seen(&reader), raised);
}

/// The heading over the chosen item's rows, beside the list.
fn panel_heading(details: &UiDetailsDescription) -> Option<String> {
    let columns = details.groups.iter().flat_map(|group| &group.columns);
    let mut panels = columns.filter(|column| column.frame != UiColumnFrame::Items);
    panels.find_map(|column| column.heading.clone())
}

#[test]
fn a_trait_chosen_for_the_guitar_is_what_it_plays_in_every_verse() {
    let mut reader = band_tab();
    go_to(&mut reader, GUITAR, labels::MSG_WIZARD_PART_LABEL);
    reader.press(Key::Enter);
    let own = Some(traits::MSG_TRAIT_PALM_MUTES);
    assert_eq!(reader.list_cursor().as_deref(), own, "the list opens on the subgenre's own");
    assert!(reader.click_subwindow_row(traits::MSG_TRAIT_BACKBEAT_CHOPS));
    let part = line(&reader, labels::MSG_WIZARD_PART_LABEL);
    assert_eq!(part, "backbeat chops  backbeat", "a person's choice names no source");

    let mut choices = arena_rock_choices();
    let playing = RhythmPlayer::Member(GUITAR_PLACE);
    let chops = guitar::BACKBEAT_CHOPS.rhythms().next().expect("a rhythm of the trait");
    assert_eq!(chops.stroke_marks(), "——!———!—");
    set_rhythm(&mut choices, playing, labels::MSG_WIZARD_PART_LABEL, chops);
    let set = applied(&mut reader);
    let given = rhythm_at(playing, labels::MSG_WIZARD_PART_LABEL, chops);
    assert_played(&set, &choices, &given);
}

/// The set with the song Apply adds.
fn applied(reader: &mut UiDescriptionReader) -> Setlist {
    apply(reader);
    setlist(reader)
}

#[test]
fn bksp_gives_a_row_back_to_the_subgenre_and_undo_takes_back_one_choice() {
    let mut reader = band_tab();
    let label = labels::MSG_WIZARD_PART_LABEL;
    go_to(&mut reader, GUITAR, label);
    let own = line(&reader, label);
    choose_trait(&mut reader, GUITAR, label, traits::MSG_TRAIT_BACKBEAT_CHOPS);
    let chosen = line(&reader, label);
    reader.press(Key::Backspace);
    assert_eq!(line(&reader, label), own);
    reader.press(UNDO_KEY);
    assert_eq!(line(&reader, label), chosen);
    reader.press(UNDO_KEY);
    assert_eq!(line(&reader, label), own);
    reader.press(REDO_KEY);
    assert_eq!(line(&reader, label), chosen);
}

#[test]
fn a_drums_rhythms_are_listed_by_their_beats_and_their_loudness_and_the_one_chosen_plays() {
    let mut reader = band_tab();
    let label = labels::MSG_WIZARD_KICK_LABEL;
    open_rhythms(&mut reader, DRUMS, label);
    let listed = reader.subwindow_cells();
    let own = ["1, 3, 3&", "all loud but 3&"].map(String::from).to_vec();
    assert!(listed.contains(&own), "the subgenre's own is among them: {listed:?}");
    assert_eq!(listed.len(), kick::PUSHED.rhythms().count(), "the rhythms of pushed alone");
    let alike = listed.iter().filter(|cells| cells[0] == "1, 2&, 3").count();
    assert!(alike > 1, "the loudness alone tells some apart: {listed:?}");
    let chosen = ["1, 2&, 3", "all loud but 2&"];
    assert!(reader.click_subwindow_cells(&chosen), "{listed:?}");
    assert_eq!(line(&reader, label), "pushed  1, 2&, 3");

    let mut choices = arena_rock_choices();
    let mut rhythms = kick::PUSHED.rhythms();
    let rhythm = rhythms.find(|each| [each.text(), each.loudness()] == chosen);
    let rhythm = rhythm.expect("the rhythm chosen");
    set_rhythm(&mut choices, RhythmPlayer::Drummer, label, rhythm);
    let set = applied(&mut reader);
    assert_played(&set, &choices, &rhythm_at(RhythmPlayer::Drummer, label, rhythm));
}

#[test]
fn a_trait_the_subgenre_does_not_mark_brings_a_rhythm_with_it_at_once() {
    let mut reader = band_tab();
    let label = labels::MSG_WIZARD_KICK_LABEL;
    choose_trait(&mut reader, DRUMS, label, traits::MSG_TRAIT_FEATHERED);
    assert_eq!(line(&reader, label), "feathered  beats");
    open_rhythms(&mut reader, DRUMS, label);
    assert!(reader.subwindow_rows().len() > 1, "the rhythm can be changed");
    assert_eq!(reader.list_cursor().as_deref(), Some(traits::MSG_COUNT_EVERY_BEAT));
    let cells = reader.subwindow_cells();
    assert!(
        cells.contains(
            &[traits::MSG_COUNT_EVERY_BEAT, "2 and 4 are soft"].map(String::from).to_vec()
        ),
        "{cells:?}"
    );
    reader.press(Key::Escape);

    let mut choices = arena_rock_choices();
    let mut rhythms = kick::FEATHERED.rhythms();
    let soft = rhythms.find(|each| each.loudness() == "2 and 4 are soft").expect("the rhythm");
    set_rhythm(&mut choices, RhythmPlayer::Drummer, label, soft);
    let set = applied(&mut reader);
    assert_played(&set, &choices, &rhythm_at(RhythmPlayer::Drummer, label, soft));
}

#[test]
fn a_trait_of_one_rhythm_leaves_its_second_cell_empty_and_shows_its_strokes_under_its_list() {
    let mut reader = band_tab();
    go_to(&mut reader, GUITAR, labels::MSG_WIZARD_PART_LABEL);
    assert_eq!(reader.second_field(labels::MSG_WIZARD_PART_LABEL), None);
    let before = reader.cursor();
    reader.press(Key::Right);
    assert_eq!(reader.cursor(), before, "nothing stands at the right to go to");
    reader.press(Key::Enter);
    let title = [(fill::LABEL, "Part".into()), (fill::NAME, MSG_WIZARD_GUITAR_TRACK.into())];
    assert_eq!(reader.list_title(), Some(named(labels::MSG_WIZARD_LIST_TITLE, &title).as_str()));
    let foot = reader.list_foot().expect("the trait's words at the foot");
    assert!(foot.starts_with("↓xxxxxxx"), "{foot}");
}

#[test]
fn a_guitars_rhythms_are_listed_by_name_with_the_strokes_of_the_one_under_the_cursor() {
    let mut reader = band_tab();
    open_rhythms(&mut reader, GUITAR, labels::MSG_WIZARD_STRONG_PART_LABEL);
    let names = ["all down", "alternating eighths", "folk strum", "four to the bar"];
    assert_eq!(reader.subwindow_rows(), names);
    for _ in &names {
        reader.press(Key::Up);
    }
    let mut strokes = vec![reader.list_foot().map(str::to_string)];
    for _ in 1..names.len() {
        reader.press(Key::Down);
        strokes.push(reader.list_foot().map(str::to_string));
    }
    let named = |name: &str| {
        let mut rhythms = guitar::STRUMMED_CHORDS.rhythms();
        rhythms.find(|each| each.text() == name).map(Rhythm::stroke_marks)
    };
    let expected = names.map(named);
    assert_eq!(strokes, expected);
    assert_eq!(strokes[0].as_deref(), Some("↓↓↓↓↓↓↓↓"));
}

#[test]
fn a_players_rows_are_all_shown_under_headings_that_the_cursor_passes_over() {
    let mut reader = band_tab();
    go_to(&mut reader, GUITAR, MSG_PLAYS_LABEL);
    let mut walked = Vec::new();
    while walked.last() != reader.cursor_name().as_ref() {
        walked.extend(reader.cursor_name());
        reader.press(Key::Down);
    }
    let levels = [
        labels::MSG_WIZARD_PART_LABEL,
        labels::MSG_WIZARD_QUIET_PART_LABEL,
        labels::MSG_WIZARD_STRONG_PART_LABEL,
        labels::MSG_WIZARD_PEAK_PART_LABEL,
        labels::MSG_WIZARD_VOICING_LABEL,
        labels::MSG_WIZARD_QUIET_VOICING_LABEL,
        labels::MSG_WIZARD_STRONG_VOICING_LABEL,
        labels::MSG_WIZARD_PEAK_VOICING_LABEL,
        labels::MSG_WIZARD_QUIET_START_LABEL,
        labels::MSG_WIZARD_MAIN_START_LABEL,
        labels::MSG_WIZARD_STRONG_START_LABEL,
        labels::MSG_WIZARD_PEAK_START_LABEL,
    ];
    assert_eq!(walked[walked.len() - levels.len()..], levels, "Down reaches every row in order");
    let headed = [
        (labels::MSG_WIZARD_PART_LABEL, labels::MSG_WIZARD_PART_LABEL),
        (labels::MSG_WIZARD_VOICING_LABEL, labels::MSG_WIZARD_VOICING_LABEL),
        (labels::MSG_WIZARD_QUIET_START_LABEL, labels::MSG_WIZARD_STARTS_HEADING),
    ];
    let heading = |label: &str| reader.field(label).and_then(|row| row.heading_above.clone());
    let headings: Vec<String> = levels.iter().filter_map(|label| heading(label)).collect();
    assert_eq!(headings, headed.map(|(_, shown)| shown));
    for (label, shown) in headed {
        assert_eq!(heading(label).as_deref(), Some(shown), "over the first row of its group");
    }
    let quiet = labels::MSG_WIZARD_QUIET_PART_LABEL;
    let words = [traits::MSG_TRAIT_SUSTAINED_CHORDS, traits::MSG_RHYTHM_WHOLE_NOTES];
    assert_eq!(line(&reader, quiet), words.join(BETWEEN_VALUES));
    assert_eq!(reader.remark(quiet), Some(labels::MSG_WIZARD_LEVEL_NOT_USED));
    reader.press(Key::Left);
    assert_eq!(reader.cursor_name().as_deref(), Some(GUITAR), "Left goes back to the list");
}

#[test]
fn a_level_follows_the_trait_chosen_for_another_until_it_is_set_by_hand() {
    let mut reader = band_tab();
    let (main, quiet) = (labels::MSG_WIZARD_PART_LABEL, labels::MSG_WIZARD_QUIET_PART_LABEL);
    go_to(&mut reader, GUITAR, quiet);
    let (own_main, own_quiet) = (line(&reader, main), line(&reader, quiet));
    choose_trait(&mut reader, GUITAR, main, traits::MSG_TRAIT_BLUES_RHYTHM);
    assert_eq!(line(&reader, quiet), "blues rhythm  (from Part)");
    choose_trait(&mut reader, GUITAR, quiet, traits::MSG_TRAIT_ARPEGGIOS);
    let by_hand = line(&reader, quiet);
    assert!(
        by_hand.starts_with(traits::MSG_TRAIT_ARPEGGIOS) && !by_hand.contains("(from"),
        "{by_hand}"
    );
    choose_trait(&mut reader, GUITAR, main, traits::MSG_TRAIT_OFFBEAT_CHOPS);
    assert_eq!(line(&reader, quiet), by_hand, "a level set by hand stays");
    go_to(&mut reader, GUITAR, quiet);
    reader.press(Key::Backspace);
    assert!(line(&reader, quiet).starts_with("offbeat chops"));
    assert!(line(&reader, quiet).ends_with("(from Part)"));
    go_to(&mut reader, GUITAR, main);
    reader.press(Key::Backspace);
    assert_eq!((line(&reader, main), line(&reader, quiet)), (own_main, own_quiet));
}

#[test]
fn a_level_where_the_subgenre_has_the_player_silent_does_not_follow() {
    let mut reader = band_tab();
    let strong = labels::MSG_WIZARD_STRONG_PART_LABEL;
    go_to(&mut reader, VOICES, strong);
    let silent = traits::MSG_TRAIT_SILENT;
    assert_eq!(line(&reader, strong), silent);
    let peak = labels::MSG_WIZARD_PEAK_PART_LABEL;
    choose_trait(&mut reader, VOICES, peak, traits::MSG_TRAIT_CALL_AND_RESPONSE);
    assert!(line(&reader, peak).starts_with(horns::CALL_AND_RESPONSE.label()));
    assert_eq!(line(&reader, strong), silent);
}

#[test]
fn a_rhythm_changed_alone_is_followed_by_no_other_level() {
    let mut reader = band_tab();
    let quiet = labels::MSG_WIZARD_QUIET_KICK_LABEL;
    go_to(&mut reader, DRUMS, quiet);
    let own = line(&reader, quiet);
    assert_eq!(own, [traits::MSG_TRAIT_BEATS_1_AND_3, "1, 3"].join(BETWEEN_VALUES));
    open_rhythms(&mut reader, DRUMS, labels::MSG_WIZARD_KICK_LABEL);
    assert!(reader.click_subwindow_cells(&["1, 2&, 3", "all loud but 2&"]));
    assert_eq!(line(&reader, quiet), own);
}

#[test]
fn another_subgenre_brings_its_own_traits_and_one_undo_brings_the_choices_back() {
    let mut reader = band_tab();
    let label = labels::MSG_WIZARD_KICK_LABEL;
    choose_trait(&mut reader, DRUMS, label, traits::MSG_TRAIT_FOUR_ON_THE_FLOOR);
    let chosen = line(&reader, label);
    show_tab(&mut reader, labels::MSG_WIZARD_GENRE_TAB);
    open_picker(&mut reader, labels::MSG_SUBGENRE_LABEL);
    assert!(reader.click_subwindow_row(HARD_ROCK));
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    assert!(reader.click_tab_item(DRUMS));
    let given = given_rhythms(style(HARD_ROCK).players, &style(HARD_ROCK).drums);
    let row = &DRUMMER_ROWS[row_place(&DRUMMER_ROWS, label)];
    let kick = given.iter().find(|each| each.level == row.level && row.is_of(each.row));
    let rhythm = kick.expect("hard rock's kick").rhythm;
    let words = [rhythm.of.label().to_string(), rhythm.text()];
    assert_eq!(line(&reader, label), words.join(BETWEEN_VALUES));
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, labels::MSG_SUBGENRE_LABEL), ARENA_ROCK);
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    assert!(reader.click_tab_item(DRUMS));
    assert_eq!(line(&reader, label), chosen);
}

#[test]
fn a_trait_the_songs_grid_cannot_play_is_tinted_and_the_foot_says_what_it_requires() {
    let mut reader = band_tab();
    let label = labels::MSG_WIZARD_CYMBALS_LABEL;
    go_to(&mut reader, DRUMS, label);
    let own = line(&reader, label);
    reader.press(Key::Enter);
    let swing = traits::MSG_TRAIT_SWING_RIDE;
    assert!(reader.unavailable_rows().contains(&swing.to_string()));
    while reader.list_cursor().as_deref() != Some(swing) {
        let before = reader.list_cursor();
        reader.press(Key::Down);
        assert_ne!(reader.list_cursor(), before, "Down reaches {swing}");
    }
    assert_eq!(reader.list_foot(), Some(labels::MSG_WIZARD_REQUIRES_TRIPLET_GRID));
    reader.press(Key::Enter);
    assert_eq!(line(&reader, label), own, "it cannot be taken");

    let jump_blues = style(JUMP_BLUES);
    show_tab(&mut reader, labels::MSG_WIZARD_GENRE_TAB);
    open_picker(&mut reader, labels::MSG_GENRE_LABEL);
    assert!(reader.click_subwindow_row(jump_blues.genre));
    open_picker(&mut reader, labels::MSG_SUBGENRE_LABEL);
    reader.click_subwindow_row(JUMP_BLUES);
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    go_to(&mut reader, DRUMS, label);
    reader.press(Key::Enter);
    let offered = reader.subwindow_rows();
    let is_swing = |name: &String| name.starts_with(swing);
    assert!(offered.iter().any(is_swing), "{offered:?}");
    assert!(!reader.unavailable_rows().iter().any(is_swing));
}

#[test]
fn no_list_of_a_panel_has_one_choice() {
    for style in SUBGENRES {
        let mut reader = band_tab();
        choose_style(&mut reader, style);
        let items = reader.tab_items();
        let (band, players) = items.split_first().expect("the list starts with the band");
        assert_eq!(band, labels::MSG_WIZARD_BAND_HEADING);
        for player in players {
            assert_every_list_offers_choices(&mut reader, style, player);
        }
    }
}

/// A style chosen on the Genre tab, and the Band tab shown again.
fn choose_style(reader: &mut UiDescriptionReader, style: &Subgenre) {
    show_tab(reader, labels::MSG_WIZARD_GENRE_TAB);
    for (label, name) in
        [(labels::MSG_GENRE_LABEL, style.genre), (labels::MSG_SUBGENRE_LABEL, style.name)]
    {
        if !value(reader, label).starts_with(name) {
            open_picker(reader, label);
            assert!(reader.click_subwindow_row(name), "{label} offers {name}");
        }
    }
    show_tab(reader, labels::MSG_WIZARD_BAND_TAB);
}

/// Every field of a player's panel that opens a list opens one of several choices.
fn assert_every_list_offers_choices(
    reader: &mut UiDescriptionReader,
    style: &Subgenre,
    player: &str,
) {
    assert!(reader.click_tab_item(player));
    let opens_a_list =
        |field: &&UiFieldDescription| matches!(field.control, UiFieldControl::Choice { .. });
    let page = reader.details().into_iter().flat_map(|page| page.column_fields());
    let fields: Vec<(String, FieldId)> = page
        .filter(opens_a_list)
        .filter_map(|field| Some((field.label.clone(), field.id()?.clone())))
        .collect();
    assert!(!fields.is_empty(), "{}, {player}", style.name);
    for (label, field) in fields {
        reader.click_place(&Focus::Field(field), UiClickCount::Single);
        let offered = reader.subwindow_rows();
        assert!(offered.len() > 1, "{}, {player}, {label}: {offered:?}", style.name);
        reader.press(Key::Escape);
    }
}

#[test]
fn hard_rocks_drums_set_row_by_row_on_arena_rock_are_hard_rocks_drums() {
    let mut reader = band_tab();
    let mut choices = arena_rock_choices();
    let hard_rock = style(HARD_ROCK);
    let mut given = given_rhythms(hard_rock.players, &hard_rock.drums);
    given.retain(|each| each.playing == RhythmPlayer::Drummer);
    for each in &given {
        let is_its_row = |row: &&RowLevel| row.level == each.level && row.is_of(each.row);
        let row = DRUMMER_ROWS.iter().find(is_its_row).expect("the drummer's row");
        set_by_hand(&mut reader, row.label, each.rhythm);
        set_rhythm(&mut choices, RhythmPlayer::Drummer, row.label, each.rhythm);
    }
    let set = applied(&mut reader);
    assert_eq!(rhythms_missing(&set, &choices, &given), Vec::<String>::new());
}

/// Both cells of a row of the drums set by hand to a rhythm, through its two lists.
fn set_by_hand(reader: &mut UiDescriptionReader, label: &str, rhythm: &Rhythm) {
    go_to(reader, DRUMS, label);
    if value(reader, label) != rhythm.of.label() {
        choose_trait(reader, DRUMS, label, rhythm.of.label());
    }
    if reader.second_field(label).is_some() {
        open_rhythms(reader, DRUMS, label);
        let cells = reader.subwindow_cells();
        let own_words = |cell: &String| {
            cell.split(FROM_ABOVE).next().unwrap_or_default().trim_end().to_string()
        };
        let is_it = |cells: &&Vec<String>| {
            own_words(&cells[0]) == rhythm.text()
                && cells.get(1).map(own_words).unwrap_or_default() == rhythm.loudness()
        };
        let row: Vec<String> = cells.iter().find(is_it).expect("the rhythm is listed").clone();
        let row: Vec<&str> = row.iter().map(String::as_str).collect();
        assert!(reader.click_subwindow_cells(&row), "{label}: {row:?}");
    }
}

#[test]
fn a_levels_line_names_the_sections_that_play_it_and_follows_the_energy_curve() {
    let mut reader = band_tab();
    let labels_of_kick = [
        labels::MSG_WIZARD_QUIET_KICK_LABEL,
        labels::MSG_WIZARD_KICK_LABEL,
        STRONG_KICK,
        labels::MSG_WIZARD_PEAK_KICK_LABEL,
    ];
    go_to(&mut reader, DRUMS, labels_of_kick[0]);
    let remarks = |reader: &UiDescriptionReader| {
        labels_of_kick.map(|label| reader.remark(label).map(str::to_string))
    };
    let before = remarks(&reader);
    let expected = ["verse", "verse, bridge", "pre-chorus, chorus, ending", "chorus, last chorus"];
    assert_eq!(before.clone().map(|line| line.unwrap_or_default()), expected);
    show_tab(&mut reader, labels::MSG_WIZARD_FORM_TAB);
    open_picker(&mut reader, labels::MSG_WIZARD_ENERGY_CURVE_LABEL);
    let quiet_ending = labels::MSG_WIZARD_ENERGY_CURVE_PEAK_AND_QUIET_ENDING;
    assert!(reader.click_subwindow_row(quiet_ending));
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    go_to(&mut reader, DRUMS, labels_of_kick[0]);
    let strong = labels_of_kick.iter().position(|label| *label == STRONG_KICK);
    let strong = strong.expect("a row of the kick");
    let names_the_ending = |lines: &[Option<String>]| {
        lines[strong].as_ref().is_some_and(|line| line.contains(SectionKind::Ending.word()))
    };
    let now = remarks(&reader);
    assert!(names_the_ending(&before) && !names_the_ending(&now), "{now:?}");
}

#[test]
fn the_song_applied_after_a_trait_and_a_rhythm_were_chosen_is_the_one_written_from_them() {
    let set = set_of_songs(1);
    let mut reader = wizard_at(SEED, &set);
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    let (part, strong) = (labels::MSG_WIZARD_PART_LABEL, labels::MSG_WIZARD_STRONG_PART_LABEL);
    choose_trait(&mut reader, GUITAR, part, traits::MSG_TRAIT_BLUES_RHYTHM);
    open_rhythms(&mut reader, GUITAR, strong);
    assert!(reader.click_subwindow_row("all down"));

    let mut choices = arena_rock_choices();
    let playing = RhythmPlayer::Member(GUITAR_PLACE);
    let rows = choices.traits_mut(playing).expect("the guitar");
    let main = rows.at_mut(row_place(&PLAYER_ROWS, part));
    main.set(&TRAIT, Some(guitar::BLUES_RHYTHM.key.to_string())).expect("a trait of the row");
    let mut rhythms = guitar::STRUMMED_CHORDS.rhythms();
    let all_down = rhythms.find(|each| each.text() == "all down").expect("the rhythm");
    let strong = rows.at_mut(row_place(&PLAYER_ROWS, strong));
    strong.set(&RHYTHM, Some(all_down.key.to_string())).expect("a rhythm of the trait");
    assert_applies(reader, &set, &choices);
}
