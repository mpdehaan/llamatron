// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures the player can draw while a song plays.

use llamatron_strings::labels;

use crate::objects::choices::names::visualizer_names;
use crate::objects::named_choice::NamedChoice;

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

impl NamedChoice for Visualizer {
    fn every() -> &'static [Visualizer] {
        &[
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
        ]
    }

    fn word(self) -> &'static str {
        match self {
            Visualizer::LavaLamp => visualizer_names::LAVA_LAMP,
            Visualizer::PianoRoll => visualizer_names::PIANO_ROLL,
            Visualizer::Spectrum => visualizer_names::SPECTRUM,
            Visualizer::Llamas => visualizer_names::LLAMAS,
            Visualizer::Hypercube => visualizer_names::HYPERCUBE,
            Visualizer::Pipes => visualizer_names::PIPES,
            Visualizer::Plasma => visualizer_names::PLASMA,
            Visualizer::Maze => visualizer_names::MAZE,
            Visualizer::Mystify => visualizer_names::MYSTIFY,
            Visualizer::LaserLlama => visualizer_names::LASER_LLAMA,
            Visualizer::Mandelbrot => visualizer_names::MANDELBROT,
            Visualizer::DigitalRain => visualizer_names::DIGITAL_RAIN,
            Visualizer::Cycle => visualizer_names::CYCLE,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            Visualizer::LavaLamp => labels::MSG_LAVA_LAMP_VISUALIZER,
            Visualizer::PianoRoll => labels::MSG_PIANO_ROLL_VISUALIZER,
            Visualizer::Spectrum => labels::MSG_SPECTRUM_VISUALIZER,
            Visualizer::Llamas => labels::MSG_LLAMAS_VISUALIZER,
            Visualizer::Hypercube => labels::MSG_HYPERCUBE_VISUALIZER,
            Visualizer::Pipes => labels::MSG_PIPES_VISUALIZER,
            Visualizer::Plasma => labels::MSG_PLASMA_VISUALIZER,
            Visualizer::Maze => labels::MSG_MAZE_VISUALIZER,
            Visualizer::Mystify => labels::MSG_MYSTIFY_VISUALIZER,
            Visualizer::LaserLlama => labels::MSG_LASER_LLAMA_VISUALIZER,
            Visualizer::Mandelbrot => labels::MSG_MANDELBROT_VISUALIZER,
            Visualizer::DigitalRain => labels::MSG_DIGITAL_RAIN_VISUALIZER,
            Visualizer::Cycle => labels::MSG_CYCLE_VISUALIZER,
        }
    }
}
