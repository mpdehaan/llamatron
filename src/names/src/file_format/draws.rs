// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws: their names and settings, their rows in a pattern, and the statements a step holds.

pub struct DrawName;

impl DrawName {
    pub const AD: &'static str = "AD";
    pub const BD: &'static str = "BD";
    pub const CD: &'static str = "CD";
    pub const DD: &'static str = "DD";
    pub const ED: &'static str = "ED";
    pub const FD: &'static str = "FD";
    pub const GD: &'static str = "GD";
    pub const HD: &'static str = "HD";
}

pub struct DrawSetting;

impl DrawSetting {
    pub const DIRECTION: &'static str = "direction";
    pub const SLOTS: &'static str = "slots";
    pub const VALUE_MIN: &'static str = "value_min";
    pub const VALUE_MAX: &'static str = "value_max";
    pub const CONDITIONS_REDRAW: &'static str = "conditions_redraw";
}

pub struct DrawDirection;

impl DrawDirection {
    pub const SERIAL: &'static str = "serial";
    pub const ANY: &'static str = "any";
}

pub struct RegisterUse;

impl RegisterUse {
    pub const ADD: i64 = 1;
    pub const SUBTRACT: i64 = -1;
    pub const OFF: i64 = 0;
}

pub static REGISTER_USES: &[i64] = &[1, -1];

pub struct StatementPart;

impl StatementPart {
    pub const REGISTER: &'static str = "register";
    pub const OPERATOR: &'static str = "operator";
    pub const VALUE: &'static str = "value";
    pub const COMPARISON: &'static str = "comparison";
    pub const AGAINST: &'static str = "against";
}

pub struct Operator;

impl Operator {
    pub const LESS: &'static str = "<";
    pub const AT_MOST: &'static str = "<=";
    pub const SAME: &'static str = "=";
    pub const AT_LEAST: &'static str = ">=";
    pub const MORE: &'static str = ">";
    pub const ODD: &'static str = "odd";
    pub const EVEN: &'static str = "even";
    pub const DIFFERENT: &'static str = "!=";
    pub const PLUS: &'static str = "+";
    pub const MINUS: &'static str = "-";
    pub const REMAINDER: &'static str = "%";
    pub const TIMES: &'static str = "*";
    pub const DIVIDED_BY: &'static str = "/";
}

pub static COMPARING_OPERATORS: &[&str] = &["<", "<=", "=", ">=", ">", "!="];

pub static PARITY_OPERATORS: &[&str] = &["odd", "even"];

pub static ARITHMETIC_OPERATORS: &[&str] = &["+", "-", "%", "*", "/"];

pub static DIVIDING_OPERATORS: &[&str] = &["%", "/"];

pub static OPERATORS: &[&str] = &[
    "<", "<=", "=", ">=", ">", "odd", "even", "!=", "+", "-", "%", "*", "/",
];

pub static RESULT_COMPARISONS: &[&str] = &["<=", "<", "=", ">", ">=", "!="];

pub static DRAW_NAMES: &[&str] = &["AD", "BD", "CD", "DD", "ED", "FD", "GD", "HD"];

pub static VALUE_NAMES: &[&str] = &["AD", "BD", "CD", "DD", "ED", "FD", "GD", "HD"];

pub static DRAW_NOTE_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_note"),
    ("BD", "bd_note"),
    ("CD", "cd_note"),
    ("DD", "dd_note"),
    ("ED", "ed_note"),
    ("FD", "fd_note"),
    ("GD", "gd_note"),
    ("HD", "hd_note"),
];

pub static DRAW_VELOCITY_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_velocity"),
    ("BD", "bd_velocity"),
    ("CD", "cd_velocity"),
    ("DD", "dd_velocity"),
    ("ED", "ed_velocity"),
    ("FD", "fd_velocity"),
    ("GD", "gd_velocity"),
    ("HD", "hd_velocity"),
];

pub static DRAW_RESET_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_reset"),
    ("BD", "bd_reset"),
    ("CD", "cd_reset"),
    ("DD", "dd_reset"),
    ("ED", "ed_reset"),
    ("FD", "fd_reset"),
    ("GD", "gd_reset"),
    ("HD", "hd_reset"),
];

pub struct StepStatement;

impl StepStatement {
    pub const STOP: &'static str = "stop";
    pub const RESTART: &'static str = "restart";
    pub const MUTE: &'static str = "mute";
}

pub static STATEMENT_PARTS: &[&str] = &["register", "operator", "value", "comparison", "against"];

pub static STATEMENT_ROWS: &[(&str, &[&str])] = &[
    (
        "stop",
        &["stop_c1", "stop_c2", "stop_c3", "stop_c4", "stop_c5"],
    ),
    (
        "restart",
        &[
            "restart_c1",
            "restart_c2",
            "restart_c3",
            "restart_c4",
            "restart_c5",
        ],
    ),
    (
        "mute",
        &["mute_c1", "mute_c2", "mute_c3", "mute_c4", "mute_c5"],
    ),
];

pub static STATEMENT_OF_ROW: &[(&str, &[&str])] = &[
    ("stop_c1", &["stop", "register"]),
    ("stop_c2", &["stop", "operator"]),
    ("stop_c3", &["stop", "value"]),
    ("stop_c4", &["stop", "comparison"]),
    ("stop_c5", &["stop", "against"]),
    ("restart_c1", &["restart", "register"]),
    ("restart_c2", &["restart", "operator"]),
    ("restart_c3", &["restart", "value"]),
    ("restart_c4", &["restart", "comparison"]),
    ("restart_c5", &["restart", "against"]),
    ("mute_c1", &["mute", "register"]),
    ("mute_c2", &["mute", "operator"]),
    ("mute_c3", &["mute", "value"]),
    ("mute_c4", &["mute", "comparison"]),
    ("mute_c5", &["mute", "against"]),
];

pub static STATEMENTS_CUTTING_A_PASS: &[&str] = &["stop", "restart"];

pub static DRAW_DIRECTIONS: &[&str] = &[
    "forward",
    "reverse_a",
    "reverse_b",
    "alternate",
    "pendulum",
    "random",
    "brownian",
    "eitherway",
    "serial",
    "any",
];
