// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample page for the drawing check's test: each line the check must report carries the mark `flagged`.

fn drawn(label: &str, room: usize) -> Vec<String> {
    let width = label.chars().count(); // flagged
    let cells = cell_width(label);
    let left = format!("{label:<room$}"); // flagged
    let centered = format!("{:^8}", label); // flagged
    let braces = format!("{{:<}} {label}");
    let plain = format!("{label}: {width}");
    let corner = '┌'; // flagged
    let rule = "──"; // flagged
    let letters = label.chars().rev().count();
    vec![left, centered, braces, plain, corner.to_string(), rule.to_string(), cells.to_string(), letters.to_string()]
}
