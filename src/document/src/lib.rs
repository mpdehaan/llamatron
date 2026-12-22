// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's open set, the document: the set being edited, with its file, its current song, its undo history, what
//! its random edits draw from and the global settings it is edited under, through which every change of the set passes.

pub mod error;
pub mod file_replacing;
pub mod global_file;
pub mod history;
pub mod saving;
#[cfg(any(test, feature = "testing"))]
#[expect(clippy::expect_used, reason = "a test set that cannot be read fails the test reading it")]
pub mod testing;
pub mod whole_pattern;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::migrations::Conversion;
use llamatron_model::file::version::PROGRAM_VERSION;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::setlist::new_set::new_set;
use llamatron_model::objects::setlist::{self, ReadSet, Setlist};
use llamatron_model::objects::song::Song;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, messages, named};

use crate::error::DocumentError;
use crate::file_replacing::replace_file;
use crate::global_file::GlobalFile;
use crate::history::{describe_change, renamed_items, GestureStart, History, Renames, Snapshot};

/// What an undo or a redo did: what it changed, as its message says it, and the items it renamed.
pub struct HistoryStep {
    pub what: String,
    pub renames: Renames,
}

pub struct Document {
    setlist: Setlist,
    path: Option<PathBuf>,
    dirty: bool,
    current: String,
    history: History<Snapshot>,
    /// The set as it was opened or last saved, to tell whether it has unsaved changes.
    clean: Setlist,
    /// The same without the version, or None if there is no file. Used to notice that something
    /// else changed the file.
    saved: Option<Data>,
    /// What the set is at, told apart from every other set's, so that what was worked out from it is known to stand
    /// until it changes, even where another set is opened in its place.
    revision: u64,
    /// What an edit that shuffles or randomizes, such as a munge, draws from.
    random: MersenneTwister,
    /// The global settings the set is edited under, with their file, which no undo step and no save of the set touches.
    global: GlobalFile,
}

/// The next revision of any set the program holds, none the same as another's.
fn next_revision() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A copy of the set, of the global settings beside it and of the song it stands on, which a change is made on.
struct SetCopy {
    setlist: Setlist,
    global: GlobalSettings,
    song: String,
}

/// A change made on a copy of a set, drawing from a random source: what the change answers, and the copy changed, its
/// song following the song's own rename or deletion; or its refusal.
fn change_copy<T, E>(
    mut copy: SetCopy,
    change: impl FnOnce(&mut EditScope<'_>, &mut MersenneTwister) -> Result<T, E>,
    random: &mut MersenneTwister,
) -> Result<(T, SetCopy), E> {
    let mut scope = EditScope::new(&mut copy.setlist, &mut copy.global, copy.song);
    let answered = change(&mut scope, random)?;
    copy.song = scope.song;
    Ok((answered, copy))
}

impl Document {
    pub fn new(setlist: Setlist, path: Option<PathBuf>) -> Document {
        let current = setlist.song_names().first().map(|name| name.to_string()).unwrap_or_default();
        let clean = setlist.clone();
        let saved = path.as_ref().map(|_| without_version(&clean.to_data()));
        let history = History::new(Snapshot { set: clean.clone(), song: current.clone() });
        Document {
            setlist,
            path,
            dirty: false,
            current,
            history,
            clean,
            saved,
            revision: next_revision(),
            random: MersenneTwister::unseeded(),
            global: GlobalFile::default(),
        }
    }

    pub fn new_set() -> Result<Document, DocumentError> {
        Ok(Document::new(new_set()?, None))
    }

    pub fn file_text(&self) -> String {
        text_of_set(&self.setlist)
    }

    pub fn save(&mut self, path: &Path) -> Result<(), DocumentError> {
        if self.file_is_protected(Some(path)) {
            let words = [(fill::PATH, path.display().to_string().as_str().into())];
            return Err(DocumentError::new(named(errors::ERR_FILE_PROTECTED, &words)));
        }
        write_set_text(&self.file_text(), path)?;
        self.set_saved_at(path);
        Ok(())
    }

    /// The set as it stands is what the file at a path holds, and that file is its own from now on.
    fn set_saved_at(&mut self, path: &Path) {
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.clean = self.setlist.clone();
        self.saved = Some(without_version(&self.clean.to_data()));
    }

    /// Whether the file at a path, the set's own where none is given, is there and is the set's own protected one.
    pub fn file_is_protected(&self, path: Option<&Path>) -> bool {
        let path = path.or(self.path.as_deref());
        self.setlist.get(&setlist::PROTECTED)
            && path.is_some_and(|path| path.exists() && self.is_own_file(path))
    }

    /// Whether a path names the set's own file, however either is written.
    fn is_own_file(&self, path: &Path) -> bool {
        let is_same = |own: &Path| match (own.canonicalize(), path.canonicalize()) {
            (Ok(own), Ok(path)) => own == path,
            _ => own == path,
        };
        self.path.as_deref().is_some_and(is_same)
    }

    /// The set's file read again, with what converting it changed; none where there is none, or it does not read.
    fn read_own_file(&self) -> Option<ReadSet> {
        let text = std::fs::read_to_string(self.path.as_ref()?).ok()?;
        Setlist::read_text_with_conversion(&text).ok()
    }

    /// Whether the set's file holds the set as it stands, in the layout of today.
    pub fn file_holds_set(&self) -> bool {
        let is_same = |set: &Setlist| {
            without_version(&set.to_data()) == without_version(&self.setlist.to_data())
        };
        self.read_own_file().is_some_and(|read| !read.conversion.moved && is_same(&read.setlist))
    }

    pub fn mark_saved_if_file_matches(&mut self) -> bool {
        let holds = self.file_holds_set();
        if holds {
            self.dirty = false;
        }
        holds
    }

    /// A file that cannot be read counts as changed, so that saving asks first.
    pub fn file_changed_elsewhere(&self) -> bool {
        let Some(path) = self.path.as_ref() else {
            return false;
        };
        if !path.exists() {
            return false;
        }
        self.read_own_file().map(|read| without_version(&read.setlist.to_data())) != self.saved
    }

    /// A set opened with the note an older file's conversion gives; a converted set counts as unsaved.
    pub fn open_with_note(path: &Path) -> Result<LoadedDocument, DocumentError> {
        let text = std::fs::read_to_string(path)?;
        let read = Setlist::read_text_with_conversion(&text)?;
        let note = conversion_note(&read.conversion);
        let mut document = Document::new(require_song(read.setlist)?, Some(path.to_path_buf()));
        document.dirty = note.is_some();
        Ok(LoadedDocument { document, note })
    }

    pub fn open(path: &Path) -> Result<Document, DocumentError> {
        let text = std::fs::read_to_string(path)?;
        let setlist = require_song(Setlist::read_text(&text)?)?;
        Ok(Document::new(setlist, Some(path.to_path_buf())))
    }

    pub fn setlist(&self) -> &Setlist {
        &self.setlist
    }

    #[expect(
        clippy::expect_used,
        reason = "the document's own methods keep the current song in the set"
    )]
    pub fn song(&self) -> &Song {
        self.setlist.song(&self.current).expect("the current song is always in the set")
    }

    pub fn current_song_name(&self) -> &str {
        &self.current
    }

    /// Turn to a song of the set, which is no edit: the next undo takes back the edit before it alone.
    pub fn select_song(&mut self, name: &str) {
        if self.setlist.song(name).is_some() {
            self.current = name.to_string();
            self.history.current_mut().song = name.to_string();
            self.revision = next_revision();
        }
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn file_name(&self) -> Option<String> {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().to_string())
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// What an edit that shuffles or randomizes draws from.
    pub fn random(&mut self) -> &mut MersenneTwister {
        &mut self.random
    }

    pub fn change_set(&mut self, change: impl FnOnce(&mut Setlist)) {
        change(&mut self.setlist);
        self.dirty = true;
        self.revision = next_revision();
    }

    /// The set as an address reads it, on the current song.
    #[expect(
        clippy::expect_used,
        reason = "the document's own methods keep the current song in the set"
    )]
    pub fn scope(&self) -> ReadScope<'_> {
        ReadScope::new(&self.setlist, self.global.settings(), &self.current)
            .expect("the current song is always in the set")
    }

    /// Changes the set on the current song, the change drawing from the random source edits draw from, the current song
    /// following its own rename or deletion; made whole on a copy of the set or not at all, so that a refusal partway
    /// through changes nothing and is given back, and a change that leaves the set and its current song as they were
    /// leaves its unsaved changes as they were (3090 A). What the change answers is given back.
    pub fn change_whole_set<T, E>(
        &mut self,
        change: impl FnOnce(&mut EditScope<'_>, &mut MersenneTwister) -> Result<T, E>,
    ) -> Result<T, E> {
        let (answered, changed) = change_copy(self.copy(), change, &mut self.random)?;
        if changed.setlist != self.setlist || changed.song != self.current {
            self.setlist = changed.setlist;
            self.current = changed.song;
            self.dirty = true;
            self.revision = next_revision();
        }
        if changed.global != *self.global.settings() {
            *self.global.settings_mut() = changed.global;
            self.revision = next_revision();
        }
        Ok(answered)
    }

    /// A copy of the set, the global settings and the current song, for a change to be made on.
    fn copy(&self) -> SetCopy {
        SetCopy {
            setlist: self.setlist.clone(),
            global: self.global.settings().clone(),
            song: self.current.clone(),
        }
    }

    /// The global settings every set is edited under.
    pub fn global(&self) -> &GlobalSettings {
        self.global.settings()
    }

    /// Take the global settings, and the file they are saved to, of another set the program held, such as the one this
    /// opens in place of, so that every set the program opens is edited under the same global settings.
    pub fn copy_global_file_from(&mut self, other: &Document) {
        self.global = other.global.clone();
        self.revision = next_revision();
    }

    /// Use the global settings of a file from now on, as the program's start reads them.
    pub fn use_global_file(&mut self, file: GlobalFile) {
        self.global = file;
        self.revision = next_revision();
    }

    /// Write the global settings to their file where an edit changed them since it was last written (3639 A).
    pub fn save_global_settings(&mut self) -> Result<(), DocumentError> {
        self.global.save_changes()
    }

    /// Whether a change could be made of the set on the current song: made on a copy of the set and of the random
    /// source, both then dropped, so that the set and what its edits draw next are left as they are; what the change
    /// answers, or its refusal, is given back.
    pub fn check_change<T, E>(
        &self,
        change: impl FnOnce(&mut EditScope<'_>, &mut MersenneTwister) -> Result<T, E>,
    ) -> Result<T, E> {
        let random = &mut self.random.clone();
        change_copy(self.copy(), change, random).map(|(answered, _)| answered)
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot { set: self.setlist.clone(), song: self.current.clone() }
    }

    pub fn record_edit(&mut self) -> bool {
        let continues = self.history.is_continuing();
        let recorded = self.history.record(self.snapshot(), PartialEq::eq);
        if continues {
            // The set may be back to what its file holds.
            self.dirty = self.setlist != self.clean;
        }
        recorded
    }

    /// The mark of a gesture, such as digits typed or a drag, starting now.
    pub fn gesture_start(&self) -> GestureStart {
        self.history.gesture_start()
    }

    /// Join the next edit to the gesture's one undo step, once the gesture has made one.
    pub fn continue_gesture(&mut self, start: GestureStart) {
        self.history.continue_gesture(start);
    }

    pub fn undo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.undo()?.clone();
        Some(self.restore(&leaving, arriving))
    }

    pub fn redo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.redo()?.clone();
        Some(self.restore(&leaving, arriving))
    }

    fn restore(&mut self, leaving: &Snapshot, arriving: Snapshot) -> HistoryStep {
        let what = describe_change(leaving, &arriving);
        let renames = renamed_items(leaving, &arriving);
        self.setlist = arriving.set;
        self.revision = next_revision();
        self.current = if self.setlist.song(&arriving.song).is_some() {
            arriving.song
        } else {
            self.setlist.song_names().first().map(|name| name.to_string()).unwrap_or_default()
        };
        self.dirty = self.setlist != self.clean;
        HistoryStep { what, renames }
    }
}

/// The text of a set's file, saying this version of the program wrote it.
fn text_of_set(set: &Setlist) -> String {
    use file_format::SetlistWords;
    let mut data = set.to_data();
    if let Data::Map(pairs) = &mut data {
        let version = Data::text(SetlistWords::VERSION);
        match pairs.iter_mut().find(|(key, _)| *key == version) {
            Some(pair) => pair.1 = Data::text(PROGRAM_VERSION),
            None => pairs.insert(0, (version, Data::text(PROGRAM_VERSION))),
        }
    }
    dump_file_layout(&as_file_layout(&data))
}

/// Write a set's text to a file, its folder made where there is none.
fn write_set_text(text: &str, path: &Path) -> Result<(), DocumentError> {
    if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        std::fs::create_dir_all(folder)?;
    }
    replace_file(path, text.as_bytes())?;
    Ok(())
}

/// Saving always updates the version, so it is left out when sets are compared.
fn without_version(data: &Data) -> Data {
    use file_format::SetlistWords;
    match data {
        Data::Map(pairs) => Data::Map(
            pairs
                .iter()
                .filter(|(key, _)| key.as_str() != Some(SetlistWords::VERSION))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

pub struct LoadedDocument {
    pub document: Document,
    pub note: Option<String>,
}

/// Refuses a set without songs, because every page works on the current one.
fn require_song(setlist: Setlist) -> Result<Setlist, DocumentError> {
    if setlist.song_names().is_empty() {
        return Err(DocumentError::new(errors::ERR_LAST_SONG.to_string()));
    }
    Ok(setlist)
}

fn conversion_note(conversion: &Conversion) -> Option<String> {
    conversion.moved.then(|| messages::MSG_CONVERTED.to_string())
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_model::addresses::addressed::AddressedObject as _;
    use llamatron_model::addresses::TrackRef;
    use llamatron_model::objects::track::MUTE;

    use super::Document;

    #[test]
    fn a_write_through_an_address_is_stored_refused_when_bad_and_taken_back_by_undo() {
        let mut document = Document::new_set().expect("a new set");
        let track = TrackRef { id: document.song().track_ids()[0] };
        let muted = Some(Data::Bool(true));
        assert!(document
            .change_whole_set(|edited, _| track.write(edited, MUTE.id(), muted))
            .is_ok());
        // A front end records each action a person takes as one step.
        assert!(document.record_edit());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), Some(Data::Bool(true)));
        // Any text, here Mute's own label, which Mute, a true or false, refuses.
        let bad = Some(Data::text(MUTE.label()));
        assert!(document
            .change_whole_set(|edited, _| track.write(edited, MUTE.id(), bad))
            .is_err());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), Some(Data::Bool(true)));
        assert!(document.undo().is_some());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), None);
    }
}
