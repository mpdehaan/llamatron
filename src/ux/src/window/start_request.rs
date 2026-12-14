// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window's command line asks for: the set it opens, a new set where it names none, or, for the speed harness,
//! the stress table over a new set.

use std::path::PathBuf;

use llamatron_strings::named;
use llamatron_strings::text::cli::ERR_CLI_UNKNOWN_OPTION;
use llamatron_strings::text::fill;

use crate::window::constants::{OPTION_START, STRESS_TABLE_OPTION};

/// What the window's command line asks for: the window on the set named, else on a new set; or the stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStartRequest {
    Set(Option<PathBuf>),
    StressTable,
}

impl UiStartRequest {
    /// What the command line's words, past the program's name, ask for: a word that is no option names the set;
    /// refused for an option the window does not know.
    pub fn read(arguments: &[String]) -> Result<UiStartRequest, String> {
        match arguments {
            [] => Ok(UiStartRequest::Set(None)),
            [set] if !set.starts_with(OPTION_START) => Ok(UiStartRequest::Set(Some(set.into()))),
            [option] if option == STRESS_TABLE_OPTION => Ok(UiStartRequest::StressTable),
            [option, ..] => {
                Err(named(ERR_CLI_UNKNOWN_OPTION, &[(fill::OPTION, option.as_str().into())]))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// The command line names a set, or nothing for a new one, or asks for the stress table; any other option is
    /// refused by its name.
    #[test]
    fn the_command_line_opens_a_set_a_new_set_or_the_stress_table_and_refuses_any_other_option() {
        assert_eq!(UiStartRequest::read(&[]), Ok(UiStartRequest::Set(None)));
        let set = UiStartRequest::read(&words(&["song.yml"]));
        assert_eq!(set, Ok(UiStartRequest::Set(Some("song.yml".into()))));
        let stress = UiStartRequest::read(&words(&[STRESS_TABLE_OPTION]));
        assert_eq!(stress, Ok(UiStartRequest::StressTable));
        let refused = UiStartRequest::read(&words(&["--capture"])).unwrap_err();
        assert!(refused.contains("--capture"), "{refused}");
    }
}
