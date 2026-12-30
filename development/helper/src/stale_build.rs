// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hook Claude Code runs when Claude's turn would end (`.claude/settings.json`, a Stop hook): it refuses to let the
//! turn end while the program is older than the code, once, letting it end when Claude Code says it has already
//! refused. Anything it cannot read lets the turn end.

use std::io::Read;
use std::process::ExitCode;

use llamatron_core::data::Data;
use llamatron_model::file::data::json::json;
use llamatron_model::file::data::loading::load;

use crate::constants::shell_command::{BLOCK, REFUSED_ALREADY, STOP_DECISION, STOP_REASON};
use crate::fresh::newer_than_build;
use crate::shell_command::repository;
use crate::text::MSG_BUILD_OLDER;

/// Refuse to let the turn end while a file of code changed after the last whole build, once.
pub(crate) fn run(_arguments: &[String]) -> ExitCode {
    let mut asked = String::new();
    if std::io::stdin().read_to_string(&mut asked).is_err() {
        return ExitCode::SUCCESS;
    }
    let Ok(asked) = load(&asked) else {
        return ExitCode::SUCCESS;
    };
    let refused_already = asked.get(REFUSED_ALREADY).is_some_and(Data::is_true);
    if refused_already || newer_than_build(&repository()).is_none() {
        return ExitCode::SUCCESS;
    }
    let answer = Data::map_of(vec![
        (STOP_DECISION, Data::text(BLOCK)),
        (STOP_REASON, Data::text(MSG_BUILD_OLDER)),
    ]);
    println!("{}", json(&answer));
    ExitCode::SUCCESS
}
