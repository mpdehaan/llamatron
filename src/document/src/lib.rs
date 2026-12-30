// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's open set, the document: the set being edited, with its file, its current song, its undo history, what
//! its random edits draw from and the global settings it is edited under, through which every change of the set passes.

pub mod error;
pub mod file_replacing;
pub mod folder;
pub mod global_file;
pub mod history;
pub mod saving;
#[cfg(any(test, feature = "testing"))]
#[expect(clippy::expect_used, reason = "a test set that cannot be read fails the test reading it")]
pub mod testing;
pub mod typed_path;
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
use llamatron_model::objects::midi_devices::operations::SavedDevice;
use llamatron_model::objects::setlist::new_set::new_set;
use llamatron_model::objects::setlist::{self, ReadSet, Setlist};
use llamatron_model::objects::song::Song;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, messages, named};

use crate::error::DocumentError;
use crate::file_replacing::replace_file;
use crate::global_file::GlobalFile;
use crate::history::{renamed_items, History, Renames, Snapshot};

pub struct Document {
    setlist: Setlist,
    path: Option<PathBuf>,
    dirty: bool,
    /// Whether the set had unsaved changes as the last gesture began.
    was_dirty_before_gesture: bool,
    /// The global settings as the last gesture began.
    global_before_gesture: GlobalSettings,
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
    /// What an edit that shuffles or randomizes, such as a manipulation, draws from.
    random: MersenneTwister,
    /// The global settings the set is edited under, with their file, which no undo step and no save of the set touches.
    global: GlobalFile,
}

/// The next revision of any set the program holds, none the same as another's.
fn next_revision() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A copy of the set, of the global settings beside it and of its current song, which a change is made on, and the MIDI
/// device that the change saved, where it saved one.
struct SetCopy {
    setlist: Setlist,
    global: GlobalSettings,
    song: String,
    saved_device: Option<SavedDevice>,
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
    copy.saved_device = scope.saved_device().cloned();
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
            was_dirty_before_gesture: false,
            global_before_gesture: GlobalSettings::default(),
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

    /// The set as it is now is what the file at a path contains, and that file is its own from now on; a gesture going on
    /// ends.
    fn set_saved_at(&mut self, path: &Path) {
        self.end_gesture();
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
    pub fn is_own_file(&self, path: &Path) -> bool {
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
            self.end_gesture();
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

    /// Change the set and every step of its undo history alike, making no undo step, so that Undo and Redo never take
    /// the change back, as a plugin's own settings changed in its window (3989 B); a change that leaves the set as it
    /// was leaves its unsaved changes as they were, and one that changes it marks it unsaved (3955 A).
    pub fn change_in_every_step(&mut self, change: impl Fn(&mut Setlist)) {
        let before = self.setlist.clone();
        change(&mut self.setlist);
        if self.setlist == before {
            return;
        }
        for step in self.history.copies_mut() {
            change(&mut step.set);
        }
        self.dirty = true;
        self.was_dirty_before_gesture = true;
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
    /// leaves its unsaved changes as they were (3090 A). The tracks of every undo step follow a MIDI device saved too,
    /// since the devices have no undo. What the change answers is given back.
    pub fn change_whole_set<T, E>(
        &mut self,
        change: impl FnOnce(&mut EditScope<'_>, &mut MersenneTwister) -> Result<T, E>,
    ) -> Result<T, E> {
        let (answered, changed) = change_copy(self.copy(), change, &mut self.random)?;
        if let Some(device) = &changed.saved_device {
            self.history.copies_mut().for_each(|step| device.follow_in(&mut step.set));
        }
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
            saved_device: None,
        }
    }

    /// The set as it is now in a document of its own, under the same file name, current song and global settings, for
    /// what reads it while this one is edited; its undo history starts empty.
    pub fn to_copy(&self) -> Document {
        self.copy_place_to(Document::new(self.setlist.clone(), self.path.clone()))
    }

    /// Another set in a document of its own, with no file, on this one's current song and under its global settings.
    pub fn copy_with_set(&self, setlist: Setlist) -> Document {
        self.copy_place_to(Document::new(setlist, None))
    }

    /// Another document, on this one's current song and under its global settings.
    fn copy_place_to(&self, mut other: Document) -> Document {
        other.select_song(&self.current);
        other.copy_global_file_from(self);
        other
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

    /// Record an edit made as one undo step; whether it made one. In a gesture, which records its own step as it ends,
    /// only whether the set has unsaved changes is worked out again.
    pub fn record_edit(&mut self) -> bool {
        if self.history.is_in_gesture() {
            self.dirty = self.is_dirty_in_gesture();
            return false;
        }
        self.history.record(self.snapshot(), PartialEq::eq)
    }

    /// Whether the set has unsaved changes in a gesture: where the gesture has it back as it began, those it had then;
    /// else where it is not as its file has it.
    fn is_dirty_in_gesture(&self) -> bool {
        if self.setlist == self.history.current().set {
            self.was_dirty_before_gesture
        } else {
            self.setlist != self.clean
        }
    }

    /// Begin a gesture, such as digits typed or a drag, whose edits are one undo step, recorded once as it ends.
    pub fn begin_gesture(&mut self) {
        self.end_gesture();
        self.history.begin_gesture();
        self.was_dirty_before_gesture = self.dirty;
        self.global_before_gesture = self.global.settings().clone();
    }

    /// End the gesture going on, where one is: its edits are one undo step, or none where they leave the set as it was
    /// before them.
    pub fn end_gesture(&mut self) {
        if self.history.is_in_gesture() {
            self.history.record(self.snapshot(), PartialEq::eq);
            self.history.end_gesture(PartialEq::eq);
        }
    }

    /// Put the set and the global settings back as they were before the gesture going on, which continues; nothing where
    /// none goes on.
    pub fn revert_gesture(&mut self) {
        if self.history.is_in_gesture() {
            let before = self.history.current().clone();
            self.setlist = before.set;
            self.current = before.song;
            self.dirty = self.was_dirty_before_gesture;
            *self.global.settings_mut() = self.global_before_gesture.clone();
            self.revision = next_revision();
        }
    }

    /// Whether a gesture is going on.
    pub fn is_in_gesture(&self) -> bool {
        self.history.is_in_gesture()
    }

    /// Go back a step; the items it renamed, none where there is no step.
    pub fn undo(&mut self) -> Option<Renames> {
        self.end_gesture();
        let leaving = self.snapshot();
        let arriving = self.history.undo()?.clone();
        Some(self.restore(&leaving, arriving))
    }

    /// Go forward again a step undone; the items it renamed, none where there is no such step.
    pub fn redo(&mut self) -> Option<Renames> {
        self.end_gesture();
        let leaving = self.snapshot();
        let arriving = self.history.redo()?.clone();
        Some(self.restore(&leaving, arriving))
    }

    fn restore(&mut self, leaving: &Snapshot, arriving: Snapshot) -> Renames {
        let renames = renamed_items(leaving, &arriving);
        self.setlist = arriving.set;
        self.revision = next_revision();
        self.current = if self.setlist.song(&arriving.song).is_some() {
            arriving.song
        } else {
            self.setlist.song_names().first().map(|name| name.to_string()).unwrap_or_default()
        };
        self.dirty = self.setlist != self.clean;
        renames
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
    use llamatron_core::editing::described::HasSettings as _;
    use llamatron_model::addresses::addressed::AddressedObject as _;
    use llamatron_model::addresses::TrackRef;
    use llamatron_model::objects::global::midi_input::AUDITION_VELOCITY;
    use llamatron_model::objects::instrument::owner::InstrumentOwner;
    use llamatron_model::objects::instrument::{Instrument, PLUGIN};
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

    /// A gesture put back to where it began leaves the global settings as they were, too.
    #[test]
    fn a_gesture_put_back_leaves_the_global_settings_as_they_were() {
        let mut document = Document::new_set().expect("a new set");
        let before = document.global().clone();
        document.begin_gesture();
        let changed =
            document.change_whole_set(|edited, _| edited.global.set(&AUDITION_VELOCITY, None));
        assert!(changed.is_ok(), "the keyboard's own velocity is taken");
        assert_ne!(document.global(), &before);
        document.revert_gesture();
        assert_eq!(document.global(), &before);
    }

    /// What a change in every step saves on the first track's instrument.
    const SAVED: &str = "saved in its window";

    /// A new set whose first track was muted as one undo step, then its instrument changed in every step; the set, the
    /// track, its instrument's key and the undo steps there were before the change.
    fn muted_then_changed_in_every_step() -> (Document, TrackRef, String, u64) {
        let mut document = Document::new_set().expect("a new set");
        let id = document.song().track_ids()[0];
        let track = TrackRef { id };
        let key = InstrumentOwner { song: document.current_song_name(), track: id }.key();
        let muted = Some(Data::Bool(true));
        assert!(document
            .change_whole_set(|edited, _| track.write(edited, MUTE.id(), muted))
            .is_ok());
        assert!(document.record_edit());
        let steps = document.undo_step_count();
        document.change_in_every_step(|setlist| {
            let save =
                |instrument: &mut Instrument| instrument.set(&PLUGIN, Some(SAVED.to_string()));
            assert!(setlist.change_instrument(&key, save).is_ok());
        });
        (document, track, key, steps)
    }

    /// A change made in every step, as a plugin's own settings are saved, makes no undo step, marks the set unsaved,
    /// and stays through Undo and Redo, which take back only the edit before it (3989 B, 3955 A).
    #[test]
    fn a_change_in_every_step_stays_through_undo_and_redo_and_is_unsaved() {
        let (mut document, track, key, steps) = muted_then_changed_in_every_step();
        assert_eq!(document.undo_step_count(), steps, "no undo step");
        assert!(document.is_dirty(), "the set has unsaved changes");
        let plugin = |document: &Document| document.setlist().instrument(&key)?.own(&PLUGIN);
        assert!(document.undo().is_some());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), None, "the edit is taken back");
        assert_eq!(plugin(&document).as_deref(), Some(SAVED), "the change stays after Undo");
        assert!(document.redo().is_some());
        assert_eq!(plugin(&document).as_deref(), Some(SAVED), "and after Redo");
    }
}
