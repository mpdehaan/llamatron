// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The visualizer modes by their names in a file, each with its name on screen.

use llamatron_names::words;

/// Each visualizer mode by its name in a file, with its name on screen.
pub static VISUALIZER_MODE_NAMES: &[(&str, &str)] = &[
    (words::LAVA_LAMP, "Lava lamp"),
    (words::PIANO_ROLL, "Piano roll"),
    (words::SPECTRUM, "Spectrum"),
    (words::LLAMAS, "Llamas"),
    (words::HYPERCUBE, "Hypercube"),
    (words::PIPES, "Pipes"),
    (words::PLASMA, "Plasma"),
    (words::MAZE, "Maze"),
    (words::MYSTIFY, "Mystify"),
    (words::LASER_LLAMA, "Laser Llama"),
    (words::MANDELBROT, "Mandelbrot"),
    (words::DIGITAL_RAIN, "Digital rain"),
    (words::CYCLE, "Cycle"),
];
