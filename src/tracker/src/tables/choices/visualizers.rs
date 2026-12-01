// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The visualizer modes by their names in a file, each with its name on screen.

use llamatron_names::visualizer_names;

/// Each visualizer mode by its name in a file, with its name on screen.
pub static VISUALIZER_MODE_NAMES: &[(&str, &str)] = &[
    (visualizer_names::LAVA_LAMP, "Lava lamp"),
    (visualizer_names::PIANO_ROLL, "Piano roll"),
    (visualizer_names::SPECTRUM, "Spectrum"),
    (visualizer_names::LLAMAS, "Llamas"),
    (visualizer_names::HYPERCUBE, "Hypercube"),
    (visualizer_names::PIPES, "Pipes"),
    (visualizer_names::PLASMA, "Plasma"),
    (visualizer_names::MAZE, "Maze"),
    (visualizer_names::MYSTIFY, "Mystify"),
    (visualizer_names::LASER_LLAMA, "Laser Llama"),
    (visualizer_names::MANDELBROT, "Mandelbrot"),
    (visualizer_names::DIGITAL_RAIN, "Digital rain"),
    (visualizer_names::CYCLE, "Cycle"),
];
