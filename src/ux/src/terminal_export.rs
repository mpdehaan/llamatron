// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set exported from a terminal, as the command line's `--to` asks: each song through the session, how far it has got
//! on one line written again and again, a line for each song written, and Ctrl+C cancelling it.

use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

use llamatron_exporters::error::ExportError;
use llamatron_exporters::set_export::SetExport;
use llamatron_playback::realtime::sound_output::choose_sound_output;
use llamatron_session::exporting::EndedExport;
use llamatron_session::set_session::SetSession;
use llamatron_strings::messages::MSG_EXPORT_CANCELLED;

use crate::error::UiError;

/// How often the terminal shows the progress of the export under way, and looks whether Ctrl+C was pressed.
const PROGRESS_STEP: Duration = Duration::from_millis(50);
/// What tells a terminal to go back to the line's start and erase the line.
const ERASE_LINE: &str = "\r\x1b[2K";

/// Where an export from a terminal writes: a line for each song; how far a song has got, none where that would fill a
/// log; and whether Ctrl+C was pressed.
pub struct UiTerminal<'a> {
    pub lines: &'a mut dyn Write,
    pub progress: Option<&'a mut dyn Write>,
    pub is_interrupted: &'a dyn Fn() -> bool,
}

impl<'a> UiTerminal<'a> {
    /// The terminal the program was started in, the run's MIDI sent to the computer's outputs, so that a cancel silences
    /// the notes stuck there.
    pub fn new(
        lines: &'a mut dyn Write,
        progress: Option<&'a mut dyn Write>,
        is_interrupted: &'a dyn Fn() -> bool,
    ) -> UiTerminal<'a> {
        choose_sound_output(None);
        UiTerminal { lines, progress, is_interrupted }
    }

    /// Write a text in place of the progress shown, where progress is shown.
    fn show_progress(&mut self, text: &str) -> Result<(), ExportError> {
        if let Some(progress) = self.progress.as_mut() {
            write!(progress, "{ERASE_LINE}{text}")?;
            progress.flush()?;
        }
        Ok(())
    }

    /// Write the line of a song written.
    fn write_line(&mut self, line: &str) -> Result<(), ExportError> {
        writeln!(self.lines, "{line}")?;
        Ok(())
    }

    /// Export every song of the set, in the set's order; refused where a song cannot be exported, and once Ctrl+C has
    /// cancelled it, the files of the songs before that one staying.
    pub fn export(&mut self, export: &SetExport) -> Result<(), UiError> {
        let (document, folder) = export.open()?;
        let songs: Vec<String> =
            document.setlist().song_names().into_iter().map(str::to_string).collect();
        let mut session = SetSession::new(document);
        for song in &songs {
            session.document.select_song(song);
            let target = export.kind.target_in(&session.document, &folder);
            let ended = match session.write_export(export.kind, &target) {
                Some(ended) => ended,
                None => self.follow(&mut session, |percent| export.progress_line(song, percent))?,
            };
            self.write_line(&export.written_line(song, &ended.written?))?;
        }
        Ok(())
    }

    /// Show how far the export under way has got until it ends: what came of it; refused once Ctrl+C has cancelled it.
    fn follow(
        &mut self,
        session: &mut SetSession,
        line: impl Fn(i64) -> String,
    ) -> Result<EndedExport, UiError> {
        let mut shown = None;
        loop {
            if (self.is_interrupted)() {
                session.cancel_export();
            }
            if let Some(ended) = session.tick_export() {
                self.show_progress("")?;
                return Ok(ended);
            }
            let Some(progress) = session.export_progress() else {
                session.end_export();
                self.show_progress("")?;
                return Err(UiError::new(MSG_EXPORT_CANCELLED.to_string()));
            };
            if shown.replace(progress.percent()) != Some(progress.percent()) {
                self.show_progress(&line(progress.percent()))?;
            }
            sleep(PROGRESS_STEP);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::{Path, PathBuf};

    use llamatron_exporters::constants::export_kinds::ExportKind;
    use llamatron_exporters::set_export::SetExport;
    use llamatron_math::Rational;

    use super::{UiTerminal, ERASE_LINE};
    use crate::testing::constants::{
        EXPORTS_FOLDER, INTERRUPTED_FOLDER, TERMINAL_FOLDER, TEST_SET, WINDOW_TESTS_FOLDER,
    };

    const LINE_END: char = '\n';
    /// How often an export is looked at before Ctrl+C is pressed: once it plays the song, which takes seconds.
    const LOOKS_BEFORE_INTERRUPT: usize = 10;
    /// The fewest percentages a person sees between an export's start and its end.
    const FEWEST_SHOWN: usize = 5;

    /// What a terminal shows of an export: its lines, each text its progress shows in place of the one before, and why
    /// it was refused, where it was.
    struct UiShownExport {
        lines: String,
        progress: Vec<String>,
        ended: Result<(), String>,
    }

    /// The tests' set exported as WAV into an empty folder, which is given back, in a terminal.
    fn exported(way: &str, is_interrupted: &dyn Fn() -> bool) -> (UiShownExport, PathBuf) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(WINDOW_TESTS_FOLDER)
            .join(EXPORTS_FOLDER)
            .join(way);
        // The folder may not be there yet.
        let _ = std::fs::remove_dir_all(&folder);
        let (set, kind) = (TEST_SET.into(), ExportKind::Wav);
        let export = SetExport { set, kind, folder: Some(folder.clone()), replace: false };
        let (mut lines, mut progress) = (Vec::new(), Vec::new());
        let mut terminal =
            UiTerminal { lines: &mut lines, progress: Some(&mut progress), is_interrupted };
        let ended = terminal.export(&export).map_err(|refused| refused.to_string());
        let [lines, progress] = [lines, progress]
            .map(|written| String::from_utf8(written).expect("a terminal is sent text"));
        let progress = progress.split(ERASE_LINE).skip(1).map(str::to_string).collect();
        (UiShownExport { lines, progress, ended }, folder)
    }

    /// The percentage a text of the progress ends with.
    fn percent(text: &str) -> u32 {
        let number = text.rsplit(' ').next().and_then(|word| word.strip_suffix('%'));
        let percent = Rational::parse_whole(number.expect("a percent sign at its end"));
        percent.expect("a percentage at its end")
    }

    /// The progress is a percentage written again and again on one line, rising, and erased at the end; then a line says
    /// where the song went.
    #[test]
    fn a_wav_export_in_a_terminal_shows_a_percentage_on_one_line_and_then_where_the_file_is() {
        let (shown, folder) = exported(TERMINAL_FOLDER, &|| false);
        assert_eq!(shown.ended, Ok(()));
        let (last, texts) = shown.progress.split_last().expect("progress is shown");
        assert!(last.is_empty(), "the progress is erased: {last}");
        assert!(
            texts.iter().all(|text| !text.contains(LINE_END)),
            "it stays on one line: {texts:?}"
        );
        let percents: Vec<u32> = texts.iter().map(|text| percent(text)).collect();
        assert!(percents.is_sorted_by(|before, after| before < after), "{percents:?}");
        assert!(percents.len() >= FEWEST_SHOWN, "{percents:?}");
        let written = std::fs::read_dir(&folder).expect("the folder reads").count();
        assert_eq!((shown.lines.lines().count(), written), (1, 1), "{}", shown.lines);
    }

    /// Ctrl+C cancels the export: it is refused as cancelled, the progress erased, with no line and no file.
    #[test]
    fn ctrl_c_cancels_a_wav_export_in_a_terminal_and_leaves_no_file() {
        let looks = Cell::new(0);
        let is_interrupted = || {
            looks.set(looks.get() + 1);
            looks.get() > LOOKS_BEFORE_INTERRUPT
        };
        let (shown, folder) = exported(INTERRUPTED_FOLDER, &is_interrupted);
        assert_eq!(shown.ended, Err("export cancelled".to_string()));
        assert_eq!(shown.progress.last().map(String::as_str), Some(""));
        assert_eq!(shown.lines, "");
        let left = std::fs::read_dir(&folder).expect("the folder reads").count();
        assert_eq!(left, 0, "no file and no part of one is left");
    }
}
