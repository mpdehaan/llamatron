// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix drawn as what flows from each source to what it moves: a band for each route, as thick as its Amount,
//! all at one scale, the routes of one source and those that move one thing ending together at its one name.

use llamatron_model::pages::matrix_table::NamedRoute;
use llamatron_synthesis::synth::matrix::MOST_AMOUNT;
use serde::Serialize;
use ts_rs::TS;

use crate::part_picture::PART_PICTURE_SIDE;

/// How thick the band of a route at its full Amount is at most, how high a name's line is at most, there where a route has
/// a Via, whose name is over its band, and the space between two names, all in parts of the drawing's height.
const FULL_BAND: f64 = 440.0;
const HIGHEST_LINE: f64 = 300.0;
const HIGHEST_LINE_WITH_VIA: f64 = 620.0;
const NAME_SPACE: f64 = 100.0;
/// The thinnest band, so that a route at a small Amount is seen.
const THINNEST_BAND: f64 = 30.0;
/// The most routes that a tile has the room to name.
const MOST_NAMED_ON_TILE: usize = 5;
/// What separates the part that a name begins with, such as a filter, from what the route moves there.
const PART_SEPARATOR: &str = " / ";

/// A name beside the bands that end at it: whole, and without the part that it begins with; and its middle from the
/// drawing's top.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct FlowEnd {
    pub name: String,
    pub short_name: String,
    pub middle: u16,
}

/// A route's band: the number of its slot in the Mod Matrix, from 0; the name of its Via, where it has one; its middle at
/// the source's end and at the other from the drawing's top; and how thick it is.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct RouteFlow {
    pub slot: usize,
    pub via: Option<String>,
    pub from: u16,
    pub to: u16,
    pub thickness: u16,
}

/// The routes that read something and move something: their sources from the top, what they move from the top, their
/// bands, and whether a tile has the room to name them.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct RouteFlows {
    pub sources: Vec<FlowEnd>,
    pub destinations: Vec<FlowEnd>,
    pub flows: Vec<RouteFlow>,
    pub is_named_on_tile: bool,
}

impl FlowEnd {
    fn new(name: &str, middle: f64) -> FlowEnd {
        let short_name = name.rsplit(PART_SEPARATOR).next().unwrap_or(name);
        FlowEnd {
            name: name.to_string(),
            short_name: short_name.to_string(),
            middle: middle.round() as u16,
        }
    }
}

/// The routes that end at one name, by their places among the routes, and how high they are together there.
struct NameGroup<'r> {
    name: &'r str,
    routes: Vec<usize>,
    height: f64,
}

/// Where the ends of the bands on one side are: each name with its middle, from the top, and each route's own middle.
struct PlacedSide<'r> {
    names: Vec<(&'r str, f64)>,
    middles: Vec<f64>,
}

impl<'r> PlacedSide<'r> {
    /// Groups placed one under another about the middle of the drawing, each at least a line high, the bands of a group
    /// touching one another about the group's middle.
    fn new(groups: Vec<NameGroup<'r>>, heights: &[f64], line: f64) -> PlacedSide<'r> {
        let side = f64::from(PART_PICTURE_SIDE);
        let spaces = NAME_SPACE * groups.len().saturating_sub(1) as f64;
        let taken: f64 = groups.iter().map(|group| group.height.max(line)).sum();
        let mut top = (side - taken - spaces) / 2.0;
        let mut placed = PlacedSide { names: Vec::new(), middles: vec![0.0; heights.len()] };
        for NameGroup { name, routes, height } in groups {
            let room = height.max(line);
            let mut band_top = top + (room - height) / 2.0;
            for route in routes {
                placed.middles[route] = band_top + heights[route] / 2.0;
                band_top += heights[route];
            }
            placed.names.push((name, top + room / 2.0));
            top += room + NAME_SPACE;
        }
        placed
    }

    fn into_ends(self) -> Vec<FlowEnd> {
        self.names.into_iter().map(|(name, middle)| FlowEnd::new(name, middle)).collect()
    }
}

/// The routes in groups of one name each, in the order that the names come in.
fn grouped<'r>(names: impl Iterator<Item = &'r str>, heights: &[f64]) -> Vec<NameGroup<'r>> {
    let mut groups: Vec<NameGroup<'r>> = Vec::new();
    for (route, name) in names.enumerate() {
        match groups.iter_mut().find(|group| group.name == name) {
            Some(group) => {
                group.routes.push(route);
                group.height += heights[route];
            }
            None => groups.push(NameGroup { name, routes: vec![route], height: heights[route] }),
        }
    }
    groups
}

impl RouteFlows {
    /// The routes placed: those of one source together in the order of the table, and what they move in the order that
    /// crosses the fewest bands.
    pub fn new(routes: &[NamedRoute]) -> RouteFlows {
        let spaces = NAME_SPACE * routes.len().saturating_sub(1) as f64;
        let even = (f64::from(PART_PICTURE_SIDE) - spaces) / routes.len().max(1) as f64;
        let has_via = routes.iter().any(|route| route.via.is_some());
        let line = even.min(if has_via { HIGHEST_LINE_WITH_VIA } else { HIGHEST_LINE });
        let full = even.min(FULL_BAND);
        let thick = |route: &NamedRoute| {
            let share = route.amount.unsigned_abs() as f64 / MOST_AMOUNT as f64;
            (share * full).max(THINNEST_BAND)
        };
        let bands: Vec<f64> = routes.iter().map(thick).collect();
        let of_sources = grouped(routes.iter().map(|route| route.source.as_str()), &bands);
        let from = PlacedSide::new(of_sources, &bands, line);
        let mut of_moved = grouped(routes.iter().map(|route| route.destination.as_str()), &bands);
        let mean_from = |group: &NameGroup<'_>| {
            let total: f64 = group.routes.iter().map(|route| from.middles[*route]).sum();
            total / group.routes.len() as f64
        };
        of_moved.sort_by(|one, other| mean_from(one).total_cmp(&mean_from(other)));
        for group in &mut of_moved {
            group.routes.sort_by(|one, other| from.middles[*one].total_cmp(&from.middles[*other]));
        }
        let to = PlacedSide::new(of_moved, &bands, line);
        let flow = |(at, route): (usize, &NamedRoute)| RouteFlow {
            slot: route.slot,
            via: route.via.clone(),
            from: from.middles[at].round() as u16,
            to: to.middles[at].round() as u16,
            thickness: bands[at].round() as u16,
        };
        let flows = routes.iter().enumerate().map(flow).collect();
        RouteFlows {
            flows,
            sources: from.into_ends(),
            destinations: to.into_ends(),
            is_named_on_tile: routes.len() <= MOST_NAMED_ON_TILE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(source: &str, destination: &str, amount: i64) -> NamedRoute {
        NamedRoute {
            slot: 0,
            source: source.to_string(),
            via: None,
            destination: destination.to_string(),
            amount,
        }
    }

    /// Two routes of one source and two that move one thing end together at its one name, a band twice as thick for
    /// twice the Amount, and what a route moves is named without its part where the room is small.
    #[test]
    fn routes_that_share_an_end_share_its_name() {
        let (half, full) = (MOST_AMOUNT / 2, MOST_AMOUNT);
        let routes = [
            route("Env 2", "Filter / Cutoff", full),
            route("Env 2", "Filter / Resonance", -half),
            route("Velocity", "Filter / Cutoff", half),
        ];
        let RouteFlows { sources, destinations, flows, is_named_on_tile } =
            RouteFlows::new(&routes);
        let names = |ends: &[FlowEnd]| ends.iter().map(|end| end.short_name.clone()).collect();
        let (sources, moved): (Vec<String>, Vec<String>) = (names(&sources), names(&destinations));
        assert_eq!(sources, ["Env 2", "Velocity"]);
        assert_eq!(moved.len(), destinations.len());
        assert!(moved.contains(&"Cutoff".to_string()) && moved.contains(&"Resonance".to_string()));
        assert_eq!(flows[0].thickness, flows[1].thickness * 2);
        assert!(is_named_on_tile);
    }

    /// Every band is inside the drawing whatever the routes: as many as the Mod Matrix has, each at its full Amount, all
    /// of one source, all moving one thing, or each its own.
    #[test]
    fn every_band_is_inside_the_drawing_and_no_two_of_an_end_cover_each_other() {
        let count = llamatron_synthesis::synth::matrix::MATRIX_SLOTS;
        let named = |number: i64, is_shared: bool| if is_shared { 0 } else { number }.to_string();
        for (one_source, one_moved) in [(false, false), (true, false), (false, true), (true, true)]
        {
            let routes: Vec<NamedRoute> = (0..count)
                .map(|number| {
                    route(&named(number, one_source), &named(number, one_moved), MOST_AMOUNT)
                })
                .collect();
            let drawn = RouteFlows::new(&routes);
            assert!(!drawn.is_named_on_tile);
            for end in [|flow: &RouteFlow| flow.from, |flow: &RouteFlow| flow.to] {
                let mut places: Vec<(u16, u16)> =
                    drawn.flows.iter().map(|flow| (end(flow), flow.thickness)).collect();
                places.sort_unstable();
                let edges = places.iter().map(|(middle, thick)| {
                    (i32::from(*middle) - i32::from(thick / 2), i32::from(middle + thick / 2))
                });
                let edges: Vec<(i32, i32)> = edges.collect();
                let rounding = 1;
                assert!(edges.is_sorted_by(|one, next| one.1 <= next.0 + rounding), "{edges:?}");
                let (first, last) = (edges[0], edges[edges.len() - 1]);
                assert!(first.0 >= 0 && last.1 <= i32::from(PART_PICTURE_SIDE), "{edges:?}");
            }
        }
    }
}
