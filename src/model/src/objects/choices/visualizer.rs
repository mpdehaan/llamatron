// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures the player can draw while a song plays.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::objects::choices::constants::visualizers;

/// A picture the player can draw while a song plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visualizer {
    LavaLamp,
    PianoRoll,
    Spectrum,
    Llamas,
    Hypercube,
    Pipes,
    Plasma,
    Maze,
    Mystify,
    LaserLlama,
    Mandelbrot,
    DigitalRain,
    Cycle,
}

impl ClosedSet for Visualizer {
    const ALL: &'static [Visualizer] = &[
        Visualizer::LavaLamp,
        Visualizer::PianoRoll,
        Visualizer::Spectrum,
        Visualizer::Llamas,
        Visualizer::Hypercube,
        Visualizer::Pipes,
        Visualizer::Plasma,
        Visualizer::Maze,
        Visualizer::Mystify,
        Visualizer::LaserLlama,
        Visualizer::Mandelbrot,
        Visualizer::DigitalRain,
        Visualizer::Cycle,
    ];
    const WORDS: &'static [&'static str] = &[
        visualizers::LAVA_LAMP,
        visualizers::PIANO_ROLL,
        visualizers::SPECTRUM,
        visualizers::LLAMAS,
        visualizers::HYPERCUBE,
        visualizers::PIPES,
        visualizers::PLASMA,
        visualizers::MAZE,
        visualizers::MYSTIFY,
        visualizers::LASER_LLAMA,
        visualizers::MANDELBROT,
        visualizers::DIGITAL_RAIN,
        visualizers::CYCLE,
    ];
}

/// Each visualizer's word and the name a page shows it by.
pub static VISUALIZER_NAMES: &[(&str, &str)] = &[
    (visualizers::LAVA_LAMP, labels::MSG_LAVA_LAMP_VISUALIZER),
    (visualizers::PIANO_ROLL, labels::MSG_PIANO_ROLL_VISUALIZER),
    (visualizers::SPECTRUM, labels::MSG_SPECTRUM_VISUALIZER),
    (visualizers::LLAMAS, labels::MSG_LLAMAS_VISUALIZER),
    (visualizers::HYPERCUBE, labels::MSG_HYPERCUBE_VISUALIZER),
    (visualizers::PIPES, labels::MSG_PIPES_VISUALIZER),
    (visualizers::PLASMA, labels::MSG_PLASMA_VISUALIZER),
    (visualizers::MAZE, labels::MSG_MAZE_VISUALIZER),
    (visualizers::MYSTIFY, labels::MSG_MYSTIFY_VISUALIZER),
    (visualizers::LASER_LLAMA, labels::MSG_LASER_LLAMA_VISUALIZER),
    (visualizers::MANDELBROT, labels::MSG_MANDELBROT_VISUALIZER),
    (visualizers::DIGITAL_RAIN, labels::MSG_DIGITAL_RAIN_VISUALIZER),
    (visualizers::CYCLE, labels::MSG_CYCLE_VISUALIZER),
];
