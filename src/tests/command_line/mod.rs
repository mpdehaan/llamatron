// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line's export, run as a person runs it: `llamatron SET --to KIND`.

use std::path::{Path, PathBuf};
use std::process::Command;

use llamatron_exporters::constants::export_kinds;
use llamatron_midi::midi_file;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::choices::constants::visualizers;
use llamatron_strings::{cli, errors};
use llamatron_tests::{from_top, set_path, test_names};

/// The brace that opens a template's first field.
const FIELD_OPENING: char = '{';

/// A set of one song, the learning demo of scales, from the top folder.
fn scale_set() -> PathBuf {
    from_top("examples/learning/04_scale.yml")
}

/// Where the project's tools keep their working files.
const WORKING_FOLDER: &str = "/tmp/claude/llamatron/command_line_tests";

/// A fresh folder for one test's exports, under the project's folder for working files, emptied first.
fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(WORKING_FOLDER).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

/// The --out folder is made where it doesn't exist, and --song finds its song without regard to case.
#[test]
fn an_export_makes_its_out_folder_and_finds_its_song_by_any_case() {
    let folder = fresh_folder(test_names::OUT_AND_SONG).join(test_names::NOT_MADE_YET);
    let song_in_capitals = "SCALE";
    let run = Command::new(env!("CARGO_BIN_EXE_llamatron-tests"))
        .arg(scale_set())
        .args(["--to", file_format::InstrumentKind::MIDI, "--song", song_in_capitals, "--out"])
        .arg(&folder)
        .output()
        .expect("llamatron runs");
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let written: Vec<PathBuf> = std::fs::read_dir(&folder)
        .expect("the folder was made")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    assert_eq!(written.len(), 1, "{written:?}");
}

/// What the program says on its error stream for some arguments, and whether it succeeded.
fn ran(arguments: &[&str]) -> (bool, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_llamatron-tests"))
        .args(arguments)
        .output()
        .expect("llamatron runs");
    (run.status.success(), String::from_utf8_lossy(&run.stderr).to_string())
}

/// A visualizer the program has no mode for is refused, naming the modes it has; a launch option with --to is refused.
#[test]
fn launch_options_are_checked_before_anything_opens() {
    let set = scale_set();
    let set = set.to_str().expect("a path of text");
    let (worked, said) = ran(&[set, "--visualizer", test_names::NO_SUCH_MODE]);
    assert!(!worked && said.contains(visualizers::LAVA_LAMP), "{said}");
    let (worked, said) = ran(&[set, "--to", file_format::InstrumentKind::MIDI, "--autoplay"]);
    assert!(!worked && said.contains("--autoplay"), "{said}");
}

/// The sound outputs are listed on any computer, one with no sound card included, which lists none.
#[test]
fn the_sound_outputs_are_listed_on_any_computer() {
    let (worked, said) = ran(&["--list-audio-outputs"]);
    assert!(worked, "{said}");
}

/// A set of two FluidSynth pianos, the first panned to 20%, the second never panned.
fn panned_set() -> PathBuf {
    set_path("exporting/panned_fluidsynth.yml")
}

/// The General MIDI file places a panned instrument's track with CC 10 at its start, 20% as 25 of 127, on its own
/// channel; a track whose instrument never set its Pan sends no CC 10.
#[test]
fn a_general_midi_export_sends_each_panned_instruments_pan() {
    let folder = fresh_folder(test_names::PANNED_GM);
    let run = Command::new(env!("CARGO_BIN_EXE_llamatron-tests"))
        .arg(panned_set())
        .args(["--to", export_kinds::GM, "--out"])
        .arg(&folder)
        .output()
        .expect("llamatron runs");
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let file = std::fs::read_dir(&folder)
        .expect("the folder was made")
        .map(|entry| entry.expect("an entry").path())
        .find(|path| path.extension().is_some_and(|extension| extension == test_names::MID))
        .expect("a MIDI file");
    let bytes = std::fs::read(file).expect("the MIDI file reads back");
    let control_change = 0xb0u8;
    let pan_control = 10u8;
    let (left_channel, middle_channel) = (0u8, 1u8);
    let twenty_percent = 25u8;
    let (pair_bytes, message_bytes) = (2, 3);
    let sends = |channel: u8| {
        bytes.windows(pair_bytes).any(|pair| pair == [control_change | channel, pan_control])
    };
    assert!(bytes
        .windows(message_bytes)
        .any(|three| three == [control_change | left_channel, pan_control, twenty_percent]));
    assert!(!sends(middle_channel));
}

/// A soloed track plays alone, in an export as in real time: the multitrack MIDI file of a song whose left track is
/// soloed holds the tempo track and that one track, where the same song unsoloed holds both.
#[test]
fn a_soloed_track_is_exported_alone() {
    let tracks_in = |set: &str, folder: &str| {
        let folder = fresh_folder(folder);
        let run = Command::new(env!("CARGO_BIN_EXE_llamatron-tests"))
            .arg(set_path(set))
            .args(["--to", file_format::InstrumentKind::MIDI, "--out"])
            .arg(&folder)
            .output()
            .expect("llamatron runs");
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let file = std::fs::read_dir(&folder)
            .expect("the folder")
            .next()
            .expect("a file")
            .expect("an entry")
            .path();
        let bytes = std::fs::read(file).expect("the MIDI file reads back");
        bytes
            .windows(midi_file::CHUNK_ID_BYTES)
            .filter(|four| *four == midi_file::TRACK_CHUNK)
            .count()
    };
    let (tempo_and_one, tempo_and_two) = (2, 3);
    assert_eq!(tracks_in("exporting/soloed_fluidsynth.yml", test_names::SOLOED), tempo_and_one);
    assert_eq!(tracks_in("exporting/panned_fluidsynth.yml", test_names::UNSOLOED), tempo_and_two);
}

/// The option that exports a set holding what cannot be used.
const FORCE: &str = "--force";

/// What llamatron says of a set exported as MIDI into a folder, with the options given besides.
fn exported(set: &Path, folder: &Path, options: &[&str]) -> std::process::Output {
    let kind = file_format::InstrumentKind::MIDI;
    Command::new(env!("CARGO_BIN_EXE_llamatron-tests"))
        .arg(set)
        .args(["--to", kind, "--replace", "--out"])
        .arg(folder)
        .args(options)
        .output()
        .expect("llamatron runs")
}

/// A set holding a value that cannot be used, or a generator of a kind there is no generator for, is refused for export,
/// the change it would make listed, until --force exports it with the change made; the set file is not changed.
#[test]
fn a_set_that_opens_changed_exports_only_with_force() {
    let folder = fresh_folder(test_names::FORCE);
    let sets = ["opening/velocity_too_loud.yml", "opening/generator_of_unknown_kind.yml"];
    let would = before_fields(cli::MSG_CLI_WOULD_CHANGE);
    for name in sets {
        let set = set_path(name);
        let before = std::fs::read_to_string(&set).expect("the set reads");
        let refused = exported(&set, &folder, &[]);
        assert!(!refused.status.success(), "{name}");
        let said = String::from_utf8_lossy(&refused.stderr);
        assert!(said.contains(would) && said.contains(FORCE), "{said}");
        let forced = exported(&set, &folder, &[FORCE]);
        let said = String::from_utf8_lossy(&forced.stderr);
        assert!(forced.status.success(), "{said}");
        let after = std::fs::read_to_string(&set).expect("the set reads");
        assert_eq!(after, before, "{name}");
    }
}

/// --template builds the Ableton Live set from the Live set named, and a template that cannot be read is refused,
/// naming it.
#[test]
fn template_builds_the_live_set_from_the_set_named() {
    let folder = fresh_folder(test_names::TEMPLATE);
    let set = set_path("pages/clip_of_two_patterns.yml");
    let template = from_top("src/exporters/templates/live12.als");
    let export = |template: &Path| {
        Command::new(env!("CARGO_BIN_EXE_llamatron-tests"))
            .arg(&set)
            .args(["--to", export_kinds::ABLETON, "--replace", "--out"])
            .arg(&folder)
            .arg("--template")
            .arg(template)
            .output()
            .expect("llamatron runs")
    };
    let built = export(&template);
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let missing = folder.join("no_such_template.als");
    let refused = export(&missing);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("no_such_template.als"));
}

/// A template's text before its first field, which a refusal it fills starts with.
fn before_fields(template: &str) -> &str {
    template.split(FIELD_OPENING).next().expect("the text's start")
}

/// A take's routes are refused before anything opens: a channel list that does not name one for each track, a list
/// with no port to play out of, a port no MIDI output's name holds, and routes with no set.
#[test]
fn a_takes_routes_are_checked_before_anything_opens() {
    let set = set_path("launch/two_track_take.yml");
    let set = set.to_str().expect("a path of text");
    let one_channel = "1";
    let both_channels = "1,2";
    let no_such_port = "no port is called this";
    let (worked, said) =
        ran(&[set, "--midi-port", no_such_port, "--track-assign", one_channel, "--list-routes"]);
    assert!(!worked && said.contains(before_fields(errors::ERR_TRACK_ASSIGN_COUNT)), "{said}");
    let (worked, said) = ran(&[set, "--track-assign", both_channels, "--list-routes"]);
    assert!(!worked && said.contains(errors::ERR_ROUTES_NEED_PORT), "{said}");
    let (worked, said) = ran(&[set, "--midi-port", no_such_port, "--list-routes"]);
    assert!(!worked && said.contains(before_fields(errors::ERR_NO_PORT_HOLDS)), "{said}");
    let (worked, said) = ran(&["--midi-port", no_such_port, "--list-routes"]);
    assert!(!worked && said.contains(cli::ERR_CLI_LAUNCH_NEEDS_SET), "{said}");
}
