// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a set file opens as where it holds a value that cannot be used: each small set in `data/opening/` named here
//! holds one, and opens with the nearest value its setting allows, or with the setting's default.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::testing::test_names::MADE_BY_THE_WIZARD;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{GeneratorKind, PatternRowWords, SongWords};
use llamatron_model::objects::choices::morph_style::MorphStyle;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::clip::{self, MORPH_STYLE, MORPH_TO};
use llamatron_model::objects::instrument::{SOUND, SOUND_ENGINE};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{ORCHESTRAL_POP, POP, SIXTIES_POP};
use llamatron_model::objects::song::draw_settings::SLOTS;
use llamatron_model::objects::song::{Song, GENRE, SUBGENRE};
use llamatron_model::objects::track::{HIGHEST_OCTAVE, LOWEST_OCTAVE};
use llamatron_playback::testing::rendered_song;
use llamatron_song_writing::genres::presets_of;
use llamatron_strings::messages;
use llamatron_strings::utils::pairs::lookup;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::constants::spec::{
    CUTOFF, DESTINATION, GRAIN, KIT_VOICES, MATRIX, OSCILLATORS, RESONANCE,
};
use llamatron_synthesis::synth::matrix::offered::destination_names;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::organ::constants::MOVED_DRAWBARS;
use llamatron_synthesis::synth::oscillators::{grain, kit};
use llamatron_tests::{set_path, set_text, test_names, track_id, with_replaced};

/// The track of instrument_used_from_a_user.yml that plays the instrument of a track that plays another's.
const BORROWER: &str = "answer track";
/// The two velocities rows_of_the_wrong_length.yml writes for its four-step pattern, whose Degree row counts up from 1.
const WRITTEN_VELOCITIES: [i64; 2] = [90, 80];
const PATTERN_STEPS: i64 = 4;
/// The Density the Shapes generator of shape_over_no_length.yml starts at.
const DENSITY_START: i64 = 20;
/// What routes_by_old_words.yml writes for what its bass's routes move, by lane, and the name shown for it.
const OLD_WORDS: [(&str, &str); 6] = [
    (drone::SHAPE1, "Osc 1 / Shape"),
    (drone::DETUNE, "Osc 2 / Detune"),
    (drone::RASP, "Osc / Rasp"),
    (drone::SUB, "Osc / Sub"),
    (drone::SPREAD, "Osc / Spread"),
    (drone::DRIFT, "Osc / Drift"),
];

/// The lines a set's file had for how its octaves are numbered: middle C as C3, and as C5.
const MIDDLE_C_AS_C3: &str = "octave_labels: live";
const MIDDLE_C_AS_C5: &str = "octave_labels: llamatron";
/// How the pages name middle C on a row of the Roll, before its degree.
const MIDDLE_C: &str = "C3 ";

/// The set a file of `data/opening/` holds, opened.
fn opened(file: &str) -> Setlist {
    let text = set_text(&format!("opening/{file}"));
    Setlist::read_text(&text).unwrap_or_else(|problem| panic!("{file}: {}", problem.message))
}

/// The one song of a set of `data/opening/`.
fn song_of(setlist: &Setlist) -> &Song {
    setlist.song(test_names::SONG).expect("the song")
}

/// A generator's settings as the set writes them, by its kind and name.
fn generator_data(setlist: &Setlist, kind: GeneratorKind, name: &str) -> Data {
    let generator = setlist.generator(kind.word(), name);
    generator.unwrap_or_else(|| panic!("the generator ({name})")).to_data()
}

/// A row of a set's pattern, as the pattern holds it, or None where the pattern or its row is left out.
fn row_of(setlist: &Setlist, pattern: &str, row: &str) -> Option<Vec<Data>> {
    setlist.pattern(pattern)?.row(row).map(<[Data]>::to_vec)
}

/// A step a row cannot use, with no allowed value near it, opens blank.
#[test]
fn a_step_of_no_kind_its_row_takes_opens_blank() {
    let setlist = opened("degree_not_a_degree.yml");
    let degrees =
        row_of(&setlist, test_names::TUNE, PatternRowWords::DEGREE).expect("the Degree row");
    assert_eq!(degrees[1], Data::Null);
    assert_eq!(degrees[0], Data::whole(1));
}

/// A chord on a drum pattern, which has no scale to build it from, opens blank.
#[test]
fn a_chord_on_a_drum_pattern_opens_blank() {
    let setlist = opened("chord_on_a_drum_pattern.yml");
    assert!(setlist.pattern(test_names::BEAT).is_some(), "the pattern opens");
    let chords = row_of(&setlist, test_names::BEAT, PatternRowWords::CHORD).unwrap_or_default();
    assert!(chords.iter().all(Data::is_null), "{chords:?}");
}

/// An on or off row that leaves steps empty opens with each empty step off.
#[test]
fn an_on_or_off_row_left_empty_opens_with_its_steps_off() {
    let setlist = opened("glide_left_empty.yml");
    let (on, off) = (Data::Bool(true), Data::Bool(false));
    let glide = row_of(&setlist, test_names::TUNE, PatternRowWords::GLIDE).expect("the Glide row");
    assert_eq!(glide, [on, off.clone(), off.clone(), off]);
}

/// A setting whose value is nothing like an allowed one opens with its default, left out of the set.
#[test]
fn a_value_of_no_kind_opens_with_its_default() {
    let setlist = opened("shape_over_no_length.yml");
    let rise = generator_data(&setlist, GeneratorKind::Shapes, test_names::RISE);
    assert_eq!(rise.get(file_format::SceneWords::DENSITY_OVER), None);
    let start = rise.get(file_format::SceneWords::DENSITY_START);
    assert_eq!(start, Some(&Data::whole(DENSITY_START)));
    assert!(Setlist::from_data(&setlist.to_data()).is_ok());
}

/// A kit listing fewer voices than its slots opens with its own voices first and each missing slot's starting voice
/// after them, so that no slot is silent.
#[test]
fn a_kit_with_too_few_voices_opens_with_its_missing_slots_filled() {
    let setlist = opened("kit_voices_short.yml");
    let drums = "drums";
    let song = setlist.song(drums).expect("the song");
    let track = song.track(track_id(song, drums)).expect("the track");
    let sound = song.instrument_of(track).and_then(|kit| kit.own(&SOUND)).expect("the kit's sound");
    let sound = sound.to_data();
    let voices = sound
        .get(OSCILLATORS)
        .and_then(|oscillators| oscillators.get(KIT_VOICES))
        .and_then(Data::as_list)
        .expect("the kit's voices");
    let listed = 5;
    let starting = kit::starting_voices();
    assert_eq!(voices.len(), MECHADRUM_SOUNDS.len());
    assert_eq!(voices[listed..], starting.as_list().expect("the starting voices")[listed..]);
}

/// A track whose Lowest octave is above its Highest opens with both at their defaults.
#[test]
fn a_tracks_crossed_octaves_both_open_at_their_defaults() {
    let setlist = opened("track_octaves_backwards.yml");
    let song = song_of(&setlist);
    let lead = song.track(track_id(song, test_names::LEAD)).expect("the track");
    assert_eq!((lead.own(&LOWEST_OCTAVE), lead.own(&HIGHEST_OCTAVE)), (None, None));
}

/// A set whose file says how octaves are numbered, in either word of the versions that had that setting, opens as the
/// same set without it: it plays the same notes, its saved file does not say it, and the C its tune starts on, middle
/// C, is C3.
#[test]
fn a_set_that_says_how_octaves_are_numbered_opens_as_one_that_does_not() {
    let file = "track_octaves_backwards.yml";
    let played = |set: &Setlist| {
        let mut document = Document::new(set.clone(), None);
        document.select_song(test_names::SONG);
        let scope = document.scope();
        let roll = Roll::of(scope, test_names::TUNE);
        let first = roll.pitch_of(0).map(|pitch| roll.row_label(pitch));
        let grid = rendered_song(&document, Some(TEST_SEED)).expect("the song plays");
        let written = song_file(&grid, test_names::SONG, SongFileKind::GeneralMidi);
        (first, written.expect("the file writes").1)
    };
    let without = opened(file);
    let (first, notes) = played(&without);
    assert!(first.is_some_and(|label| label.starts_with(MIDDLE_C)), "the tune starts on C3");
    for line in [MIDDLE_C_AS_C3, MIDDLE_C_AS_C5] {
        let text = format!("{line}\n{}", set_text(&format!("opening/{file}")));
        let set = Setlist::read_text(&text).unwrap_or_else(|problem| panic!("{}", problem.message));
        assert_eq!(set.to_data(), without.to_data(), "{line}");
        let (first, played) = played(&set);
        assert!(first.is_some_and(|label| label.starts_with(MIDDLE_C)), "{line}");
        assert_eq!(played, notes, "{line}");
    }
}

/// A Chords generator voicing from an octave above the one it voices up to opens with both at their defaults.
#[test]
fn a_chords_generators_crossed_octaves_both_open_at_their_defaults() {
    let setlist = opened("chords_octaves_backwards.yml");
    let high = generator_data(&setlist, GeneratorKind::Chords, test_names::HIGH);
    for octave in [file_format::TrackWords::LOWEST_OCTAVE, file_format::TrackWords::HIGHEST_OCTAVE]
    {
        assert_eq!(high.get(octave), None, "{octave}");
    }
}

/// A step that both plays a note and ties the note before it on opens as a rest, the tie and the note both gone.
#[test]
fn a_tied_step_with_a_note_opens_as_a_rest() {
    let setlist = opened("tie_on_a_note.yml");
    let degrees =
        row_of(&setlist, test_names::TUNE, PatternRowWords::DEGREE).expect("the Degree row");
    assert_eq!(degrees[1], Data::Null);
    let ties = row_of(&setlist, test_names::TUNE, PatternRowWords::TIE).unwrap_or_default();
    assert!(!ties.iter().any(Data::is_truthy), "{ties:?}");
}

/// A clip whose morph cannot play opens without it, losing its morph and its Repeat where it has too few repeats; a
/// morph that names no style plays its default, from the left.
#[test]
fn a_morph_that_cannot_play_opens_at_its_defaults_and_one_without_its_style_plays_from_the_left() {
    let clip_of = |file: &str| {
        let setlist = opened(file);
        let song = song_of(&setlist);
        song.scenes()[0].clip_slot(track_id(song, test_names::LEAD)).expect("the clip").clone()
    };
    let too_soon = clip_of("morph_with_one_repeat.yml");
    assert_eq!(too_soon.own(&MORPH_TO), None);
    assert_eq!(too_soon.to_data().get(file_format::ClipSlotWords::REPEAT), None);
    let without_style = clip_of("morph_without_its_style.yml");
    assert!(without_style.own(&MORPH_TO).is_some());
    assert_eq!(without_style.get(&MORPH_STYLE), MorphStyle::Left);
}

/// A draw's slot past its highest value opens at the highest.
#[test]
fn a_draw_slot_past_its_values_opens_at_the_nearest() {
    let setlist = opened("draw_slot_out_of_range.yml");
    let (_, draw) = song_of(&setlist).draws().first().expect("the draw");
    let highest = 11;
    assert_eq!(draw.own(&SLOTS), Some(vec![Some(0), Some(1), Some(highest)]));
}

/// A track playing the instrument of a track that plays another's itself opens playing no instrument.
#[test]
fn a_track_borrowing_from_a_borrower_opens_playing_no_instrument() {
    let setlist = opened("instrument_used_from_a_user.yml");
    let song = song_of(&setlist);
    let answer = song.track(track_id(song, BORROWER)).expect("the track");
    assert_eq!(answer.own_instrument().get(&SOUND_ENGINE), SoundEngine::Off);
}

/// A row shorter than its pattern opens blank on the steps it lacks, and a longer one with its first steps.
#[test]
fn a_row_of_the_wrong_length_opens_with_as_many_steps_as_its_pattern() {
    let setlist = opened("rows_of_the_wrong_length.yml");
    let velocity =
        row_of(&setlist, test_names::TUNE, PatternRowWords::VELOCITY).expect("the Velocity row");
    let [first, second] = WRITTEN_VELOCITIES;
    assert_eq!(velocity, [Data::whole(first), Data::whole(second), Data::Null, Data::Null]);
    let degrees =
        row_of(&setlist, test_names::TUNE, PatternRowWords::DEGREE).expect("the Degree row");
    assert_eq!(degrees, (1..=PATTERN_STEPS).map(Data::whole).collect::<Vec<_>>());
}

/// A set an older version wrote opens converted, saying so, and with unsaved changes; a current one says nothing.
#[test]
fn an_older_file_opens_converted_and_unsaved() {
    let older = Document::open_with_note(&set_path("opening/older_version.yml"))
        .expect("the older set opens");
    assert!(
        older.note.as_deref().is_some_and(|note| note.starts_with(messages::MSG_CONVERTED)),
        "{:?}",
        older.note
    );
    assert!(older.document.is_dirty());
    let current = Document::open_with_note(&set_path("pages/clip_of_two_patterns.yml"))
        .expect("the set opens");
    assert_eq!(current.note, None);
}

/// A pattern an older version wrote with the scale length it was written for opens with its steps, and the set writes
/// a file without it that opens again as the same set.
#[test]
fn a_pattern_written_with_a_scale_length_opens_and_is_saved_without_it() {
    let pattern = test_names::TUNE;
    let steps = 2;
    let opened = Document::open_with_note(&set_path("opening/older_version.yml"))
        .expect("the older set opens");
    let setlist = opened.document.setlist();
    let tune = setlist.pattern(pattern).expect("the pattern opens");
    assert_eq!(tune.step_count(), steps);
    let again = Setlist::read_text(&opened.document.file_text()).expect("the saved set opens");
    assert_eq!(again.pattern(pattern).map(|each| each.to_data()), Some(tune.to_data()));
}

/// `data/opening/older_ramps.yml` as a version wrote it, opened.
fn older_ramps(version: &str) -> Setlist {
    let written = set_text("opening/older_ramps.yml");
    let text = with_replaced(written, &[(OLDER_RAMPS_VERSION, version)]);
    Setlist::read_text(&text).unwrap_or_else(|problem| panic!("{}", problem.message))
}

/// The lengths in bars of the one scene's tempo and velocity ramps in and of its lead clip's velocity ramp out.
fn ramp_lengths(setlist: &Setlist) -> Vec<Option<Rational>> {
    let song = song_of(setlist);
    let scene = &song.scenes()[0];
    let clip = scene.clip_slot(track_id(song, test_names::LEAD)).expect("the clip opens");
    vec![
        scene.own(&scene::TEMPO_IN.over),
        scene.own(&scene::VELOCITY_IN.over),
        clip.own(&scene::VELOCITY_OUT.over),
    ]
}

/// The version `older_ramps.yml` was written by, before 1.1.24.
const OLDER_RAMPS_VERSION: &str = "1.0.20";

/// A ramp's length a version before 1.1.24 wrote as a plain number of bars opens as that many bars, a scene's and a
/// clip's alike, in 3/4 still 8 bars.
#[test]
fn a_ramps_length_written_before_1_1_24_opens_as_that_many_bars() {
    let (eight, two) = (8, 2);
    let (eight, two) = (Rational::whole(eight), Rational::whole(two));
    assert_eq!(
        ramp_lengths(&older_ramps(OLDER_RAMPS_VERSION)),
        [Some(eight), Some(eight), Some(two)]
    );
}

/// A shape's Over a version before 1.1.24 wrote in whole notes opens in bars of the song it plays in: a scene's 3
/// whole notes in 3/4 as 4 bars, a set's Shapes generator's 3/2 whole notes as 2 bars of the set's first song.
#[test]
fn a_shapes_length_in_whole_notes_written_before_1_1_24_opens_in_bars() {
    let (scene_bars, generator_bars) = (4, 2);
    let setlist = older_ramps(OLDER_RAMPS_VERSION);
    let scene = &song_of(&setlist).scenes()[0];
    assert_eq!(scene.own(&scene::DENSITY.over), Some(Rational::whole(scene_bars)));
    let rise = generator_data(&setlist, GeneratorKind::Shapes, test_names::RISE);
    let over = rise.get(file_format::SceneWords::DENSITY_OVER);
    assert_eq!(over, Some(&Data::whole(generator_bars)));
}

/// A length a version before 1.1.24 wrote in words, such as "2 bars", opens as its plain number of bars.
#[test]
fn a_length_written_in_words_opens_as_its_number_of_bars() {
    let (in_words, bars) = ("fall", 2);
    let setlist = older_ramps(OLDER_RAMPS_VERSION);
    let fall = generator_data(&setlist, GeneratorKind::Shapes, in_words);
    assert_eq!(fall.get(file_format::SceneWords::DENSITY_OVER), Some(&Data::whole(bars)));
}

/// A ramp's length set to a part of a bar is saved as a plain fraction and opens again as the same length.
#[test]
fn a_ramps_length_in_part_of_a_bar_saved_opens_as_the_same_length() {
    let (eighths, eighth) = (3, 8);
    let three_eighths = Rational::new(eighths, eighth);
    let mut set = older_ramps(OLDER_RAMPS_VERSION);
    let scene = set.song_mut(test_names::SONG).and_then(|song| song.scene_mut(0));
    scene
        .expect("the scene")
        .set(&scene::TEMPO_IN.over, Some(three_eighths))
        .expect("a length is taken");
    let saved = Document::new(set.clone(), None).file_text();
    let again = Setlist::read_text(&saved).unwrap_or_else(|problem| panic!("{}", problem.message));
    assert_eq!(ramp_lengths(&again), ramp_lengths(&set));
}

/// A shape's Over this version saves in a song in 3/4 opens again as the same number of bars, never converted a second
/// time as a file of an older version is.
#[test]
fn a_shapes_length_saved_in_three_four_opens_as_the_same_bars() {
    let two = 2;
    let bars = Rational::whole(two);
    let mut set = older_ramps(OLDER_RAMPS_VERSION);
    let scene = set.song_mut(test_names::SONG).and_then(|song| song.scene_mut(0));
    scene.expect("the scene").set(&scene::DENSITY.over, Some(bars)).expect("a length is taken");
    let saved = Document::new(set, None).file_text();
    let again = Setlist::read_text(&saved).unwrap_or_else(|problem| panic!("{}", problem.message));
    assert_eq!(song_of(&again).scenes()[0].own(&scene::DENSITY.over), Some(bars));
}

/// A pattern a version before 1.0.30 wrote with octaves numbered as Live labels them opens with each two higher, its
/// notes where they sounded.
#[test]
fn a_patterns_octaves_written_before_1_0_30_open_moved_up_two() {
    let written = [3, 4];
    let moved_up = 2;
    let setlist = opened("older_version.yml");
    let octaves =
        row_of(&setlist, test_names::TUNE, PatternRowWords::OCTAVE).expect("the Octave row");
    let expected: Vec<Data> = written.iter().map(|octave| Data::whole(octave + moved_up)).collect();
    assert_eq!(octaves, expected);
}

/// A set with a generator of a kind llamatron does not know opens without it, keeps the clip's other generator,
/// plays, and writes a file that opens again.
#[test]
fn a_set_opened_without_an_unknown_kind_plays_and_opens_again() {
    let path = set_path("opening/generator_of_unknown_kind.yml");
    let opened = Document::open_with_note(&path).expect("the set opens without the unknown kind");
    let song = opened.document.setlist().song(test_names::SONG).expect("the song stays");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scenes()[0].clip_slot(lead).expect("the clip stays");
    let known = vec![test_names::CLIMB.to_string()];
    assert_eq!(clip.get(&clip::GENERATORS), known, "the clip's other generator stays");
    assert!(rendered_song(&opened.document, Some(TEST_SEED)).is_ok());
    let text = opened.document.file_text();
    assert!(Setlist::read_text(&text).is_ok());
}

/// A set saved when Grain offered finer choices opens with each finer Grain at the finest now offered, and a Grain still
/// offered as it was.
#[test]
fn a_set_saved_with_a_finer_grain_opens_at_the_finest() {
    let (finer, finest) = ("finer", "finest");
    let setlist = opened("older_grain.yml");
    let song = song_of(&setlist);
    let grain_of = |name: &str| {
        let track = song.track(track_id(song, name)).expect("the track");
        let sound = song.instrument_of(track).and_then(|it| it.own(&SOUND)).expect("the sound");
        sound.to_data().get(OSCILLATORS).and_then(|part| part.get(GRAIN)).and_then(Data::as_i64)
    };
    assert_eq!(grain_of(finer), Some(grain::FINEST));
    assert_eq!(grain_of(finest), Some(grain::FINEST));
}

/// The MIDI file of the made song of a set, played with the tests' seed.
fn made_songs_midi_file(set: &Setlist) -> Vec<u8> {
    let mut document = Document::new(set.clone(), None);
    document.select_song(MADE_BY_THE_WIZARD);
    let grid = rendered_song(&document, Some(TEST_SEED)).expect("the song plays");
    let (_, bytes) =
        song_file(&grid, MADE_BY_THE_WIZARD, SongFileKind::GeneralMidi).expect("the file writes");
    bytes
}

/// A set an older version wrote with a subgenre's former name opens with its genre and no subgenre, plays the same
/// notes, and holds everything else it held: given the subgenre's name of today, it writes the same file.
#[test]
fn a_set_naming_a_subgenre_by_its_former_name_opens_without_it_and_plays_the_same() {
    let seed = 1;
    let (big_studio, sunshine) = ("big studio", "sunshine");
    for (name, former) in [(ORCHESTRAL_POP, big_studio), (SIXTIES_POP, sunshine)] {
        let subgenre = presets_of(POP, name).expect("the wizard writes the subgenre");
        let written = wizard_song(subgenre, seed).file_text();
        let line = |name: &str| format!("{}: {name}\n", SongWords::SUBGENRE);
        let older = written.replace(&line(name), &line(former));
        assert_ne!(older, written, "{former}: the set names its subgenre");
        let read = |text: &str| {
            Setlist::read_text(text).unwrap_or_else(|problem| panic!("{}", problem.message))
        };
        let mut opened = read(&older);
        assert_eq!(
            made_songs_midi_file(&opened),
            made_songs_midi_file(&read(&written)),
            "{former}"
        );
        let song = opened.song_mut(MADE_BY_THE_WIZARD).expect("the song");
        assert_eq!(song.own(&GENRE).as_deref(), Some(POP), "{former}");
        assert_eq!(song.own(&SUBGENRE), None, "{former}");
        song.set_subgenre(Some(name));
        assert_eq!(Document::new(opened, None).file_text(), written, "{former}");
    }
}

/// Where the test of a set opened and saved writes it, in the top folder's scratch folder, which git ignores.
const WORKING_FOLDER: &str = "../../scratch/opening_tests";

/// The settings the Mod Matrix of a set's bass moves, by its lanes, none for an empty one.
fn moved_by_bass(setlist: &Setlist) -> Vec<Option<String>> {
    let song = song_of(setlist);
    let track = song.track(track_id(song, test_names::BASS)).expect("the track");
    let sound = song.instrument_of(track).and_then(|it| it.own(&SOUND)).expect("the sound");
    let routes = sound.to_data().get(MATRIX).and_then(Data::as_list).map(<[Data]>::to_vec);
    let moved = |route: &Data| route.get(DESTINATION).and_then(Data::as_str).map(str::to_string);
    routes.unwrap_or_default().iter().map(moved).collect()
}

/// A set of `data/opening/` opened from a file of its own and saved to it: the settings its bass's Mod Matrix moves as
/// it opens, and its text before and after it is saved.
struct SavedRoutes {
    moved: Vec<Option<String>>,
    written: String,
    saved: String,
}

/// A set of `data/opening/` opened and saved, opening it having changed neither its file nor anything to save.
fn saved_routes(file: &str) -> SavedRoutes {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKING_FOLDER);
    std::fs::create_dir_all(&folder).expect("the tests' folder is made");
    let path = folder.join(file);
    let written = set_text(&format!("opening/{file}"));
    std::fs::write(&path, &written).expect("the set is written");
    let on_disk = || std::fs::read_to_string(&path).expect("the set is there");

    let mut opened = Document::open(&path).expect("the set opens");
    let moved = moved_by_bass(opened.setlist());
    assert!(!opened.is_dirty(), "opening it changes nothing to save");
    assert_eq!(on_disk(), written);
    opened.save(&path).expect("the set saves");
    SavedRoutes { moved, written, saved: on_disk() }
}

/// A set whose routes name what they move by the words stored before opens with every route, and is saved with the words
/// stored now.
#[test]
fn a_set_with_the_old_words_of_what_its_routes_move_opens_with_them_and_is_saved_with_the_new() {
    let SavedRoutes { moved, written, saved } = saved_routes("routes_by_old_words.yml");
    let shown = |word: &Option<String>| lookup(destination_names(), &word.as_deref()?).copied();
    let names: Vec<Option<&str>> = moved.iter().map(shown).collect();
    assert_eq!(names, OLD_WORDS.map(|(_, name)| Some(name)));
    for (old, _) in OLD_WORDS {
        assert!(written.contains(old) && !saved.contains(old), "{old} in {saved}");
    }
    assert_eq!(moved_by_bass(&Setlist::read_text(&saved).expect("the set opens again")), moved);
}

/// A set whose Mod Matrix names parts its instrument has not, an Organ's drawbar and an envelope that is off as a Via,
/// or what nothing in the program has, opens without those routes, the one between them staying in its lane; its file is
/// as it was and nothing counts as changed until the set is saved, which writes it without them.
#[test]
fn a_set_with_routes_to_absent_parts_opens_without_them_and_its_file_changes_only_when_saved() {
    let present = [None, Some(CUTOFF.to_string())];
    let SavedRoutes { moved, written, saved } = saved_routes("routes_to_absent_parts.yml");
    assert_eq!(moved, present);
    // What no component of the program has, as where a later version took a setting away.
    let (no_such_setting, no_such_source) = ("no_such_setting", "no_such_source");
    for gone in [MOVED_DRAWBARS[0], RESONANCE, no_such_setting, no_such_source] {
        assert!(written.contains(gone) && !saved.contains(gone), "{gone} in {saved}");
    }
    assert_eq!(moved_by_bass(&Setlist::read_text(&saved).expect("the set opens again")), present);
}
