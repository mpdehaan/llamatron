// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The comparison steps a set is put through, from loading it to its WAV and its screens, and their answers.

use std::fmt::Write;

use llamatron_checks::command_line::MISUSED;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_model::file::data::json::json;
use llamatron_model::file::data::loading::load;
use llamatron_model::objects::generators::constants::generators;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::SongToRender;

use super::edits::{edits_of, pattern_edits_of};
use super::import::imported;
use super::players::players;
use super::renders::{exported_live, exported_midi, rendered_songs, timelines};
use super::DOES_NOT_APPLY;
use crate::constants::commands;
use crate::digests::sha512_hex;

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
        Err(StepError::Refused(problem)) => {
            let _ = writeln!(err, "{path}: {problem}");
            1
        }
        Err(StepError::DoesNotApply) => DOES_NOT_APPLY,
        Err(StepError::Unknown) => {
            let _ = writeln!(err, "no step called ({command})");
            MISUSED
        }
    }
}

/// Why a step gave no answer: the set refused, or no step has the name.
pub(super) enum StepError {
    Refused(String),
    /// The step is not one for this set.
    DoesNotApply,
    Unknown,
}

impl From<String> for StepError {
    fn from(problem: String) -> StepError {
        StepError::Refused(problem)
    }
}

impl From<llamatron_document::error::DocumentError> for StepError {
    fn from(problem: llamatron_document::error::DocumentError) -> StepError {
        StepError::Refused(problem.into_message())
    }
}

impl From<llamatron_exporters::error::ExportError> for StepError {
    fn from(problem: llamatron_exporters::error::ExportError) -> StepError {
        StepError::Refused(problem.into_message())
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
pub(super) fn answer_of(command: &str, path: &str, text: &str) -> Result<String, StepError> {
    use llamatron_model::file::writing::dump_file_layout;
    let loaded = || load(text).map_err(|problem| problem.0);
    match command {
        commands::LOAD => Ok(line(&json(&loaded()?))),
        commands::LAYOUT => Ok(dump_file_layout(&loaded()?)),
        commands::MIGRATE => {
            let (moved, _) = llamatron_model::file::migrations::migrated(loaded()?);
            let objects =
                llamatron_model::file::layout::as_object_layout(&moved).map_err(|problem| {
                    format!(
                        "{}: {}",
                        problem.section,
                        problem.problem.error.into_message()
                    )
                })?;
            Ok(dump_file_layout(
                &llamatron_model::file::layout::as_file_layout(&objects),
            ))
        }
        commands::PATTERN_EDITS => Ok(line(&pattern_edits_of(&setlist_of(text)?))),
        commands::EDITS => Ok(line(&edits_of(&setlist_of(text)?))),
        commands::SAVE => {
            let data = setlist_of(text)?.to_data();
            Ok(dump_file_layout(
                &llamatron_model::file::layout::as_file_layout(&data),
            ))
        }
        commands::IMPORT => Ok(line(&imported(path, text)?)),
        generators::PLAYER => Ok(line(&players(&setlist_of(text)?).map_err(render_refusal)?)),
        commands::TIMELINE => Ok(line(
            &timelines(&setlist_of(text)?).map_err(render_refusal)?,
        )),
        commands::LIVE => Ok(line(
            &exported_live(&setlist_of(text)?).map_err(render_refusal)?,
        )),
        commands::MIDI => {
            let stem = std::path::Path::new(path)
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            Ok(line(
                &exported_midi(&setlist_of(text)?, &stem).map_err(render_refusal)?,
            ))
        }
        commands::RENDER => Ok(line(
            &rendered_songs(&setlist_of(text)?).map_err(render_refusal)?,
        )),
        commands::WAV => built_in_wav(path),
        _ => Err(StepError::Unknown),
    }
}
/// Locked while the WAV step exports one set, so that the sets' exports wait for each other.
static WAV_EXPORTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The digest of the WAV export of a set's current song, where every track that sounds plays on the built-in synths,
/// whose sound is the same on every computer; a song with a FluidSynth track, or none on the built-in synths, is not
/// one for the step.
pub(super) fn built_in_wav(path: &str) -> Result<String, StepError> {
    use llamatron_playback::offline;
    let document = llamatron_document::Document::open(std::path::Path::new(path))?;
    let has_fluidsynth_tracks = !offline::fluidsynth_tracks(&document).is_empty();
    if has_fluidsynth_tracks || offline::built_in_tracks(&document).is_empty() {
        return Err(StepError::DoesNotApply);
    }
    let grid = llamatron_engine::realizer::SongRealizer::new(
        document.setlist(),
        document.song(),
        Some(COMPARISON_SEED),
    )
    .render()
    .map_err(render_refusal)?;
    let written = std::env::temp_dir().join(format!(
        "llamatron-helper-{}-{}.wav",
        std::process::id(),
        wav_count()
    ));
    // The step's sets run side by side, and an export refuses to start while another runs in the process.
    let one_at_a_time = WAV_EXPORTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let exported = llamatron_exporters::wav::export(
        &SongToRender::new(&document, &grid, COMPARISON_SEED),
        &written,
        &ExportProgress::default(),
    );
    drop(one_at_a_time);
    let bytes = exported.map_err(StepError::from).and_then(|()| {
        std::fs::read(&written).map_err(|problem| StepError::Refused(problem.to_string()))
    });
    // The file is the temporary folder's to clear where it cannot be removed.
    let _ = std::fs::remove_file(&written);
    Ok(sha512_hex(&bytes?))
}

/// A count of the WAV files this process has written, so that each has a name of its own.
pub(super) fn wav_count() -> usize {
    static WRITTEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    WRITTEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
