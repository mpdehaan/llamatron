// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set being edited, with its file, its current song and its history.

mod adding;
mod arrangement;
pub mod clips;
pub mod history;
pub mod listened_instrument;
pub mod named;
pub mod new_instrument;
pub mod new_set;
pub mod patterns;
pub mod settings;
pub mod uses;

use std::path::{Path, PathBuf};

use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_model::file::corrections::Correction;
use llamatron_model::file::data::Data;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::migrations::Conversion;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_names::{fill, page_names};
use llamatron_strings::{errors, messages, named};

use crate::document::history::{describe_change, renamed_items, History, Renames, Snapshot};
use crate::version::PROGRAM_VERSION;

pub enum HistoryStep {
    Taken { what: String, renames: Renames },
    Refused { what: String },
}

pub struct Document {
    setlist: Setlist,
    path: Option<PathBuf>,
    dirty: bool,
    current: String,
    history: History,
    clean: Data,
    /// The same without the version, or None if there is no file. Used to notice that something
    /// else changed the file.
    saved: Option<Data>,
    continues_last_step: bool,
    steps_made: u64,
    revision: u64,
}

impl Document {
    pub fn new(setlist: Setlist, path: Option<PathBuf>) -> Document {
        let current = setlist
            .song_names()
            .first()
            .map(|name| name.to_string())
            .unwrap_or_default();
        let clean = setlist.to_data();
        let saved = path.as_ref().map(|_| without_version(&clean));
        let history = History::new(Snapshot {
            data: clean.clone(),
            song: current.clone(),
        });
        Document {
            setlist,
            path,
            dirty: false,
            current,
            history,
            clean,
            saved,
            continues_last_step: false,
            steps_made: 0,
            revision: 0,
        }
    }

    pub fn new_set() -> Result<Document, String> {
        Ok(Document::new(new_set::new_set()?, None))
    }

    pub fn file_text(&self) -> String {
        use llamatron_names::file_format::SetlistSetting;
        let mut data = self.setlist.to_data();
        if let Data::Map(pairs) = &mut data {
            let version = Data::text(SetlistSetting::VERSION);
            match pairs.iter_mut().find(|(key, _)| *key == version) {
                Some(pair) => pair.1 = Data::text(PROGRAM_VERSION),
                None => pairs.insert(0, (version, Data::text(PROGRAM_VERSION))),
            }
        }
        let file = as_file_layout(&data);
        dump_file_layout(&file)
    }

    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        if self.file_is_protected(Some(path)) {
            let words = [(fill::PATH, path.display().to_string().as_str().into())];
            return Err(named(errors::ERR_FILE_PROTECTED, &words));
        }
        if let Some(folder) = path
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
        {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        std::fs::write(path, self.file_text()).map_err(|error| error.to_string())?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.clean = self.setlist.to_data();
        self.saved = Some(without_version(&self.clean));
        Ok(())
    }

    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        use llamatron_names::file_format::SetlistSetting;
        if self.is_protected() && self.path.as_deref().is_some_and(|own| own != path) {
            self.setlist.set_written(SetlistSetting::PROTECTED, None);
        }
        self.save(path)
    }

    fn is_protected(&self) -> bool {
        use llamatron_names::file_format::SetlistSetting;
        matches!(
            self.setlist.stored_value(SetlistSetting::PROTECTED),
            Some(Data::Bool(true))
        )
    }

    pub fn file_is_protected(&self, path: Option<&Path>) -> bool {
        let path = path.or(self.path.as_deref());
        self.is_protected()
            && path.is_some()
            && path == self.path.as_deref()
            && path.is_some_and(Path::exists)
    }

    fn read_file_data(&self) -> Option<Data> {
        let path = self.path.as_ref()?;
        let text = std::fs::read_to_string(path).ok()?;
        let setlist = Setlist::read_text(&text).ok()?;
        Some(without_version(&setlist.to_data()))
    }

    pub fn mark_saved_if_file_matches(&mut self) -> bool {
        let holds = self
            .read_file_data()
            .is_some_and(|held| held == without_version(&self.setlist.to_data()));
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
        self.read_file_data() != self.saved
    }

    /// A set that was corrected or converted counts as unsaved.
    pub fn open_corrected(path: &Path) -> Result<OpenedSet, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let read = Setlist::read_text_corrected(&text).map_err(|error| error.message)?;
        let note = conversion_note(&read.conversion);
        let mut document = Document::new(require_song(read.setlist)?, Some(path.to_path_buf()));
        if !read.corrections.is_empty() || note.is_some() {
            document.dirty = true;
        }
        Ok(OpenedSet {
            document,
            corrections: read.corrections,
            note,
        })
    }

    pub fn open(path: &Path) -> Result<Document, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let setlist = require_song(Setlist::read_text(&text).map_err(|error| error.message)?)?;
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
        self.setlist
            .song(&self.current)
            .expect("the current song is always in the set")
    }

    pub fn current_song_name(&self) -> &str {
        &self.current
    }

    pub fn select_song(&mut self, name: &str) {
        if self.setlist.song(name).is_some() {
            self.current = name.to_string();
            self.revision += 1;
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

    pub fn take_up(&mut self, file: &Path, dirty: bool, song: &str) -> Result<(), String> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        let setlist = Setlist::read_text(&text)
            .map_err(|error| format!("{}: {}", file.display(), error.message))?;
        self.setlist =
            require_song(setlist).map_err(|problem| format!("{}: {problem}", file.display()))?;
        self.dirty = dirty;
        self.current = song.to_string();
        self.record_edit();
        Ok(())
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn change_set(&mut self, change: impl FnOnce(&mut Setlist)) {
        change(&mut self.setlist);
        self.dirty = true;
        self.revision += 1;
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            data: self.setlist.to_data(),
            song: self.current.clone(),
        }
    }

    /// Records a step whose set is the data given, which may be a set that cannot be read: only a damaged history
    /// could hold one, since every object refuses what a set cannot hold. For the tests of undo's refusal.
    #[cfg(test)]
    pub(crate) fn record_step_of(&mut self, data: Data) {
        let snapshot = Snapshot {
            data,
            song: self.current.clone(),
        };
        self.history.record(snapshot);
    }

    pub fn record_edit(&mut self) -> bool {
        let snapshot = self.snapshot();
        if std::mem::take(&mut self.continues_last_step) {
            let recorded = self.history.extend_last_step(snapshot);
            // The set may be back to what its file holds.
            self.dirty = self.setlist.to_data() != self.clean;
            return recorded;
        }
        let recorded = self.history.record(snapshot);
        if recorded {
            self.steps_made += 1;
        }
        recorded
    }

    pub fn undo_step_count(&self) -> u64 {
        self.steps_made
    }

    pub fn continue_edit(&mut self) {
        self.continues_last_step = true;
    }

    pub fn undo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.undo()?;
        let step = self.restore(&leaving, arriving);
        if matches!(step, HistoryStep::Refused { .. }) {
            self.history.redo();
        }
        Some(step)
    }

    pub fn redo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.redo()?;
        let step = self.restore(&leaving, arriving);
        if matches!(step, HistoryStep::Refused { .. }) {
            self.history.undo();
        }
        Some(step)
    }

    fn restore(&mut self, leaving: &Snapshot, arriving: Snapshot) -> HistoryStep {
        let what = describe_change(leaving, &arriving);
        let renames = renamed_items(leaving, &arriving);
        let Ok(setlist) = Setlist::from_data(&arriving.data) else {
            return HistoryStep::Refused { what };
        };
        self.setlist = setlist;
        self.revision += 1;
        self.current = if self.setlist.song(&arriving.song).is_some() {
            arriving.song
        } else {
            self.setlist
                .song_names()
                .first()
                .map(|name| name.to_string())
                .unwrap_or_default()
        };
        self.dirty = self.setlist.to_data() != self.clean;
        HistoryStep::Taken { what, renames }
    }

    pub fn differences_from_clean(&self) -> Vec<String> {
        let now = self.setlist.to_data();
        let names = |data: &Data| -> Vec<String> {
            data.as_map().map_or(Vec::new(), |pairs| {
                pairs
                    .iter()
                    .filter_map(|(key, _)| key.as_str().map(str::to_string))
                    .collect()
            })
        };
        let mut keys = names(&now);
        keys.extend(
            names(&self.clean)
                .into_iter()
                .filter(|key| !names(&now).contains(key)),
        );
        keys.into_iter()
            .filter(|key| now.get(key) != self.clean.get(key))
            .collect()
    }

    pub fn changed(&mut self) {
        self.dirty = true;
    }
}

/// Saving always updates the version, so it is left out when sets are compared.
fn without_version(data: &Data) -> Data {
    use llamatron_names::file_format::SetlistSetting;
    match data {
        Data::Map(pairs) => Data::Map(
            pairs
                .iter()
                .filter(|(key, _)| key.as_str() != Some(SetlistSetting::VERSION))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

impl Document {
    pub fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|path| path.file_stem())
            .map_or(page_names::UNTITLED.to_string(), |stem| {
                stem.to_string_lossy().to_string()
            })
    }

    pub fn export_directory(&self) -> Option<PathBuf> {
        let path = self.path.as_ref()?;
        let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
        Some(if folder.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            folder
        })
    }

    pub fn export_name(&self) -> String {
        format!("{}_{}", self.title(), self.current)
    }

    pub fn rendered(&self) -> Result<Grid, String> {
        SongRealizer::new(&self.setlist, self.song(), None)
            .render()
            .map_err(|error| match error {
                RenderError::Refused(problem) => problem,
            })
    }
}

pub struct OpenedSet {
    pub document: Document,
    pub corrections: Vec<Correction>,
    pub note: Option<String>,
}

/// Refuses a set without songs, because every page works on the current one.
fn require_song(setlist: Setlist) -> Result<Setlist, String> {
    if setlist.song_names().is_empty() {
        return Err(errors::ERR_LAST_SONG.to_string());
    }
    Ok(setlist)
}

fn conversion_note(conversion: &Conversion) -> Option<String> {
    conversion
        .moved
        .then(|| messages::MSG_CONVERTED.to_string())
}

#[cfg(test)]
mod conversion_tests {
    use super::*;
    use crate::testing::sets::set_path;

    #[test]
    fn an_older_file_opens_converted_and_unsaved() {
        let older = Document::open_corrected(&set_path("opening/older_version.yml"))
            .expect("the older set opens");
        assert!(
            older
                .note
                .as_deref()
                .is_some_and(|note| note.starts_with(messages::MSG_CONVERTED)),
            "{:?}",
            older.note
        );
        assert!(older.document.is_dirty());
        let current = Document::open_corrected(&set_path("pages/clip_of_two_patterns.yml"))
            .expect("the set opens");
        assert_eq!(current.note, None);
    }

    #[test]
    fn a_set_opened_without_an_unknown_kind_plays_and_opens_again() {
        let path = set_path("opening/generator_of_unknown_kind.yml");
        let opened = Document::open_corrected(&path).expect("the set opens corrected");
        assert_eq!(opened.corrections.len(), 1);
        let chain = "both";
        let chain = opened.document.setlist().chain(chain);
        let steps = chain.expect("the chain stays").steps();
        assert_eq!(steps.len(), 1, "the chain's other step stays");
        assert!(opened.document.rendered().is_ok());
        let text = opened.document.file_text();
        let again = Setlist::read_text_corrected(&text).expect("the saved set opens");
        assert_eq!(again.corrections, Vec::new());
        assert!(Setlist::read_text(&text).is_ok());
    }
}
