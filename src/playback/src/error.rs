// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why the open set could not be played, on the sound card or offline: the text a person reads.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_engine::error::RenderError;
use llamatron_strings::errors;

/// Why something could not be played, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaybackError {
    message: String,
}

impl PlaybackError {
    pub fn new(message: String) -> PlaybackError {
        PlaybackError { message }
    }

    /// The refusal of a pattern, an instrument, a song or a port the set or the sender does not hold, said by its
    /// name alone.
    pub(crate) fn not_found(name: &str) -> PlaybackError {
        PlaybackError::new(name.to_string())
    }

    /// The error's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}

impl From<ValueError> for PlaybackError {
    /// A sound or a copy of the set its settings refuse.
    fn from(error: ValueError) -> PlaybackError {
        PlaybackError::new(error.into_message())
    }
}

impl From<NearestValueError> for PlaybackError {
    /// A copy of a pattern its settings refuse, whatever value is nearest.
    fn from(problem: NearestValueError) -> PlaybackError {
        PlaybackError::from(problem.error)
    }
}

impl From<RenderError> for PlaybackError {
    /// A song that cannot be played into clips, said as its refusal says it.
    fn from(error: RenderError) -> PlaybackError {
        PlaybackError::new(error.to_string())
    }
}

impl From<std::io::Error> for PlaybackError {
    /// A thread the system could not start, as the system says it.
    fn from(error: std::io::Error) -> PlaybackError {
        PlaybackError::new(error.to_string())
    }
}

impl From<PlaybackError> for Refused {
    /// Why something did not start playing, under the title of what cannot play.
    fn from(error: PlaybackError) -> Refused {
        cannot_play(error.message)
    }
}

/// Why something did not start playing, as a problem in playing it says: under the title of what cannot play.
pub(crate) fn cannot_play(problem: String) -> Refused {
    Refused::shown(errors::ERR_CANT_PLAY_TITLE, vec![problem])
}
