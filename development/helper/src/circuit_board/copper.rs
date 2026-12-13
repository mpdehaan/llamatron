// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The board's copper under the solder mask, routed as a board's designer routes it: runs of
//! parallel traces leaving a chip's side, spreading from its pitch, turning at 45 degrees and
//! ending in staggered vias; runs wandering the open board between vias; and ground poured over
//! the open board, kept a gap from all other copper. A run is placed only where it keeps its gap
//! from every trace, via and part already there, so that no two traces of the top side cross.

use llamatron_exporters::xml::Element;
use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::dsp::Random;

use super::plan::Point;
use super::svg::{circle, group, polygon, polyline, rect, round, url, LineStroke, Rect};
use super::WHOLE;
use crate::constants::board::{
    ACROSS_SHARE, BARE_VIAS, BEVELED_CORNERS, BLACK, CLEARANCE, EDGE, EVEN, FILTER_NAME, GAP,
    HEIGHT, HOLE_COLOR, ID, MASK_COPPER, MASK_ELEMENT, MASK_NAME, OPACITY, POURS, POUR_BEVEL,
    POUR_GAP, POWER, POWER_SHARE, RAISED, RELIEF, RUN_JOG, RUN_LEADS, RUN_SHARE, RUN_STRAIGHT,
    SIGNAL, SOLDER, SPREAD, STAGGER, UNITS, USER_SPACE, VIA, WANDER_JOG, WANDER_STRAIGHT,
    WANDER_TRACES, WANDER_TRIES, WHITE, WIDTH,
};

/// How many times a run from a chip's side is tried, each shorter, before its leads are left.
const RUN_TRIES: usize = 4;
/// How far a run leaves its pads straight before it spreads.
const RUN_LEAVE: (f64, f64) = (3.0, 7.0);
/// The share of runs that jog, and the most jogs a wandering run takes.
const JOG_SHARE: f64 = 0.7;
const MOST_JOGS: f64 = 2.0;
/// A tented via's dimple, darker than the copper: its opacity.
const DIMPLE_OPACITY: &str = "0.55";
/// The least length a straight stretch has.
const SHORTEST: f64 = 4.0;

/// A box on the board, by its top left and bottom right corners.
#[derive(Clone, Copy)]
pub(crate) struct BoardArea {
    low: Point,
    high: Point,
}

impl BoardArea {
    pub(crate) fn around((x, y): Point, (width, height): Point, margin: f64) -> BoardArea {
        let (half_width, half_height) = (width / 2.0 + margin, height / 2.0 + margin);
        BoardArea {
            low: (x - half_width, y - half_height),
            high: (x + half_width, y + half_height),
        }
    }

    fn contains(&self, (x, y): Point, margin: f64) -> bool {
        let (low, high) = (self.low, self.high);
        let is_across = x > low.0 - margin && x < high.0 + margin;
        is_across && y > low.1 - margin && y < high.1 + margin
    }

    /// Whether a segment passes through the box's inside, more than touching its edge.
    fn is_crossed_by(&self, from: Point, to: Point) -> bool {
        let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
        let delta = (to.0 - from.0, to.1 - from.1);
        let sides = [
            (-delta.0, from.0 - self.low.0),
            (delta.0, self.high.0 - from.0),
            (-delta.1, from.1 - self.low.1),
            (delta.1, self.high.1 - from.1),
        ];
        for (toward, room) in sides {
            if toward == 0.0 {
                if room <= 0.0 {
                    return false;
                }
                continue;
            }
            let at = room / toward;
            if toward < 0.0 {
                enter = enter.max(at);
            } else {
                leave = leave.min(at);
            }
        }
        leave - enter > f64::EPSILON
    }

    /// The box as the shape drawn, grown by a margin.
    fn shape(&self, margin: f64) -> Rect {
        let size = (self.high.0 - self.low.0, self.high.1 - self.low.1);
        let shape = Rect {
            corner: self.low,
            size,
            radius: 0.0,
        };
        shape.grown(margin).rounded(margin)
    }
}

/// A trace: the points it passes, and its width.
struct Trace {
    path: Vec<Point>,
    width: f64,
}

/// How the solder mask meets a via: covering it, or leaving it bare and tinned.
#[derive(Clone, Copy, PartialEq)]
enum Mask {
    Tented,
    Bare,
}

/// A via: its middle, its ring's and its hole's radius, and how the mask meets it.
struct Via {
    at: Point,
    size: (f64, f64),
    mask: Mask,
}

impl Via {
    fn new(at: Point, mask: Mask) -> Via {
        Via {
            at,
            size: VIA,
            mask,
        }
    }
}

/// A trace with the vias it ends in.
struct TraceRoute {
    trace: Trace,
    vias: Vec<Via>,
}

/// A stretch of a run: straight on, or a slant at 45 degrees moving a trace sideways by a length.
#[derive(Clone, Copy)]
enum Stretch {
    Straight(f64),
    Slant(f64),
}

/// Where a run starts: at a chip's pads, inside its keep-out, or on the open board.
#[derive(Clone, Copy, PartialEq)]
enum Start {
    AtPads,
    Open,
}

/// A run's way from a side's pads: how far it leaves them straight before it spreads, and its
/// stretches once spread.
struct Run {
    leave: f64,
    stretches: Vec<Stretch>,
}

/// Where a chip's side of leads ends: each lead's pad's outer end, the way out of the chip, the
/// way along the side as the leads count up, and how far apart the leads stand.
pub(crate) struct LeadSide {
    pub(crate) ends: Vec<Point>,
    pub(crate) out: Point,
    pub(crate) along: Point,
    pub(crate) pitch: f64,
}

/// The copper: its traces and vias, the parts' keep-outs no copper enters, and the pads the
/// poured ground keeps its gap from.
#[derive(Default)]
pub(crate) struct Copper {
    traces: Vec<Trace>,
    vias: Vec<Via>,
    keep_outs: Vec<BoardArea>,
    pads: Vec<BoardArea>,
}

impl Copper {
    pub(crate) fn keep_out(&mut self, area: BoardArea) {
        self.keep_outs.push(area);
    }

    pub(crate) fn pad(&mut self, area: BoardArea) {
        self.pads.push(area);
    }

    /// A chip's side, its leads taken in runs, each run tried shorter until it fits or is left.
    pub(crate) fn route_side(&mut self, random: &mut Random, side: &LeadSide) {
        let mut first = 0;
        while first < side.ends.len() {
            if random.uniform() > RUN_SHARE {
                first += 1;
                continue;
            }
            let most = side.ends.len() - first;
            let count = (random.between(RUN_LEADS.0, RUN_LEADS.1) as usize).min(most);
            let ends = &side.ends[first..first + count];
            let leave = random.between(RUN_LEAVE.0, RUN_LEAVE.1);
            let mut reach = 1.0;
            for _ in 0..RUN_TRIES {
                let run = Run {
                    leave,
                    stretches: run_stretches(random, reach),
                };
                if self.place_run(ends, side, &run) {
                    break;
                }
                reach *= 0.5;
            }
            first += count + 1;
        }
    }

    /// A run from a side's ends: each trace leaves straight, spreads to the run's pitch, takes the
    /// run's stretches, and ends in a via staggered from its neighbor's; placed whole where it
    /// fits.
    fn place_run(&mut self, ends: &[Point], side: &LeadSide, run: &Run) -> bool {
        let middle = (ends.len() as f64 - 1.0) / 2.0;
        let spread = SPREAD - side.pitch;
        let widest = middle * spread.abs();
        let mut routes = Vec::new();
        for (index, &end) in ends.iter().enumerate() {
            let shift = (index as f64 - middle) * spread;
            let mut stretches = vec![
                Stretch::Straight(run.leave),
                Stretch::Slant(shift),
                Stretch::Straight(widest - shift.abs() + SHORTEST),
            ];
            stretches.extend_from_slice(&run.stretches);
            stretches.push(Stretch::Straight(staggered(index)));
            let path = walk(end, (side.out, side.along), &stretches);
            let via = Via::new(path[path.len() - 1], Mask::Tented);
            let trace = Trace {
                path,
                width: SIGNAL,
            };
            routes.push(TraceRoute {
                trace,
                vias: vec![via],
            });
        }
        self.place(routes, Start::AtPads)
    }

    /// Runs wandering the open board between vias, as many as fit of the tries.
    pub(crate) fn wander(&mut self, random: &mut Random) {
        for _ in 0..WANDER_TRIES {
            let routes = wandering_run(random);
            self.place(routes, Start::Open);
        }
    }

    /// Routes added where each keeps its gap from all copper and parts, a run that leaves a
    /// chip's pads excepted from the keep-out its first stretch leaves.
    fn place(&mut self, routes: Vec<TraceRoute>, start: Start) -> bool {
        let skip = usize::from(start == Start::AtPads);
        let fits = routes.iter().all(|route| {
            let vias_fit = route.vias.iter().all(|via| self.fits_via(via));
            self.fits_trace(&route.trace, skip) && vias_fit
        });
        if !fits || crowds(&routes) {
            return false;
        }
        for route in routes {
            self.traces.push(route.trace);
            self.vias.extend(route.vias);
        }
        true
    }

    /// Whether a trace keeps its gap from all copper and keeps out of the parts, but for the
    /// first stretches leaving the keep-out they start in.
    fn fits_trace(&self, trace: &Trace, skip: usize) -> bool {
        let half = trace.width / 2.0;
        let segments_fit = trace.path.windows(PAIR).enumerate().all(|(index, pair)| {
            let enters = self.keep_outs.iter().any(|area| {
                let is_left = index < skip && area.contains(pair[0], 0.0);
                !is_left && area.is_crossed_by(pair[0], pair[1])
            });
            !enters && self.is_open(pair[0], pair[1], half)
        });
        let on_board = trace
            .path
            .iter()
            .all(|&point| is_on_board(point, trace.width));
        segments_fit && on_board
    }

    fn fits_via(&self, via: &Via) -> bool {
        let radius = via.size.0;
        let in_part = self
            .keep_outs
            .iter()
            .any(|area| area.contains(via.at, radius));
        is_on_board(via.at, radius) && !in_part && self.is_open(via.at, via.at, radius)
    }

    /// Whether a segment of a half width keeps its gap from every trace and via.
    fn is_open(&self, from: Point, to: Point, half: f64) -> bool {
        let clear_of_traces = self.traces.iter().all(|trace| {
            let least = half + trace.width / 2.0 + GAP;
            let near = |pair: &[Point]| distance(from, to, pair[0], pair[1]) < least;
            !trace.path.windows(PAIR).any(near)
        });
        let clear_of_vias = self.vias.iter().all(|via| {
            let least = half + via.size.0 + GAP;
            distance(from, to, via.at, via.at) >= least
        });
        clear_of_traces && clear_of_vias
    }

    /// The copper drawn under the mask, raised where it stands: the poured ground with its gaps,
    /// the traces, and the tented vias' rings, each with its dimple.
    pub(crate) fn under_mask(&self) -> Element {
        let mut copper = group(RAISED);
        copper.set(FILTER_NAME, &url(RAISED));
        let mut pours = group(CLEARANCE);
        pours.set(MASK_NAME, &url(CLEARANCE));
        for pour in POURS {
            polygon(&mut pours, &beveled(pour), MASK_COPPER);
        }
        copper.children.push(pours);
        for trace in &self.traces {
            let stroke = LineStroke {
                color: MASK_COPPER,
                width: trace.width,
            };
            polyline(&mut copper, &trace.path, stroke);
        }
        for via in self.vias.iter().filter(|via| via.mask == Mask::Tented) {
            let (ring, hole) = via.size;
            circle(&mut copper, round(via.at, ring), MASK_COPPER);
            let dimple = circle(&mut copper, round(via.at, hole), RELIEF);
            dimple.set(OPACITY, DIMPLE_OPACITY);
        }
        copper
    }

    /// The pour's mask: white where ground may pour, black a gap round every trace, via and pad.
    pub(crate) fn clearance(&self) -> Element {
        let mut mask = Element::new(MASK_ELEMENT, &[(ID, CLEARANCE), (UNITS, USER_SPACE)]);
        rect(&mut mask, WHOLE, WHITE);
        for trace in &self.traces {
            let stroke = LineStroke {
                color: BLACK,
                width: trace.width + POUR_GAP * 2.0,
            };
            polyline(&mut mask, &trace.path, stroke);
        }
        for via in &self.vias {
            circle(&mut mask, round(via.at, via.size.0 + POUR_GAP), BLACK);
        }
        for pad in &self.pads {
            rect(&mut mask, pad.shape(POUR_GAP), BLACK);
        }
        mask
    }

    /// The vias the mask leaves bare: tinned rings round their holes.
    pub(crate) fn bare_vias(&self, parent: &mut Element) {
        for via in self.vias.iter().filter(|via| via.mask == Mask::Bare) {
            let (ring, hole) = via.size;
            circle(parent, round(via.at, ring), &url(SOLDER));
            circle(parent, round(via.at, hole), HOLE_COLOR);
        }
    }
}

/// A pour's corners, its corners beveled.
fn beveled((left, top, right, bottom): (f64, f64, f64, f64)) -> [Point; BEVELED_CORNERS] {
    let bevel = POUR_BEVEL;
    [
        (left + bevel, top),
        (right - bevel, top),
        (right, top + bevel),
        (right, bottom - bevel),
        (right - bevel, bottom),
        (left + bevel, bottom),
        (left, bottom - bevel),
        (left, top + bevel),
    ]
}

/// Whether any route's via stands too near another route's trace.
fn crowds(routes: &[TraceRoute]) -> bool {
    routes.iter().enumerate().any(|(index, route)| {
        let others = routes
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index);
        let mut traces = others.map(|(_, neighbor)| &neighbor.trace);
        traces.any(|trace| route.vias.iter().any(|via| is_near(via, trace)))
    })
}

fn is_near(via: &Via, trace: &Trace) -> bool {
    let least = via.size.0 + trace.width / 2.0 + GAP;
    let near = |pair: &[Point]| distance(via.at, via.at, pair[0], pair[1]) < least;
    trace.path.windows(PAIR).any(near)
}

/// A run the seed sends wandering from a point on the board: across or down, one power trace or
/// a few signals side by side, straight stretches and slants, a via at each end.
fn wandering_run(random: &mut Random) -> Vec<TraceRoute> {
    let start = (
        random.between(EDGE, WIDTH - EDGE),
        random.between(EDGE, HEIGHT - EDGE),
    );
    let sign = if random.uniform() < EVEN { -1.0 } else { 1.0 };
    let ways = if random.uniform() < ACROSS_SHARE {
        ((sign, 0.0), (0.0, 1.0))
    } else {
        ((0.0, sign), (1.0, 0.0))
    };
    let (count, width) = if random.uniform() < POWER_SHARE {
        (1, POWER)
    } else {
        (1 + (random.uniform() * WANDER_TRACES) as usize, SIGNAL)
    };
    let mut route = vec![straight(random, WANDER_STRAIGHT, 1.0)];
    for _ in 0..1 + (random.uniform() * MOST_JOGS) as usize {
        route.push(Stretch::Slant(signed(random, WANDER_JOG)));
        route.push(straight(random, WANDER_STRAIGHT, 1.0));
    }
    let mask = if random.uniform() < BARE_VIAS {
        Mask::Bare
    } else {
        Mask::Tented
    };
    let (out, along) = ways;
    (0..count)
        .map(|index| {
            let lateral = index as f64 * (width + SPREAD - SIGNAL);
            let back = staggered(index);
            let first = (
                start.0 + along.0 * lateral - out.0 * back,
                start.1 + along.1 * lateral - out.1 * back,
            );
            let mut stretches = vec![Stretch::Straight(back)];
            stretches.extend_from_slice(&route);
            stretches.push(Stretch::Straight(back));
            let path = walk(first, ways, &stretches);
            let last = path[path.len() - 1];
            let vias = vec![Via::new(first, mask), Via::new(last, mask)];
            TraceRoute {
                trace: Trace { path, width },
                vias,
            }
        })
        .collect()
}

/// A straight stretch of a length the seed chooses from a range, at a share of it.
fn straight(random: &mut Random, (low, high): Point, share: f64) -> Stretch {
    Stretch::Straight(random.between(low, high) * share)
}

/// The stretches a run takes once spread: straight on, perhaps a slant and straight on again, at
/// a share of their lengths.
fn run_stretches(random: &mut Random, reach: f64) -> Vec<Stretch> {
    let mut stretches = vec![straight(random, RUN_STRAIGHT, reach)];
    if random.uniform() < JOG_SHARE {
        stretches.push(Stretch::Slant(signed(random, RUN_JOG) * reach));
        stretches.push(straight(random, RUN_STRAIGHT, reach));
    }
    stretches
}

/// How much further a run's trace reaches, every other one, so that neighbors' vias stagger.
fn staggered(index: usize) -> f64 {
    if index % PAIR == 1 {
        STAGGER
    } else {
        SHORTEST
    }
}

fn signed(random: &mut Random, (low, high): Point) -> f64 {
    let length = random.between(low, high);
    if random.uniform() < EVEN {
        -length
    } else {
        length
    }
}

/// The points a trace passes from a start, each stretch taken along the way out, a slant moving
/// it along the side as far as it goes on.
fn walk(start: Point, (out, along): (Point, Point), stretches: &[Stretch]) -> Vec<Point> {
    let mut path = vec![start];
    let mut at = start;
    for &stretch in stretches {
        let (forward, sideways) = match stretch {
            Stretch::Straight(length) => (length, 0.0),
            Stretch::Slant(shift) => (shift.abs(), shift),
        };
        if forward == 0.0 {
            continue;
        }
        at = (
            at.0 + out.0 * forward + along.0 * sideways,
            at.1 + out.1 * forward + along.1 * sideways,
        );
        path.push(at);
    }
    path
}

fn is_on_board((x, y): Point, margin: f64) -> bool {
    let reach = EDGE + margin;
    x > reach && x < WIDTH - reach && y > reach && y < HEIGHT - reach
}

/// The least distance between two segments.
fn distance(a: Point, b: Point, c: Point, d: Point) -> f64 {
    if crosses(a, b, c, d) {
        return 0.0;
    }
    let ends = [
        to_segment(a, c, d),
        to_segment(b, c, d),
        to_segment(c, a, b),
        to_segment(d, a, b),
    ];
    ends.into_iter().fold(f64::INFINITY, f64::min)
}

fn to_segment(point: Point, from: Point, to: Point) -> f64 {
    let delta = (to.0 - from.0, to.1 - from.1);
    let length = delta.0 * delta.0 + delta.1 * delta.1;
    let share = if length == 0.0 {
        0.0
    } else {
        let along = (point.0 - from.0) * delta.0 + (point.1 - from.1) * delta.1;
        (along / length).clamp(0.0, 1.0)
    };
    let nearest = (from.0 + delta.0 * share, from.1 + delta.1 * share);
    (point.0 - nearest.0).hypot(point.1 - nearest.1)
}

fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let turn = |p: Point, q: Point, r: Point| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    let (one, two) = (turn(a, b, c), turn(a, b, d));
    let (three, four) = (turn(c, d, a), turn(c, d, b));
    one * two < 0.0 && three * four < 0.0
}
