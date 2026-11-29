// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample widget for the drawing check's test: a widget pads text and draws boxes as its own work, and is reported
//! only where it counts characters; each line the check must report carries the mark `flagged`.

fn drawn(label: &str, room: usize) -> Vec<String> {
    let width = label.chars().count(); // flagged
    let cells = cell_width(label);
    let left = format!("{label:<room$}");
    let corner = '┌';
    let rule = "──";
    vec![left, corner.to_string(), rule.to_string(), cells.to_string(), width.to_string()]
}
