// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_SITE: &str = "home.laserllama.net";
pub const MSG_ABOUT_TITLE: &str = "About llamatron";
pub const MSG_COW_BUBBLE_TOP: &str = " {rule}";
pub const MSG_COW_BUBBLE_TEXT: &str = "< {text} >";
pub const MSG_COW_BUBBLE_BOTTOM: &str = " {rule}";
pub static MSG_COW: &[&str] = &["        \\   ^__^", "         \\  (oo)\\_______", "            (__)\\       )\\/\\", "                ||----w |", "                ||     ||"];
pub const MSG_ABOUT_VERSION: &str = "version {version}, built {date} ({time})";
pub const MSG_SPLASH_WORD: &str = "LLAMATRON";
pub const MSG_SPLASH_ADDRESS: &str = "github.com/mpdehaan/llamatron.git";
pub const MSG_START_PROMPT: &str = "Press ENTER to Start";
pub const MSG_READY_WORD: &str = "READY";
pub const MSG_DEMO_SCROLL: &str = "DEMO: {name}";
pub const MSG_BLOCK: &str = "█";
pub static MSG_BLOCK_LETTERS: &[(&str, &[&str])] = &[("A", &[" ███ ", "█   █", "█████", "█   █", "█   █"]), ("B", &["████ ", "█   █", "████ ", "█   █", "████ "]), ("C", &[" ████", "█    ", "█    ", "█    ", " ████"]), ("D", &["████ ", "█   █", "█   █", "█   █", "████ "]), ("E", &["█████", "█    ", "████ ", "█    ", "█████"]), ("F", &["█████", "█    ", "████ ", "█    ", "█    "]), ("G", &[" ████", "█    ", "█  ██", "█   █", " ████"]), ("H", &["█   █", "█   █", "█████", "█   █", "█   █"]), ("I", &["█████", "  █  ", "  █  ", "  █  ", "█████"]), ("J", &["  ███", "    █", "    █", "█   █", " ███ "]), ("K", &["█   █", "█  █ ", "███  ", "█  █ ", "█   █"]), ("L", &["█    ", "█    ", "█    ", "█    ", "█████"]), ("M", &["█   █", "██ ██", "█ █ █", "█   █", "█   █"]), ("N", &["█   █", "██  █", "█ █ █", "█  ██", "█   █"]), ("O", &[" ███ ", "█   █", "█   █", "█   █", " ███ "]), ("P", &["████ ", "█   █", "████ ", "█    ", "█    "]), ("Q", &[" ███ ", "█   █", "█ █ █", "█  █ ", " ██ █"]), ("R", &["████ ", "█   █", "████ ", "█  █ ", "█   █"]), ("S", &[" ████", "█    ", " ███ ", "    █", "████ "]), ("T", &["█████", "  █  ", "  █  ", "  █  ", "  █  "]), ("U", &["█   █", "█   █", "█   █", "█   █", " ███ "]), ("V", &["█   █", "█   █", "█   █", " █ █ ", "  █  "]), ("W", &["█   █", "█   █", "█ █ █", "██ ██", "█   █"]), ("X", &["█   █", " █ █ ", "  █  ", " █ █ ", "█   █"]), ("Y", &["█   █", " █ █ ", "  █  ", "  █  ", "  █  "]), ("Z", &["█████", "   █ ", "  █  ", " █   ", "█████"]), ("0", &[" ███ ", "█  ██", "█ █ █", "██  █", " ███ "]), ("1", &["  █  ", " ██  ", "  █  ", "  █  ", " ███ "]), ("2", &[" ███ ", "█   █", "  ██ ", " █   ", "█████"]), ("3", &["████ ", "    █", " ███ ", "    █", "████ "]), ("4", &["█   █", "█   █", "█████", "    █", "    █"]), ("5", &["█████", "█    ", "████ ", "    █", "████ "]), ("6", &[" ███ ", "█    ", "████ ", "█   █", " ███ "]), ("7", &["█████", "    █", "   █ ", "  █  ", "  █  "]), ("8", &[" ███ ", "█   █", " ███ ", "█   █", " ███ "]), ("9", &[" ███ ", "█   █", " ████", "    █", " ███ "]), (":", &["     ", "  █  ", "     ", "  █  ", "     "]), (" ", &["     ", "     ", "     ", "     ", "     "])];
pub const MSG_ABOUT_WEB: &str = "web: https://github.com/mpdehaan/llamatron.git";
pub const MSG_ABOUT_BLOG: &str = "blog: https://laserllama.substack.com";
pub const MSG_ABOUT_MORE: &str = "more: https://{site}";
pub const MSG_ABOUT_POWERED: &str = "powered by CowAmp technology";
pub static MSG_ABOUT_QUOTES: &[&str] = &["moo", "gee brain, what are we doing tomorrow night", "better music through chaos", "beep beep, bleep bloop beep", "inconceivable!", "narf!", "where we are going we don't need roads", "zoom factor 5, enhance", "warning: sporks are incompatible", "dynotherms connected", "infracells up", "megathrusters are go", "by the power of grayskull?", "zug zug", "more work?", "reticulating splines..", "meep meep", "decepticons, transform!", "this is the way", "there is no spoon", "give me sight beyond sight", "right now, it's happening", "I suggest a new strategy, R2", "Danger! Danger, Will Robinson!", "The Claw! The Claw!", "Banana?", "Get Equipped With: Item-2!", "Allons-y!", "Geronimo!", "Don't blink.", "Two to beam up", "Indeed.", "Sir, I've been thinking...", "we do what we must, because we can", "this was a triumph", "I'm making a note here, huge success", "these points of data make a beautiful line", "it is dangerous to go alone, take this!", "warp zone, please choose a pipe", "we don't need no thought control", "whoa, we're halfway there", "once upon a time, not so long ago", "As you wish.", "what is the average velocity of an unladen swallow?", "Wi n0t trei a hpliday in Sweden this yer?", "We are the Knights Who Say... Ni!", "all your base are belong to us"];
pub const MSG_EIGHT_BALL: &str = "the magic eight ball says: {answer}";
pub static MSG_EIGHT_BALL_ANSWERS: &[&str] = &["it is certain", "it is decidedly so", "without a doubt", "yes definitely", "you may rely on it", "as I see it, yes", "most likely", "outlook good", "yes", "signs point to yes", "reply hazy, try again", "ask again later", "better not tell you now", "cannot predict now", "concentrate and ask again", "do not count on it", "my reply is no", "my sources say no", "outlook not so good", "very doubtful"];
pub const MSG_ABOUT_LICENSE: &str = "License: GPLv3";
pub const MSG_ABOUT_COPYRIGHT: &str = "copyright: Michael DeHaan {year}";
