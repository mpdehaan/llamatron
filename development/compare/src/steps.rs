// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The comparison steps a set is put through, from loading it to its WAV and its screens, and their answers.

use std::fmt::Write;
use std::process::ExitCode;

use llamatron_exporters::names::export_kinds;
use llamatron_model::file::data::json::json;
use llamatron_model::file::data::loading::load;
use llamatron_model::file::names::file_format;
use llamatron_model::objects::generators::names::generator_names;
use llamatron_tracker::page_core::app::{SMALL_HEIGHT, SMALL_WIDTH};

use super::edits::{edits_of, pattern_edits_of};
use super::import::imported;
use super::players::players;
use super::renders::{exported_live, exported_midi, rendered_songs, timelines};
use super::tour::toured;
use super::{
    DOES_NOT_APPLY, HEIGHT_PLACE, KEYS_PLACE, MISUSED, OUT_PLACE, PLAYED_SECONDS, RENDER_SEED,
    SECONDS_PLACE, TICK_MILLISECONDS, WIDTH_PLACE,
};
use crate::names::command_names;

/// Put one set through one step, writing what the step prints into out and what went wrong into err; the code the step
/// ends with, 0 where it went well.
pub(super) fn run_step(command: &str, path: &str, out: &mut String, err: &mut String) -> u8 {
    // A MIDI file is read as bytes by the step that imports it.
    let read = if path.ends_with(".mid") {
        Ok(String::new())
    } else {
        std::fs::read_to_string(path)
    };
    let text = match read {
        Ok(text) => text,
        Err(problem) => {
            let _ = writeln!(err, "{path}: {problem}");
            return 1;
        }
    };
    match answer_of(command, path, &text) {
        Ok(answer) => {
            out.push_str(&answer);
            0
        }
        Err(StepProblem::Refused(problem)) => {
            let _ = writeln!(err, "{path}: {problem}");
            1
        }
        Err(StepProblem::DoesNotApply) => DOES_NOT_APPLY,
        Err(StepProblem::Unknown) => {
            let _ = writeln!(err, "no step called ({command})");
            MISUSED
        }
    }
}

/// Why a step gave no answer: the set refused, or no step has the name.
pub(super) enum StepProblem {
    Refused(String),
    /// The step is not one for this set.
    DoesNotApply,
    Unknown,
}

impl From<String> for StepProblem {
    fn from(problem: String) -> StepProblem {
        StepProblem::Refused(problem)
    }
}

/// A set read, or why it could not be.
pub(super) fn setlist_of(text: &str) -> Result<llamatron_model::objects::setlist::Setlist, String> {
    llamatron_model::objects::setlist::Setlist::read_text(text).map_err(|problem| problem.message)
}

/// Why a render refused.
pub(super) fn render_refusal(error: llamatron_engine::error::RenderError) -> String {
    match error {
        llamatron_engine::error::RenderError::Refused(problem) => problem,
    }
}

/// A line of an answer, ended as a line is.
pub(super) fn line(text: &str) -> String {
    format!("{text}\n")
}

/// What a step answers for a set's text, as the comparison reads it.
pub(super) fn answer_of(command: &str, path: &str, text: &str) -> Result<String, StepProblem> {
    use llamatron_model::file::writing::dump_file_layout;
    let loaded = || load(text).map_err(|problem| problem.0);
    match command {
        command_names::LOAD => Ok(line(&json(&loaded()?))),
        command_names::LAYOUT => Ok(dump_file_layout(&loaded()?)),
        command_names::MIGRATE => {
            let (moved, _) = llamatron_model::file::migrations::migrated(loaded()?);
            let objects = llamatron_model::file::layout::as_object_layout(&moved)
                .map_err(|problem| format!("{}: {}", problem.section, problem.problem.message))?;
            Ok(dump_file_layout(
                &llamatron_model::file::layout::as_file_layout(&objects),
            ))
        }
        command_names::PATTERN_EDITS => Ok(line(&pattern_edits_of(&setlist_of(text)?))),
        command_names::EDITS => Ok(line(&edits_of(&setlist_of(text)?))),
        command_names::SAVE => {
            let data = setlist_of(text)?.to_data();
            Ok(dump_file_layout(
                &llamatron_model::file::layout::as_file_layout(&data),
            ))
        }
        command_names::IMPORT => Ok(line(&imported(path, text)?)),
        generator_names::PLAYER => Ok(line(&players(&setlist_of(text)?).map_err(render_refusal)?)),
        command_names::TIMELINE => Ok(line(
            &timelines(&setlist_of(text)?).map_err(render_refusal)?,
        )),
        file_format::OctaveLabels::LIVE => Ok(line(
            &exported_live(&setlist_of(text)?).map_err(render_refusal)?,
        )),
        file_format::InstrumentKind::MIDI => {
            let stem = std::path::Path::new(path)
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            Ok(line(
                &exported_midi(&setlist_of(text)?, &stem).map_err(render_refusal)?,
            ))
        }
        command_names::RENDER => Ok(line(
            &rendered_songs(&setlist_of(text)?).map_err(render_refusal)?,
        )),
        export_kinds::WAV => built_in_wav(path),
        _ => Err(StepProblem::Unknown),
    }
}
/// The digest of the WAV export of a set's current song, where every track that sounds plays on the built-in synths,
/// whose sound is the same on every computer; a song with a FluidSynth track, or none on the built-in synths, is not
/// one for the step.
pub(super) fn built_in_wav(path: &str) -> Result<String, StepProblem> {
    use llamatron_tracker::playback::wav;
    let document = llamatron_tracker::document::Document::open(std::path::Path::new(path))?;
    if !wav::fluidsynth_tracks(&document).is_empty() || wav::built_in_tracks(&document).is_empty() {
        return Err(StepProblem::DoesNotApply);
    }
    let grid = llamatron_engine::realizer::SongRealizer::new(
        document.setlist(),
        document.song(),
        Some(RENDER_SEED),
    )
    .render()
    .map_err(render_refusal)?;
    let written = std::env::temp_dir().join(format!(
        "llamatron-compare-{}-{}.wav",
        std::process::id(),
        wav_count()
    ));
    let exported = wav::export(&document, &grid, &written);
    let bytes =
        exported.and_then(|()| std::fs::read(&written).map_err(|problem| problem.to_string()));
    // The file is the temporary folder's to clear where it cannot be removed.
    let _ = std::fs::remove_file(&written);
    let digest: String = llamatron_math::sha512::sha512(&bytes?)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(digest)
}

/// A count of the WAV files this process has written, so that each has a name of its own.
pub(super) fn wav_count() -> usize {
    static WRITTEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    WRITTEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Play a set's current song's first scene in real time through its instruments for a few seconds, for checking the
/// sender with a loopback audio device (LLAMATRON_AUDIO_DEVICE) that a check records.
pub(super) fn play_set(path: &str, arguments: &[String]) -> ExitCode {
    let seconds: f64 = arguments
        .get(SECONDS_PLACE)
        .and_then(|text| text.parse().ok())
        .unwrap_or(PLAYED_SECONDS);
    let played = llamatron_tracker::document::Document::open(std::path::Path::new(path)).and_then(
        |document| {
            let mut transport =
                llamatron_tracker::playback::realtime::transport::Transport::default();
            transport.play_scene(&document, 0)?;
            let started = std::time::Instant::now();
            while started.elapsed().as_secs_f64() < seconds {
                transport.tick(&document);
                std::thread::sleep(std::time::Duration::from_millis(TICK_MILLISECONDS));
            }
            transport.close();
            Ok(())
        },
    );
    match played {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{path}: {problem}");
            ExitCode::from(1)
        }
    }
}

/// Export a set's current song to a WAV file, as Ctrl+X does, for checking the built-in synths and FluidSynth.
pub(super) fn wav_of_set(path: &str, arguments: &[String]) -> ExitCode {
    let Some(out) = arguments.get(OUT_PLACE) else {
        eprintln!("usage: llamatron-compare wav SET OUT.wav");
        return ExitCode::from(MISUSED);
    };
    let exported = llamatron_tracker::document::Document::open(std::path::Path::new(path))
        .and_then(|document| {
            let grid = llamatron_engine::realizer::SongRealizer::new(
                document.setlist(),
                document.song(),
                Some(RENDER_SEED),
            )
            .render()
            .map_err(|problem| format!("{problem:?}"))?;
            llamatron_tracker::playback::wav::export(&document, &grid, std::path::Path::new(out))
        });
    match exported {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{path}: {problem}");
            ExitCode::from(1)
        }
    }
}

/// Print the screen a set shows after a run of keys, at a size, as the screens comparison reads it.
pub(super) fn screens_of_set(path: &str, arguments: &[String]) -> ExitCode {
    let (Some(keys), Some(width), Some(height)) = (
        arguments.get(KEYS_PLACE),
        arguments.get(WIDTH_PLACE),
        arguments.get(HEIGHT_PLACE),
    ) else {
        eprintln!("usage: llamatron-compare screens SET KEYS WIDTH HEIGHT");
        return ExitCode::from(MISUSED);
    };
    match toured(
        path,
        keys,
        width.parse().unwrap_or(SMALL_WIDTH),
        height.parse().unwrap_or(SMALL_HEIGHT),
    ) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{path}: {problem}");
            ExitCode::from(1)
        }
    }
}
