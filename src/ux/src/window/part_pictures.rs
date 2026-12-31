// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of the parts of the instrument or the mixer whose page is shown: each asked of the thread that
//! makes them only where none made before is the same, the last one of a part shown until its new one arrives, and none
//! asked for while another page is shown.

use std::collections::BTreeMap;

use llamatron_document::Document;
use llamatron_drawing::part_drawing::{ready_drawings, PartDrawing, PartPictures};
use llamatron_drawing::part_picture_request::{MadePartPictures, PartPictureRequest};
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::pages::part_tiles::OUTPUT_PART;

use crate::window::picture_worker::UiPictureWorker;

/// The most entries of pictures stored, the one shown longest ago left out first: many times what one instrument has,
/// so that undo and a page opened again find theirs.
const MOST_STORED: usize = 256;

/// What the tile of each part that shows anything shows, by the part's key.
pub(crate) type UiPicturesByPart = BTreeMap<String, PartDrawing>;

/// The instrument or the mixer last described, with the set's revision then, the requests of its parts, and what the
/// parts show that need no picture made.
struct UiPicturedSound {
    revision: u64,
    owner: SoundOwner,
    requests: Vec<PartPictureRequest>,
    ready: Vec<(String, PartDrawing)>,
}

/// The pictures made, the one shown last at the end; those asked for and not made yet; and what was last described.
#[derive(Default)]
pub(super) struct UiPartPictures {
    worker: Option<UiPictureWorker>,
    made: Vec<MadePartPictures>,
    asked: Vec<PartPictureRequest>,
    sound: Option<UiPicturedSound>,
    described: UiPicturesByPart,
    has_arrived: bool,
    #[cfg(test)]
    made_count: usize,
}

/// What a part that shows nothing any more shows.
fn nothing_shown() -> PartDrawing {
    PartDrawing::Pictures(PartPictures::default())
}

impl UiPartPictures {
    /// The parts of an instrument or a mixer whose pictures are other than when last described, each with its pictures
    /// as they are now, none for a part that has none any more; what no picture shows yet is asked for.
    pub(super) fn describe_changed(
        &mut self,
        document: &Document,
        owner: SoundOwner,
    ) -> UiPicturesByPart {
        self.take_made();
        let revision = document.revision();
        let is_same = |last: &UiPicturedSound| last.revision == revision && last.owner == owner;
        if !self.sound.as_ref().is_some_and(is_same) {
            let requests = PartPictureRequest::every(document.scope(), &owner);
            for request in &requests {
                self.ask_unless_made(request);
            }
            let ready = ready_drawings(document.scope(), &owner);
            self.sound = Some(UiPicturedSound { revision, owner, requests, ready });
        } else if !self.has_arrived {
            return UiPicturesByPart::new();
        }
        self.has_arrived = false;
        let now = self.shown_pictures();
        let is_new = |part: &String, shown: &PartDrawing| self.described.get(part) != Some(shown);
        let changed = now.iter().filter(|(part, shown)| is_new(part, shown));
        let changed = changed.map(|(part, shown)| (part.clone(), shown.clone()));
        let gone = self.described.keys().filter(|part| !now.contains_key(*part));
        let changed = changed.chain(gone.map(|part| (part.clone(), nothing_shown()))).collect();
        self.described = now;
        changed
    }

    /// Makes the next description give the pictures of every part, whatever was described before.
    pub(super) fn forget_described(&mut self) {
        self.described.clear();
        self.has_arrived = true;
    }

    /// Another page shown: what is not begun is not made.
    pub(super) fn leave(&mut self) {
        if self.sound.take().is_none() {
            return;
        }
        self.asked.clear();
        let forgotten = self.worker.as_ref().map(UiPictureWorker::forget_requests);
        if forgotten.is_some_and(|forgotten| forgotten.is_err()) {
            self.worker = None;
        }
    }

    /// The instrument or the mixer described, where its page shows its output.
    pub(super) fn output_owner(&self) -> Option<&SoundOwner> {
        let shows_output =
            |sound: &&UiPicturedSound| sound.ready.iter().any(|(part, _)| part == OUTPUT_PART);
        self.sound.as_ref().filter(shows_output).map(|sound| &sound.owner)
    }

    /// Whether a picture asked for is still to arrive.
    pub(super) fn is_waiting(&self) -> bool {
        !self.asked.is_empty()
    }

    /// Takes the pictures made since last asked; whether any arrived.
    pub(super) fn take_made(&mut self) -> bool {
        let mut has_any = false;
        while let Some(made) = self.next_made() {
            self.asked.retain(|request| !made.answers(request));
            self.made.push(made);
            has_any = true;
            #[cfg(test)]
            {
                self.made_count += 1;
            }
        }
        let extra = self.made.len().saturating_sub(MOST_STORED);
        self.made.drain(..extra);
        self.has_arrived |= has_any;
        has_any
    }

    /// The next pictures the thread made; where the thread has ended, nothing asked of it is waited for.
    fn next_made(&mut self) -> Option<MadePartPictures> {
        let Ok(made) = self.worker.as_ref()?.next_made() else {
            self.worker = None;
            self.asked.clear();
            return None;
        };
        made
    }

    /// A request asked of the thread, started where it is not running, unless its pictures are stored, which are then
    /// the ones shown last, or it is asked for already.
    fn ask_unless_made(&mut self, request: &PartPictureRequest) {
        if let Some(at) = self.made.iter().position(|made| made.answers(request)) {
            let made = self.made.remove(at);
            self.made.push(made);
            self.asked.retain(|asked| !asked.is_for_same_place(request));
            return;
        }
        if self.asked.iter().any(|asked| asked.is_same(request)) {
            return;
        }
        if self.worker.is_none() {
            self.worker = UiPictureWorker::start().ok();
        }
        let sent = self.worker.as_ref().map(|worker| worker.ask(request.clone()));
        if sent.is_some_and(|sent| sent.is_ok()) {
            self.asked.retain(|asked| !asked.is_for_same_place(request));
            self.asked.push(request.clone());
        }
    }

    /// The entries of pictures shown of what is described, each with what it is asked for: what its requests make, or the
    /// last ones of the same place until those are made.
    pub(super) fn shown_entries(
        &self,
    ) -> impl Iterator<Item = (&PartPictureRequest, &MadePartPictures)> {
        let requests = self.sound.iter().flat_map(|sound| &sound.requests);
        requests.filter_map(|request| {
            let made = self.made.iter().rev().find(|made| made.is_for_same_place(request))?;
            Some((request, made))
        })
    }

    /// The pictures of each part of what is described: what its requests make, or the last ones of the same place until
    /// those are made.
    fn shown_pictures(&self) -> UiPicturesByPart {
        let Some(sound) = &self.sound else { return UiPicturesByPart::new() };
        let mut pictures: BTreeMap<String, PartPictures> = BTreeMap::new();
        for request in &sound.requests {
            let of_part = pictures.entry(request.part_key()).or_default();
            of_part.has_panel_picture |= request.has_panel_picture();
        }
        for (request, entry) in self.shown_entries() {
            let of_part = pictures.entry(request.part_key()).or_default();
            of_part.made.extend(entry.pictures().iter().cloned());
        }
        let drawn = pictures.into_iter().map(|(part, shown)| (part, PartDrawing::Pictures(shown)));
        drawn.chain(sound.ready.iter().cloned()).collect()
    }

    /// Each entry of pictures that what is described asks for, with its pictures where they are made, for the
    /// record of the window.
    #[cfg(test)]
    pub(super) fn requested_entries(
        &self,
    ) -> impl Iterator<Item = (&PartPictureRequest, Option<&MadePartPictures>)> {
        let requests = self.sound.iter().flat_map(|sound| &sound.requests);
        requests.map(|request| (request, self.made.iter().find(|made| made.answers(request))))
    }

    /// How many entries of pictures were made, for a test that none is made without need.
    #[cfg(test)]
    pub(super) fn made_count(&self) -> usize {
        self.made_count
    }
}
