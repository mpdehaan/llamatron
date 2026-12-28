// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How far an export of sound has got, and its cancel, shared by the thread that makes the sound and what shows it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// How an export ended: its file written, or cancelled with no file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportEnding {
    Finished,
    Cancelled,
}

/// What every copy of one export's progress shares: how long the sound is, once known; how much of it is made, in
/// nanoseconds; and how the export ended, which is set once, by whichever came first.
#[derive(Debug, Default)]
struct SharedProgress {
    length: OnceLock<Duration>,
    done: AtomicU64,
    ending: OnceLock<ExportEnding>,
}

/// One export's progress, as a time of its sound. Every copy is of the same export.
#[derive(Clone, Debug, Default)]
pub struct ExportProgress {
    shared: Arc<SharedProgress>,
}

impl ExportProgress {
    /// Say how long the sound is, before any of it is made.
    pub fn begin(&self, length: Duration) {
        // The length is said once an export; a second one changes nothing.
        let _ = self.shared.length.set(length);
    }

    /// Say how much of the sound is made.
    pub fn advance_to(&self, done: Duration) {
        let nanoseconds = u64::try_from(done.as_nanos()).unwrap_or(u64::MAX);
        self.shared.done.store(nanoseconds, Ordering::Relaxed);
    }

    /// How long the sound is; none before it is known.
    pub fn length(&self) -> Option<Duration> {
        self.shared.length.get().copied()
    }

    /// How much of the sound is made, never past its length.
    pub fn done(&self) -> Duration {
        let done = Duration::from_nanos(self.shared.done.load(Ordering::Relaxed));
        self.length().map_or(done, |length| done.min(length))
    }

    /// Cancel the export, which then writes no file: false where it had ended already, finished or cancelled.
    pub fn cancel(&self) -> bool {
        self.shared.ending.set(ExportEnding::Cancelled).is_ok()
    }

    /// Finish the export, just before its file is put in place: false where it was cancelled first, and no file may be
    /// written.
    pub fn finish(&self) -> bool {
        self.shared.ending.set(ExportEnding::Finished).is_ok()
    }

    /// Whether the export was cancelled before it finished.
    pub fn is_cancelled(&self) -> bool {
        self.shared.ending.get() == Some(&ExportEnding::Cancelled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An export's length, and a part of it.
    const LENGTH: Duration = Duration::from_secs(185);
    const PART: Duration = Duration::from_secs(72);

    #[test]
    fn a_cancelled_export_never_finishes_and_a_finished_one_is_never_cancelled() {
        let cancelled = ExportProgress::default();
        assert!(cancelled.cancel(), "it is cancelled while it is made");
        assert!(!cancelled.finish(), "no file is written once it is cancelled");
        assert!(cancelled.is_cancelled());
        let finished = ExportProgress::default();
        assert!(finished.finish(), "the file is written");
        assert!(!finished.cancel(), "a cancel after the file is written comes too late");
        assert!(!finished.is_cancelled());
    }

    #[test]
    fn every_copy_shows_how_much_is_made_and_never_more_than_the_length() {
        let making = ExportProgress::default();
        let showing = making.clone();
        assert_eq!((showing.done(), showing.length()), (Duration::ZERO, None));
        making.begin(LENGTH);
        making.advance_to(PART);
        assert_eq!((showing.done(), showing.length()), (PART, Some(LENGTH)));
        making.advance_to(LENGTH + PART);
        assert_eq!(showing.done(), LENGTH);
    }
}
