// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The current song exported: a kind written from its notes at once, and a kind made by playing it on a thread of its
//! own, its progress in a dialog until it ends or a person cancels it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use llamatron_core::editing::refused::Refused;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_exporters::error::ExportError;
use llamatron_exporters::running_export::RunningExport;
use llamatron_playback::clock::clock;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::realtime::heard_inputs::has_heard_inputs;
use llamatron_playback::song_recording::export_action;
use llamatron_strings::errors::ERR_CANT_EXPORT_TITLE;
use llamatron_strings::messages::{
    MSG_EXPORTED, MSG_EXPORT_CANCELLED, MSG_EXPORT_LINE, MSG_EXPORT_TITLE,
};
use llamatron_strings::{fill, named};

use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;

/// The whole of an export, in percent.
pub const WHOLE_PERCENT: i64 = 100;

/// An export under way: its kind, what it does, whether it records the song as it is heard, the folder it goes to, and
/// its thread.
pub(crate) struct ExportUnderWay {
    kind: ExportKind,
    action: String,
    is_recorded: bool,
    folder: PathBuf,
    running: RunningExport,
}

impl ExportUnderWay {
    /// How far it has got, as its dialog shows it.
    fn shown(&self) -> ProgressDialog {
        ProgressDialog::new(self.kind, &self.action, self.running.progress())
    }
}

/// An export that has ended: its kind, the folder it went to, and the path a person is shown for it, or why it was not
/// written.
pub struct EndedExport {
    kind: ExportKind,
    folder: PathBuf,
    pub written: Result<PathBuf, ExportError>,
}

impl EndedExport {
    /// What the window says of it: the kind and the folder it went to, or its refusal.
    pub fn into_status(self) -> Result<String, Refused> {
        let EndedExport { kind, folder, written } = self;
        let folder = folder.display().to_string();
        let words = [(fill::KIND, kind.word().into()), (fill::PATH, folder.as_str().into())];
        written
            .map(|_| named(MSG_EXPORTED, &words))
            .map_err(|problem| Refused::shown(ERR_CANT_EXPORT_TITLE, vec![problem.into_message()]))
    }
}

/// How far an export has got, as its dialog shows it: its kind, what it does, the whole seconds of its sound that are
/// made and that there are, none before that is known, and the share made in whole percent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressDialog {
    kind: ExportKind,
    action: String,
    done: u64,
    length: Option<u64>,
    percent: i64,
}

impl ProgressDialog {
    fn new(kind: ExportKind, action: &str, progress: &ExportProgress) -> ProgressDialog {
        let (done, length) = (progress.done(), progress.length());
        ProgressDialog {
            kind,
            action: action.to_string(),
            done: done.as_secs(),
            length: length.as_ref().map(Duration::as_secs),
            percent: length.map_or(0, |length| percent_of(done, length)),
        }
    }

    pub fn title(&self) -> String {
        named(MSG_EXPORT_TITLE, &[(fill::KIND, self.kind.label().into())])
    }

    /// The line over the bar: what the export does, how much of the sound is made, and how much there is.
    pub fn line(&self) -> String {
        let shown = |seconds: Option<u64>| clock(seconds.map(|seconds| seconds as f64));
        let length = shown(self.length);
        // As wide as the length, so that the line does not move as the time grows a digit.
        let done = format!("{:>width$}", shown(Some(self.done)), width = length.len());
        let words = [
            (fill::ACTION, self.action.as_str().into()),
            (fill::CLOCK, done.as_str().into()),
            (fill::LENGTH, length.as_str().into()),
        ];
        named(MSG_EXPORT_LINE, &words)
    }

    /// The share of the sound that is made, in percent.
    pub fn percent(&self) -> i64 {
        self.percent
    }
}

/// How much of a length is done, in whole percent.
fn percent_of(done: Duration, length: Duration) -> i64 {
    let share = done.as_secs_f64() / length.as_secs_f64();
    (share * WHOLE_PERCENT as f64) as i64
}

impl SetSession {
    /// Write the current song's export of a kind into a folder, a file there written over and not asked about again in
    /// this session: what came of it; none for a file of sound, whose export continues on its own thread with its
    /// progress in a dialog, until `tick_export` gives what came of it. A song recorded as it is heard has the sound
    /// output, the audio inputs and the MIDI devices to itself until its export has ended.
    pub fn write_export(&mut self, kind: ExportKind, folder: &Path) -> Option<EndedExport> {
        self.overwritten_exports.extend(kind.existing(&self.document, folder));
        let ended = |written| Some(EndedExport { kind, folder: folder.to_path_buf(), written });
        if !kind.is_sound() {
            return ended(kind.write(&self.document, folder, &ExportProgress::default()));
        }
        let is_recorded = has_heard_inputs(&self.document);
        if is_recorded {
            self.playback.close();
        }
        let cancelled = self.export.take().map(|export| export.running);
        match RunningExport::start(kind, &self.document, folder, cancelled) {
            Ok(running) => {
                let action = export_action(&self.document);
                let folder = folder.to_path_buf();
                let export = ExportUnderWay { kind, action, is_recorded, folder, running };
                self.open_dialog(OpenDialog::Progress(export.shown()));
                self.export = Some(export);
                None
            }
            Err(problem) => ended(Err(problem)),
        }
    }

    /// The progress of the export under way; none where none is, or it was cancelled.
    pub fn export_progress(&self) -> Option<ProgressDialog> {
        let export = self.export.as_ref()?;
        (!export.running.progress().is_cancelled()).then(|| export.shown())
    }

    /// Whether an export records the song as it is heard, or was cancelled as it did and has not yet ended.
    pub(crate) fn is_recording_song(&self) -> bool {
        self.export.as_ref().is_some_and(|export| export.is_recorded)
    }

    /// Whether an export is under way, or was cancelled and has not yet ended.
    pub fn has_export(&self) -> bool {
        self.export.is_some()
    }

    /// Show how far the export under way has got, in its dialog, opened again once another dialog over it has closed;
    /// and, once it has ended, close the dialog and give what came of it. A cancelled export says nothing more.
    pub fn tick_export(&mut self) -> Option<EndedExport> {
        if let Some(progress) = self.export_progress() {
            let is_free = self.dialog.is_none() && self.prompt.is_none();
            if is_free || self.shown_progress().is_some() {
                self.dialog = Some(OpenDialog::Progress(progress));
            }
        }
        let ExportUnderWay { kind, folder, running, .. } =
            self.export.take_if(|export| export.running.has_ended())?;
        if running.progress().is_cancelled() {
            return None;
        }
        if self.shown_progress().is_some() {
            self.close_dialog();
        }
        Some(EndedExport { kind, folder, written: running.wait() })
    }

    /// The progress the dialog open shows, where it is an export's.
    pub fn shown_progress(&self) -> Option<&ProgressDialog> {
        match &self.dialog {
            Some(OpenDialog::Progress(progress)) => Some(progress),
            _ => None,
        }
    }

    /// Cancel the export under way, which then writes no file, close its dialog, and silence every note as the
    /// emergency stop does; nothing where its file is written already, or it was cancelled before.
    pub fn cancel_export(&mut self) {
        let Some(export) = &self.export else { return };
        if !export.running.progress().cancel() {
            return;
        }
        if self.shown_progress().is_some() {
            self.close_dialog();
        }
        self.silence();
        self.tell(MSG_EXPORT_CANCELLED.to_string());
    }

    /// Cancel the export under way and wait for it to end, so that a program that quits leaves no part of its file.
    pub fn end_export(&mut self) {
        self.cancel_export();
        if let Some(export) = self.export.take() {
            // Its file is written, or it is cancelled, which is told already.
            let _ = export.running.wait();
        }
    }
}
