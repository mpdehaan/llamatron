// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set a person has open, as every front end holds it: the document, the song's transport, the pattern preview,
//! a draft held over the set while one is open, whether FluidSynth is installed here, what a random edit draws from, and
//! the operation waiting on a prompt.

use llamatron_document::Document;
use llamatron_math::mersenne_twister::MersenneTwister;

use crate::playback::realtime::preview::PatternPreview;
use crate::playback::realtime::transport::Transport;
use crate::playback::wav::fluidsynth_installed;
use crate::prompts::PromptState;

/// The set a person has open, with its playing and previewing.
pub struct SetSession {
    pub document: Document,
    pub transport: Transport,
    pub preview: PatternPreview,
    pub fluidsynth_installed: bool,
    /// What a munge that shuffles or randomizes draws from.
    pub random: MersenneTwister,
    /// The operation waiting on a prompt, where one is.
    pub(crate) prompt: Option<PromptState>,
    /// The set being edited, kept behind a draft that every page edits and plays meanwhile, as the pattern editor does
    /// on a tune the song wizard has made and not yet put in a song.
    behind_draft: Option<Document>,
}

impl SetSession {
    pub fn new(document: Document) -> SetSession {
        SetSession {
            document,
            transport: Transport::default(),
            preview: PatternPreview::default(),
            fluidsynth_installed: false,
            random: MersenneTwister::unseeded(),
            prompt: None,
            behind_draft: None,
        }
    }

    /// Note whether FluidSynth is installed here, as a program's start does.
    pub fn find_fluidsynth(&mut self) {
        self.fluidsynth_installed = fluidsynth_installed();
    }

    /// Hold a draft of a set over the set being edited: every page opened meanwhile edits and plays the draft, and the
    /// set cannot be saved, opened over or exported until the draft is closed. Nothing of either set plays on.
    pub fn open_draft(&mut self, draft: Document) {
        self.preview.stop();
        self.transport.stop_all();
        self.behind_draft = Some(std::mem::replace(&mut self.document, draft));
    }

    /// Put the set being edited back, and hand back the draft that was held over it; None where none was.
    pub fn close_draft(&mut self) -> Option<Document> {
        let behind = self.behind_draft.take()?;
        self.preview.stop();
        self.transport.stop_all();
        Some(std::mem::replace(&mut self.document, behind))
    }

    /// Whether a draft is held over the set being edited.
    pub fn is_drafting(&self) -> bool {
        self.behind_draft.is_some()
    }
}
