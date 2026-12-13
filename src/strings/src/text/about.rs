// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_SITE: &str = "home.laserllama.net";
pub const MSG_ABOUT_TITLE: &str = "About llamatron";
pub const MSG_ABOUT_VERSION: &str = "version {version}, built {date} ({time})";
pub const MSG_SPLASH_WORD: &str = "LLAMATRON";
pub const MSG_SPLASH_ADDRESS: &str = "github.com/mpdehaan/llamatron.git";
pub const MSG_START_PROMPT: &str = "Press ENTER to Start";
pub const MSG_BLOCK: &str = "█";
pub static MSG_BLOCK_LETTERS: &[(&str, &[&str])] = &[("A", &[" ███ ", "█   █", "█████", "█   █", "█   █"]), ("B", &["████ ", "█   █", "████ ", "█   █", "████ "]), ("C", &[" ████", "█    ", "█    ", "█    ", " ████"]), ("D", &["████ ", "█   █", "█   █", "█   █", "████ "]), ("E", &["█████", "█    ", "████ ", "█    ", "█████"]), ("F", &["█████", "█    ", "████ ", "█    ", "█    "]), ("G", &[" ████", "█    ", "█  ██", "█   █", " ████"]), ("H", &["█   █", "█   █", "█████", "█   █", "█   █"]), ("I", &["█████", "  █  ", "  █  ", "  █  ", "█████"]), ("J", &["  ███", "    █", "    █", "█   █", " ███ "]), ("K", &["█   █", "█  █ ", "███  ", "█  █ ", "█   █"]), ("L", &["█    ", "█    ", "█    ", "█    ", "█████"]), ("M", &["█   █", "██ ██", "█ █ █", "█   █", "█   █"]), ("N", &["█   █", "██  █", "█ █ █", "█  ██", "█   █"]), ("O", &[" ███ ", "█   █", "█   █", "█   █", " ███ "]), ("P", &["████ ", "█   █", "████ ", "█    ", "█    "]), ("Q", &[" ███ ", "█   █", "█ █ █", "█  █ ", " ██ █"]), ("R", &["████ ", "█   █", "████ ", "█  █ ", "█   █"]), ("S", &[" ████", "█    ", " ███ ", "    █", "████ "]), ("T", &["█████", "  █  ", "  █  ", "  █  ", "  █  "]), ("U", &["█   █", "█   █", "█   █", "█   █", " ███ "]), ("V", &["█   █", "█   █", "█   █", " █ █ ", "  █  "]), ("W", &["█   █", "█   █", "█ █ █", "██ ██", "█   █"]), ("X", &["█   █", " █ █ ", "  █  ", " █ █ ", "█   █"]), ("Y", &["█   █", " █ █ ", "  █  ", "  █  ", "  █  "]), ("Z", &["█████", "   █ ", "  █  ", " █   ", "█████"]), ("0", &[" ███ ", "█  ██", "█ █ █", "██  █", " ███ "]), ("1", &["  █  ", " ██  ", "  █  ", "  █  ", " ███ "]), ("2", &[" ███ ", "█   █", "  ██ ", " █   ", "█████"]), ("3", &["████ ", "    █", " ███ ", "    █", "████ "]), ("4", &["█   █", "█   █", "█████", "    █", "    █"]), ("5", &["█████", "█    ", "████ ", "    █", "████ "]), ("6", &[" ███ ", "█    ", "████ ", "█   █", " ███ "]), ("7", &["█████", "    █", "   █ ", "  █  ", "  █  "]), ("8", &[" ███ ", "█   █", " ███ ", "█   █", " ███ "]), ("9", &[" ███ ", "█   █", " ████", "    █", " ███ "]), (":", &["     ", "  █  ", "     ", "  █  ", "     "]), (" ", &["     ", "     ", "     ", "     ", "     "])];
pub const MSG_ABOUT_WEB: &str = "web: https://github.com/mpdehaan/llamatron.git";
pub const MSG_ABOUT_BLOG: &str = "blog: https://laserllama.substack.com";
pub const MSG_ABOUT_MORE: &str = "more: https://{site}";
pub const MSG_ABOUT_LICENSE: &str = "License: GPLv3";
pub const MSG_ABOUT_COPYRIGHT: &str = "copyright: Michael DeHaan {year}";
