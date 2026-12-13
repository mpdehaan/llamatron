// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The circuit board the window's boot shows under its glass, drawn from a fixed seed as one SVG
//! that reads as a photograph of a real board: green solder mask, uneven and grained, over copper
//! that stands raised under it, traces routed at 45 degrees into vias and ground poured round
//! them; solder pads, silkscreen, and parts of real packages lit from the top left with their
//! shadows; the lights the page lights and the red display whose segments it lights. The chips
//! carry llamatron's own markings, never a maker's. `generate-boot-art` writes it in two layers,
//! beside the title screen the boot draws in the glass's dots (title_screen.rs): all that never changes drawn
//! once into a picture, since its textures and lighting cost a page seconds to draw on every
//! frame; and over it an SVG of what the page lights and of the printed words, in the page's
//! own fonts.

mod copper;
mod display;
mod materials;
mod parts;
pub(crate) mod plan;
mod svg;

use std::collections::HashMap;
use std::io::Error;
use std::path::Path;
use std::process::ExitCode;

use jpeg_encoder::{ColorType, Encoder};
use llamatron_exporters::xml::Element;
use llamatron_synthesis::dsp::Random;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

use self::copper::{Copper, LeadSide};
use self::plan::Placed;
use self::svg::{group, number, rect, url, Rect};
use crate::constants::board::{
    ART_FOLDER, ASPECT, ASPECT_SLICE, COMMENT_END, COMMENT_START, DISPLAY_MODULE_CLASS,
    FILTER_NAME, FULL, GLOWS_CLASS, HEADER, HEIGHT, HEIGHT_NAME, LIVE_FILE, MASK, PADS_CLASS,
    PARTS_CLASS, PICTURE_FILE, PICTURE_QUALITY, PICTURE_SCALE, PLACED, POINTS_JOIN, PRINT_CLASS,
    ROOM_LIGHT, ROWS, SEED, SHADOW, SILK_CLASS, SVG, SVG_SPACE, TEXTURE, VIEW_BOX, WIDTH,
    WIDTH_NAME, XMLNS,
};
use crate::title_screen::{title_screen, TITLE_FILE};

/// What a report says where the picture has no size to be drawn at.
const NO_SIZE: &str = "the board's picture has no size to be drawn at";

/// The whole board, as a box.
const WHOLE: Rect = Rect {
    corner: (0.0, 0.0),
    size: (WIDTH, HEIGHT),
    radius: 0.0,
};

/// The board being drawn: its seed's numbers, its copper, the pads and openings above the mask,
/// the silkscreen, the parts, the printed words, the lights' glows and the display; the chips'
/// sides of leads left for the copper, the references given so far by their letters, and the
/// chips marked so far.
struct CircuitBoard {
    random: Random,
    copper: Copper,
    pads: Element,
    silk: Element,
    parts: Element,
    lettering: Element,
    glows: Element,
    display: Element,
    sides: Vec<LeadSide>,
    references: HashMap<&'static str, usize>,
    marked: usize,
}

/// The boot's art written into its folder in the window's page, or into the folder named: the
/// board's picture and the layer over it, and the title screen's shades.
pub(crate) fn generate_boot_art(arguments: &[String]) -> ExitCode {
    let folder = Path::new(arguments.first().map_or(ART_FOLDER, String::as_str));
    match write_boot_art(folder) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{}: {problem}", folder.display());
            ExitCode::FAILURE
        }
    }
}

/// The board's picture and the layer over it, and the title screen's shades, written into a folder.
fn write_boot_art(folder: &Path) -> Result<(), Error> {
    let (still, live) = CircuitBoard::drawn();
    let mut live_text = [COMMENT_START, HEADER, COMMENT_END].concat();
    live.write(&mut live_text);
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join(PICTURE_FILE), picture(&still)?)?;
    std::fs::write(folder.join(LIVE_FILE), live_text)?;
    std::fs::write(folder.join(TITLE_FILE), title_screen()?)
}

/// A drawing as a JPEG, its pixels the picture's scale to each of its units.
fn picture(drawing: &Element) -> Result<Vec<u8>, Error> {
    let mut text = String::new();
    drawing.write(&mut text);
    let tree =
        Tree::from_str(&text, &Options::default(), &Resolvers::default()).map_err(Error::other)?;
    let size = tree.size().to_int_size().scale_by(PICTURE_SCALE);
    let width = size.and_then(|size| u16::try_from(size.width()).ok());
    let height = size.and_then(|size| u16::try_from(size.height()).ok());
    let (Some(width), Some(height)) = (width, height) else {
        return Err(Error::other(NO_SIZE));
    };
    let mut pixels =
        Pixmap::new(width.into(), height.into()).ok_or_else(|| Error::other(NO_SIZE))?;
    let scale = Transform::from_scale(PICTURE_SCALE, PICTURE_SCALE);
    resvg::render(&tree, scale, &mut pixels.as_mut());
    let mut jpeg = Vec::new();
    Encoder::new(&mut jpeg, PICTURE_QUALITY)
        .encode(pixels.data(), width, height, ColorType::Rgba)
        .map_err(Error::other)?;
    Ok(jpeg)
}

/// An SVG of the whole board, as wide and tall as named.
fn drawing(width: &str, height: &str) -> Element {
    let view = [0.0, 0.0, WIDTH, HEIGHT].map(number).join(POINTS_JOIN);
    Element::new(
        SVG,
        &[
            (XMLNS, SVG_SPACE),
            (VIEW_BOX, &view),
            (ASPECT, ASPECT_SLICE),
            (WIDTH_NAME, width),
            (HEIGHT_NAME, height),
        ],
    )
}

impl CircuitBoard {
    /// The board drawn in its two layers: all that never changes, and what the page lights with
    /// the printed words over it.
    fn drawn() -> (Element, Element) {
        let mut parts = group(PARTS_CLASS);
        parts.set(FILTER_NAME, &url(SHADOW));
        let mut board = CircuitBoard {
            random: Random::new(SEED),
            copper: Copper::default(),
            pads: group(PADS_CLASS),
            silk: group(SILK_CLASS),
            parts,
            lettering: group(PRINT_CLASS),
            glows: group(GLOWS_CLASS),
            display: group(DISPLAY_MODULE_CLASS),
            sides: Vec::new(),
            references: HashMap::new(),
            marked: 0,
        };
        for placed in PLACED {
            board.place(placed);
        }
        for (passive, turn, rows) in ROWS {
            for &(first, count, step) in rows {
                for index in 0..count {
                    let along = index as f64;
                    let at = (first.0 + step.0 * along, first.1 + step.1 * along);
                    board.passive(passive, at, turn);
                }
            }
        }
        for side in std::mem::take(&mut board.sides) {
            board.copper.route_side(&mut board.random, &side);
        }
        board.copper.wander(&mut board.random);
        board.svg()
    }

    fn place(&mut self, placed: &Placed) {
        match *placed {
            Placed::Display(at) => self.display(at),
            Placed::Lights(at) => self.lights(at),
            Placed::Chip(chip, at) => self.chip(chip, at),
            Placed::Dip(chip, at) => self.dip(chip, at),
            Placed::Crystal(at) => self.crystal(at),
            Placed::Radial(at, diameter) => self.radial(at, diameter),
            Placed::Can(at, diameter) => self.can(at, diameter),
            Placed::Inductor(at) => self.inductor(at),
            Placed::Header(at, pins) => self.header(at, pins),
            Placed::Hole(at) => self.hole(at),
            Placed::Fiducial(at) => self.fiducial(at),
            Placed::TestPoint(at) => self.test_point(at),
            Placed::Title(at) => self.title(at),
        }
    }

    /// The next reference of a letter, as the silkscreen prints it.
    fn reference(&mut self, letter: &'static str) -> String {
        let count = self.references.entry(letter).or_default();
        *count += 1;
        [letter, &count.to_string()].concat()
    }

    /// The board in its layers, bottom to top. Never changing, drawn at the board's size: the
    /// mask over bare board, the copper raised under it, the pads, the silkscreen, and the parts
    /// with their shadows. Over it, filling the page: the printed words, the glows, the display,
    /// and the room's light over all.
    fn svg(mut self) -> (Element, Element) {
        let mut still = drawing(&number(WIDTH), &number(HEIGHT));
        let mut definitions = materials::definitions();
        definitions.children.push(self.copper.clearance());
        still.children.push(definitions);
        rect(&mut still, WHOLE, MASK).set(FILTER_NAME, &url(TEXTURE));
        still.children.push(self.copper.under_mask());
        self.copper.bare_vias(&mut self.pads);
        still.children.extend([self.pads, self.silk, self.parts]);
        let mut live = drawing(FULL, FULL);
        live.children.push(materials::definitions());
        live.children
            .extend([self.lettering, self.glows, self.display]);
        rect(&mut live, WHOLE, &url(ROOM_LIGHT));
        (still, live)
    }
}
