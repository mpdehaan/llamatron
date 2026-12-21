// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why a call of the page got no answer from the session thread: the text the page is given.

use tauri::ipc::InvokeError;

/// Why a job did not reach the session thread, or came back from a panic with its message, as the text the page is
/// given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiBridgeError {
    message: String,
}

impl UiBridgeError {
    pub(crate) fn new(message: String) -> UiBridgeError {
        UiBridgeError { message }
    }
}

impl std::fmt::Display for UiBridgeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl<T> From<std::sync::mpsc::SendError<T>> for UiBridgeError {
    /// A job the session thread, gone, could not be sent.
    fn from(error: std::sync::mpsc::SendError<T>) -> UiBridgeError {
        UiBridgeError::new(error.to_string())
    }
}

impl From<std::sync::mpsc::RecvError> for UiBridgeError {
    /// An answer the session thread, gone, never sent.
    fn from(error: std::sync::mpsc::RecvError) -> UiBridgeError {
        UiBridgeError::new(error.to_string())
    }
}

impl From<UiBridgeError> for InvokeError {
    /// The page's call answered with the error's text.
    fn from(error: UiBridgeError) -> InvokeError {
        InvokeError::from(error.message)
    }
}
