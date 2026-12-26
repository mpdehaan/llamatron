// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each pass of a pattern says the next line of its Words, spread over the whole pass (SYN-37.16): the lines in order,
//! starting over when they run out, their count going on from pass to pass and through the scene's repeats, and
//! starting from the first line when a scene is launched afresh; however many notes a pass holds, it says one line, at
//! the pitch its notes have steered to; a pattern with no Words says none. Under Speech's Note trigger (SYN-37.17) each
//! note says the next word instead, at its own speed, the words read line after line and counted the same way. A WAV
//! export says them through Speech.

use llamatron_backend::constants::audio::STEREO;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::clip::FinishedClip;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::said_lines::line_notes;
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::groove::Groove;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::WORDS;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{scene, song};
use llamatron_playback::constants::spec;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_strings::labels::MSG_DEFAULT_WORDS;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SpeechCue};
use llamatron_tests::scenarios::{first_clip, pattern_of, rendered, song_of_pattern, STEP_SIZE};
use llamatron_tests::sounds::speech;
use llamatron_tests::{test_names, track_id};

const TRACK: &str = test_names::LEAD;
/// The steps of a bar of four.
const BAR_STEPS: usize = 4;
/// A bar of four, in whole notes.
const BAR: (i128, i128) = (1, 1);
/// The countdown the tests' patterns say, three lines.
const COUNTDOWN: [&str; 3] = ["Count from three", "Then two", "Then one"];
/// The degrees a step plays: the key's root, and its fifth, a note the root's pitch is told apart from.
const ROOT: i64 = 1;
const FIFTH: i64 = 5;
/// How many times a clip or a scene plays: once, or more.
const ONCE: i64 = 1;
const TWICE: i64 = 2;
const FOUR_TIMES: i64 = 4;

/// How the test's song plays its one pattern: the pattern's steps, each the degree it plays or none, and its Words; how
/// many times the clip plays it over; how many times the first scene repeats; whether a second scene follows,
/// playing the same clip; and the track's instrument.
struct Played<'a> {
    degrees: &'a [Option<i64>],
    words: &'a [&'a str],
    clip_repeat: i64,
    scene_repeat: i64,
    scenes: usize,
    instrument: Instrument,
}

impl<'a> Played<'a> {
    /// A pattern played once, by one scene played once, through Speech, each pass saying a line.
    fn once(degrees: &'a [Option<i64>], words: &'a [&'a str]) -> Played<'a> {
        let instrument = speech(SpeechCue::EachPass);
        Played { degrees, words, clip_repeat: ONCE, scene_repeat: ONCE, scenes: 1, instrument }
    }

    /// A pattern played once, by one scene played once, through Speech, its Words cued by each pass or each note.
    fn spoken(degrees: &'a [Option<i64>], words: &'a [&'a str], cue: SpeechCue) -> Played<'a> {
        Played { instrument: speech(cue), ..Played::once(degrees, words) }
    }

    fn set(&self) -> Setlist {
        let pattern = pattern_of(self.degrees, self.words);
        let mut set = song_of_pattern(pattern, TrackType::Normal, self.instrument.clone());
        let song = set.song_mut(spec::SONG).expect("the song");
        let track = track_id(song, TRACK);
        for index in 1..self.scenes {
            song.add_scene(index, test_names::AFTER);
        }
        for index in 0..self.scenes {
            let mut clip = ClipSlot::playing(TRACK).expect("a clip plays the pattern");
            clip.set_repeat(Some(self.clip_repeat)).expect("the clip's repeat");
            song.replace_or_add_clip(index, track, clip);
        }
        let first = song.scene_mut(0).expect("the first scene");
        first.set(&scene::REPEAT, Some(self.scene_repeat)).expect("the scene's repeat");
        set.check_references().expect("the song reads");
        set
    }
}

/// Bars whose first step plays a degree, the others resting, one bar for each degree given.
fn first_beats(degrees: &[Option<i64>]) -> Vec<Option<i64>> {
    degrees
        .iter()
        .flat_map(|degree| std::iter::once(*degree).chain([None; BAR_STEPS - 1]))
        .collect()
}

/// The lines a clip says, each with where it starts, in whole notes, and the pitch and length of the note it is said
/// on.
fn lines_of(clip: &FinishedClip) -> Vec<(Rational, u16, i64, Rational)> {
    let (notes, _) = timed_events(clip).expect("the clip's notes");
    line_notes(clip, &notes)
        .iter()
        .filter_map(|note| {
            let said = note.details.words_line?;
            Some((note.start, said.line, note.midi_number, said.length))
        })
        .collect()
}

/// Where each piece the first scene's clip says starts, in whole notes, and its place among the pieces.
fn starts_and_pieces(set: &Setlist) -> Vec<(Rational, u16)> {
    lines_said(set).iter().map(|(start, line, ..)| (*start, *line)).collect()
}

/// How each piece the first scene's clip says is fitted to its time.
fn fits_said(set: &Setlist) -> Vec<LineFit> {
    let clip = first_clip(set, TRACK);
    clip.lines.iter().map(|cue| cue.said.fit).collect()
}

/// The lines the first scene's clip says.
fn lines_said(set: &Setlist) -> Vec<(Rational, u16, i64, Rational)> {
    lines_of(&first_clip(set, TRACK))
}

/// The line each written-out play of each scene starts its clip with, in the song's order.
fn first_line_of_each_play(set: &Setlist) -> Vec<Option<u16>> {
    let song = set.song(spec::SONG).expect("the song");
    let track = track_id(song, TRACK);
    let grid = rendered(set);
    let first_line = |clip: &FinishedClip| lines_of(clip).first().map(|(_, line, ..)| *line);
    grid.rows.iter().map(|row| row.clip_of(track).and_then(first_line)).collect()
}

fn bars(count: i128) -> Rational {
    Rational::new(BAR.0, BAR.1) * Rational::whole(count)
}

/// Bars a pattern lasts: one or two.
const ONE_BAR: usize = 1;
const TWO_BARS: usize = 2;

#[test]
fn a_line_spans_its_whole_pattern() {
    let degrees = first_beats(&[Some(ROOT); TWO_BARS]);
    let said = lines_said(&Played::once(&degrees, &COUNTDOWN).set());
    let first_line = 0;
    assert_eq!(said.len(), 1, "one pass says one line");
    let (start, line, _, length) = said[0];
    assert_eq!((start, line, length), (Rational::ZERO, first_line, bars(TWO_BARS as i128)));
}

#[test]
fn each_pass_says_the_next_line_and_the_lines_start_over() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let played = Played { clip_repeat: FOUR_TIMES, ..Played::once(&degrees, &COUNTDOWN) };
    let said: Vec<(Rational, u16)> =
        lines_said(&played.set()).iter().map(|(start, line, ..)| (*start, *line)).collect();
    let expected: Vec<(Rational, u16)> = (0..FOUR_TIMES as usize)
        .map(|pass| (bars(pass as i128), (pass % COUNTDOWN.len()) as u16))
        .collect();
    assert_eq!(said, expected);
}

#[test]
fn a_scenes_repeat_says_the_next_line() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let played =
        Played { clip_repeat: TWICE, scene_repeat: TWICE, ..Played::once(&degrees, &COUNTDOWN) };
    let (first_play, repeat) = (0, 2);
    assert_eq!(first_line_of_each_play(&played.set()), vec![Some(first_play), Some(repeat)]);
}

#[test]
fn a_scene_launched_afresh_says_the_first_line() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let two_scenes = 2;
    let played =
        Played { scene_repeat: TWICE, scenes: two_scenes, ..Played::once(&degrees, &COUNTDOWN) };
    let (first_play, repeat, next_scene) = (0, 1, 0);
    let expected = vec![Some(first_play), Some(repeat), Some(next_scene)];
    assert_eq!(first_line_of_each_play(&played.set()), expected);
}

/// A line too long for its pass is still given the pass alone, which the voice squeezes it into.
#[test]
fn a_long_line_is_given_its_pass_to_be_squeezed_into() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let long = ["a line far too long to be said in the one bar the pattern lasts at any pace"];
    let said = lines_said(&Played::once(&degrees, &long).set());
    let lengths: Vec<Rational> = said.iter().map(|(.., length)| *length).collect();
    assert_eq!(lengths, vec![bars(ONE_BAR as i128)]);
}

#[test]
fn a_busy_melody_says_one_line_a_pass() {
    let every_step = vec![Some(ROOT); BAR_STEPS * TWO_BARS];
    let starts: Vec<Rational> = lines_said(&Played::once(&every_step, &COUNTDOWN).set())
        .iter()
        .map(|(start, ..)| *start)
        .collect();
    assert_eq!(starts, vec![Rational::ZERO]);
}

#[test]
fn a_line_takes_the_pitch_of_its_passes_first_note() {
    let pitch_of = |degree: i64| {
        let degrees = first_beats(&[Some(degree), None]);
        lines_said(&Played::once(&degrees, &COUNTDOWN).set()).first().map(|(_, _, pitch, _)| *pitch)
    };
    assert_ne!(pitch_of(FIFTH), pitch_of(ROOT), "a line takes its note's pitch");
}

#[test]
fn a_pattern_with_no_words_says_no_line() {
    let degrees = first_beats(&[Some(ROOT); TWO_BARS]);
    assert!(lines_said(&Played::once(&degrees, &[]).set()).is_empty());
}

/// Only Speech says Words: the same pattern through a General MIDI instrument says none.
#[test]
fn an_instrument_other_than_speech_says_no_line() {
    let degrees = first_beats(&[Some(ROOT); TWO_BARS]);
    let instrument = Instrument::general_midi(None).expect("an instrument");
    let set = Played { instrument, ..Played::once(&degrees, &COUNTDOWN) }.set();
    assert!(lines_said(&set).is_empty());
}

/// How many words the countdown's three lines hold: "Count from three", "Then two", "Then one".
const COUNTDOWN_WORDS: usize = 7;

/// The step a piece starts on, in whole notes.
fn step(place: usize) -> Rational {
    Rational::new(STEP_SIZE.0, STEP_SIZE.1) * Rational::whole(place as i128)
}

#[test]
fn under_note_trigger_each_note_says_the_next_word_at_its_own_speed() {
    let degrees = [Some(ROOT), None, Some(FIFTH), Some(ROOT)];
    let set = Played::spoken(&degrees, &COUNTDOWN, SpeechCue::EachNote).set();
    let (first, second, third) = (0, 1, 2);
    let (first_note, second_note, third_note) = (0, 2, 3);
    let expected =
        vec![(step(first_note), first), (step(second_note), second), (step(third_note), third)];
    assert_eq!(starts_and_pieces(&set), expected, "a word at each note, none at the rest");
    assert_eq!(fits_said(&set), vec![LineFit::Natural; expected.len()], "never squeezed");
}

#[test]
fn under_note_trigger_a_words_pitch_is_its_notes() {
    let degrees = [Some(ROOT), Some(FIFTH)];
    let set = Played::spoken(&degrees, &COUNTDOWN, SpeechCue::EachNote).set();
    let pitches: Vec<i64> = lines_said(&set).iter().map(|(_, _, pitch, _)| *pitch).collect();
    assert_eq!(pitches.len(), degrees.len());
    assert_ne!(pitches[0], pitches[1], "each word takes its own note's pitch");
}

#[test]
fn under_note_trigger_the_words_carry_on_over_passes_and_start_over() {
    let degrees = vec![Some(ROOT); BAR_STEPS];
    let played =
        Played { clip_repeat: TWICE, ..Played::spoken(&degrees, &COUNTDOWN, SpeechCue::EachNote) };
    let pieces: Vec<u16> = starts_and_pieces(&played.set()).iter().map(|(_, line)| *line).collect();
    let expected: Vec<u16> =
        (0..BAR_STEPS * TWICE as usize).map(|note| (note % COUNTDOWN_WORDS) as u16).collect();
    assert_eq!(
        pieces, expected,
        "the second pass goes on from the fifth word, and the eighth note starts over"
    );
}

#[test]
fn under_note_trigger_a_scenes_repeat_goes_on_and_a_scene_launched_afresh_says_the_first_word() {
    let degrees = vec![Some(ROOT); BAR_STEPS];
    let two_scenes = 2;
    let played = Played {
        scene_repeat: TWICE,
        scenes: two_scenes,
        ..Played::spoken(&degrees, &COUNTDOWN, SpeechCue::EachNote)
    };
    let (first_play, repeat, next_scene) = (0, BAR_STEPS as u16, 0);
    let expected = vec![Some(first_play), Some(repeat), Some(next_scene)];
    assert_eq!(first_line_of_each_play(&played.set()), expected);
}

/// A groove of quarter-note cells moving every second quarter later by half a quarter, and its name.
const SWING_CELLS: [i64; 2] = [0, 50];
const SWING: &str = "quarter swing";

/// The set with its song playing the swing groove.
fn swung(mut set: Setlist) -> Setlist {
    let quarter = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let groove = Groove::of_cells(&SWING_CELLS, quarter).expect("the groove");
    set.add_item(SetSectionWords::GROOVES, SWING, Item::Groove(groove)).expect("the groove");
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::GROOVE, Some(SWING.to_string())).expect("the groove just added");
    set
}

/// Where each piece the first scene's clip says is heard, in whole notes, as playback sends it.
fn heard_starts(set: &Setlist) -> Vec<Rational> {
    lines_said(set).iter().map(|(start, ..)| *start).collect()
}

#[test]
fn under_note_trigger_a_word_starts_where_the_groove_moves_its_note() {
    let degrees = [Some(ROOT), Some(ROOT)];
    let set = swung(Played::spoken(&degrees, &COUNTDOWN, SpeechCue::EachNote).set());
    let (first_note, swung_note, halves) = (0, 1, 2);
    let half_a_step = step(swung_note) / Rational::whole(halves);
    assert_eq!(heard_starts(&set), vec![step(first_note), step(swung_note) + half_a_step]);
}

/// A pattern of three steps, whose second pass starts on the fourth step, which the swing moves.
const THREE_STEPS: usize = 3;

#[test]
fn with_note_trigger_off_a_line_starts_at_its_pass_whatever_the_groove() {
    let three_steps = [Some(ROOT); THREE_STEPS];
    let played = Played {
        clip_repeat: TWICE,
        ..Played::spoken(&three_steps, &COUNTDOWN, SpeechCue::EachPass)
    };
    let set = swung(played.set());
    assert_eq!(
        heard_starts(&set),
        vec![step(0), step(THREE_STEPS)],
        "the second pass starts on a swung step"
    );
}

#[test]
fn with_note_trigger_off_speech_says_one_line_a_pass_squeezed_into_it() {
    let every_step = vec![Some(ROOT); BAR_STEPS];
    let played = Played {
        clip_repeat: TWICE,
        ..Played::spoken(&every_step, &COUNTDOWN, SpeechCue::EachPass)
    };
    let set = played.set();
    let (first, second) = (0, 1);
    assert_eq!(
        starts_and_pieces(&set),
        vec![(Rational::ZERO, first), (bars(ONE_BAR as i128), second)]
    );
    assert_eq!(fits_said(&set), vec![LineFit::Squeezed; TWICE as usize]);
}

/// A countdown, other lines than the test's own.
const OTHER_LINES: [&str; 1] = ["Lift off now"];

/// The samples a set's WAV export holds, as the export plays its song from the tests' seed.
fn exported(set: Setlist) -> Vec<f64> {
    let grid = rendered(&set);
    let document = Document::new(set, None);
    render_song(&SongToRender::new(&document, &grid, TEST_SEED), &ExportProgress::default())
        .expect("the song exports")
        .samples
}

/// Through a WAV export, Speech says a pattern's Words: the countdown is heard, the same pattern with no Words is
/// silent, and other lines are heard otherwise.
#[test]
fn a_wav_export_says_a_patterns_words_through_speech() {
    let degrees = first_beats(&[Some(ROOT); TWO_BARS]);
    let said =
        |words: &[&str]| exported(Played::spoken(&degrees, words, SpeechCue::EachPass).set());
    let countdown = said(&COUNTDOWN);
    assert!(countdown.iter().any(|sample| *sample != 0.0), "the countdown is heard");
    assert!(said(&[]).iter().all(|sample| *sample == 0.0), "no Words says nothing");
    assert_ne!(countdown, said(&OTHER_LINES), "other lines are heard otherwise");
}

/// A tempo twice the one an instrument starts at, how long a bar lasts at it, and how long after its bar a squeezed
/// line may still be dying away, in seconds.
const FAST_TEMPO: i128 = 240;
const FAST_BAR_SECONDS: f64 = 1.0;
const DYING_AWAY_SECONDS: f64 = 0.25;
/// The most of its loudest sample a line that has ended may still sound.
const MOST_RINGING: f64 = 0.01;

/// The loudest sample of a sound.
fn loudest_of(samples: &[f64]) -> f64 {
    samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

/// A line too long for its bar at the song's start is squeezed into the bar as long as the song's own tempo makes it,
/// in a WAV export as in playing the song: the instrument is told the tempo before the line starts.
#[test]
fn a_wav_export_squeezes_its_first_line_into_a_bar_of_the_songs_tempo() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let mut set = Played::once(&degrees, &["a line far too long to be said in the one bar"]).set();
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::TEMPO, Some(Rational::whole(FAST_TEMPO))).expect("a fast tempo");
    let grid = rendered(&set);
    let sound = render_song(
        &SongToRender::new(&Document::new(set, None), &grid, TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("the song exports");
    let bar_ends = ((FAST_BAR_SECONDS + DYING_AWAY_SECONDS) * f64::from(sound.rate)) as usize;
    let (in_the_bar, after) = sound.samples.split_at(sound.samples.len().min(bar_ends * STEREO));
    let (said, ringing) = (loudest_of(in_the_bar), loudest_of(after));
    assert!(ringing < MOST_RINGING * said, "{ringing} after the bar, {said} in it");
}

/// A new pattern on a Speech track is heard before any Words are typed: it says the line that counts, all of it over
/// the pass, or under Note trigger a word on each note and over again after the last.
#[test]
fn a_new_pattern_through_speech_says_a_line_that_counts() {
    let degrees = [Some(ROOT); BAR_STEPS * TWO_BARS];
    let new_pattern = |cue: SpeechCue| {
        let mut pattern = pattern_of(&degrees, &[]);
        pattern.unset(&WORDS);
        song_of_pattern(pattern, TrackType::Normal, speech(cue))
    };
    let counting = Played::spoken(&degrees, &[MSG_DEFAULT_WORDS], SpeechCue::EachPass).set();
    let heard = exported(new_pattern(SpeechCue::EachPass));
    assert!(heard.iter().any(|sample| *sample != 0.0), "it is heard");
    assert_eq!(heard, exported(counting), "saying the line that counts");
    let words = MSG_DEFAULT_WORDS.split_whitespace().count();
    let expected: Vec<(Rational, u16)> =
        (0..degrees.len()).map(|note| (step(note), (note % words) as u16)).collect();
    assert_eq!(starts_and_pieces(&new_pattern(SpeechCue::EachNote)), expected);
}
