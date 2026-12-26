// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An export written on a thread of its own, from a copy of the set, while what started it goes on, shows how far it has
//! got and can cancel it.

use std::path::{Path, PathBuf};
use std::thread::{Builder, JoinHandle};

use llamatron_document::Document;
use llamatron_playback::export_progress::ExportProgress;

use crate::constants::export_kinds::ExportKind;
use crate::error::ExportError;

/// The name of the thread an export is written on.
const THREAD_NAME: &str = "llamatron export";

/// An export under way: how far it has got, and its thread.
pub struct RunningExport {
    progress: ExportProgress,
    thread: JoinHandle<Result<PathBuf, ExportError>>,
}

impl RunningExport {
    /// Start writing the current song's export of a kind into a folder, from a copy of the set as it is now, once an
    /// export cancelled before it has ended; refused where the system cannot start its thread.
    pub fn start(
        kind: ExportKind,
        document: &Document,
        folder: &Path,
        cancelled: Option<RunningExport>,
    ) -> Result<RunningExport, ExportError> {
        let progress = ExportProgress::default();
        let (copy, folder, shown) = (document.to_copy(), folder.to_path_buf(), progress.clone());
        let thread = Builder::new().name(THREAD_NAME.to_string()).spawn(move || {
            if let Some(cancelled) = cancelled {
                // What a cancelled export says of itself is not told.
                let _ = cancelled.thread.join();
            }
            kind.write(&copy, &folder, &shown)
        })?;
        Ok(RunningExport { progress, thread })
    }

    pub fn progress(&self) -> &ExportProgress {
        &self.progress
    }

    /// Whether its thread has ended, its file written or not.
    pub fn has_ended(&self) -> bool {
        self.thread.is_finished()
    }

    /// Wait for the export to end: the path a person is shown for it, or why it was not written.
    pub fn wait(self) -> Result<PathBuf, ExportError> {
        self.thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }
}
