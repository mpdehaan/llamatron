// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_CLI_WRITING: &str = "writing {target} output for song ({song}): {percent}%";
pub const MSG_CLI_WROTE: &str = "wrote {target} output for song ({song}) to {path}";
pub const ERR_CLI_UNKNOWN_KIND: &str = "unknown export ({kind}), expected one of: {kinds}";
pub const ERR_CLI_NEEDS_A_SET: &str = "--to needs a set file to read";
pub const ERR_CLI_ONLY_WITH_TO: &str = "{options} only works with --to";
pub const ERR_CLI_FILE_EXISTS: &str = "warning: stopping without writing anything, because {path} already exists";
pub const ERR_CLI_UNKNOWN_OPTION: &str = "unknown option ({option})";
pub const ERR_CLI_LAUNCH_NEEDS_SET: &str = "the launch options need a set file to play";
pub const ERR_CLI_NEEDS_SECONDS: &str = "--max-seconds needs a number of seconds, got {value}";
pub const ERR_CLI_NOT_WITH_TO: &str =
    "{options} does not work with --to, which exports instead of opening llamatron";
