// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A curve that bends a sound, stored as a table with its antiderivative and read as its average over the span from one
//! sample to the next, which leaves far fewer stray tones than its value at each sample.
//!
//! Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic, "Reducing the aliasing of nonlinear waveshaping
//! using continuous-time convolution" (DAFx 2016), and Bilbao, Esqueda, Parker and Välimäki, "Antiderivative antialiasing
//! for memoryless nonlinearities" (IEEE SPL 2017); our own implementation. A reading takes the same time however far the
//! sound moves.

use llamatron_math::constants::units::PAIR;

use crate::dsp::HALF;

/// The coefficients of a cell: the antiderivative over it, as a cubic of the place in it.
const COEFFICIENTS: usize = 4;
/// Under this span the average is the curve's value in the middle, since a difference of two nearly equal numbers has
/// no accuracy left.
const CLOSEST_INPUTS: f64 = 1e-5;
/// What the correction of the trapezoidal rule by its ends' slopes is divided by (Euler and Maclaurin), and the points
/// that a slope is read across.
const SLOPE_DIVISOR: f64 = 12.0;
const SLOPE_POINTS: f64 = 2.0;
/// The powers of a cubic, as the slope of each term takes them.
const TWICE: f64 = 2.0;
const THRICE: f64 = 3.0;

/// The inputs that a table spans, and how many points it has.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TableSpan {
    pub(crate) lowest: f64,
    pub(crate) highest: f64,
    pub(crate) points: usize,
}

impl TableSpan {
    /// The input at a point.
    pub(crate) fn input(&self, point: usize) -> f64 {
        self.lowest + self.step() * point as f64
    }

    /// How far two points are from each other.
    fn step(&self) -> f64 {
        (self.highest - self.lowest) / (self.points - 1) as f64
    }
}

/// A curve as a table. Outside its span it stays at its end's value.
#[derive(Clone, Debug)]
pub(crate) struct AveragedTable {
    cells: Vec<[f64; COEFFICIENTS]>,
    lowest: f64,
    highest: f64,
    cells_a_unit: f64,
    first_value: f64,
    last_value: f64,
}

impl AveragedTable {
    /// The table of a curve's values at the points of a span, at least three.
    pub(crate) fn new(span: TableSpan, values: &[f64]) -> AveragedTable {
        let step = span.step();
        let last = values.len() - 1;
        let slope = |point: usize| {
            let (before, after) = (point.saturating_sub(1), (point + 1).min(last));
            let across = if after - before == 1 { 1.0 } else { SLOPE_POINTS };
            (values[after] - values[before]) / across
        };
        let mut area = 0.0;
        let mut cells = Vec::with_capacity(last);
        for (point, pair) in values.windows(PAIR).enumerate() {
            let [first, second] = [pair[0], pair[1]].map(|value| value * step);
            let bent = (slope(point + 1) - slope(point)) * step / SLOPE_DIVISOR;
            let under = HALF * (first + second) - bent;
            // The cubic whose ends have the antiderivative's values, and there the curve's own as its slopes.
            cells.push([
                area,
                first,
                THRICE * under - TWICE * first - second,
                first + second - TWICE * under,
            ]);
            area += under;
        }
        AveragedTable {
            cells,
            lowest: span.lowest,
            highest: span.highest,
            cells_a_unit: step.recip(),
            first_value: values[0],
            last_value: values[last],
        }
    }

    /// The cell that an input within the span is in, and its place there from 0 to 1.
    #[inline]
    fn place(&self, input: f64) -> (&[f64; COEFFICIENTS], f64) {
        let along = (input - self.lowest) * self.cells_a_unit;
        let cell = (along as usize).min(self.cells.len() - 1);
        (&self.cells[cell], along - cell as f64)
    }

    /// The antiderivative at an input.
    #[inline]
    fn area(&self, input: f64) -> f64 {
        let within = input.clamp(self.lowest, self.highest);
        let beyond = input - within;
        let end = if beyond > 0.0 { self.last_value } else { self.first_value };
        let ([area, value, second, third], share) = self.place(within);
        area + share * (value + share * (second + share * third)) + beyond * end
    }

    /// The curve at an input.
    #[inline]
    pub(crate) fn value(&self, input: f64) -> f64 {
        self.value_and_slope(input).0
    }

    /// The curve at an input, and how steep it is there.
    #[inline]
    pub(crate) fn value_and_slope(&self, input: f64) -> (f64, f64) {
        let within = input.clamp(self.lowest, self.highest);
        let ([_, value, second, third], share) = self.place(within);
        let bend = THRICE * third * share;
        let out = (value + share * (TWICE * second + bend)) * self.cells_a_unit;
        let slope = TWICE * (second + bend) * self.cells_a_unit * self.cells_a_unit;
        (out, if within == input { slope } else { 0.0 })
    }

    /// An input with the antiderivative there, from where an average can go on.
    pub(crate) fn reached(&self, input: f64) -> ReachedInput {
        ReachedInput { input, area: self.area(input) }
    }

    /// The curve's average over the span from the input reached last to another, which is then the last.
    #[inline]
    pub(crate) fn average_to(&self, last: &mut ReachedInput, to: f64) -> f64 {
        let from = *last;
        *last = ReachedInput { input: to, area: self.area(to) };
        let span = to - from.input;
        if span.abs() < CLOSEST_INPUTS {
            return self.value(HALF * (from.input + to));
        }
        (last.area - from.area) / span
    }
}

/// The input that a table was read up to, and the antiderivative there, which the next reading needs again.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReachedInput {
    pub(crate) input: f64,
    area: f64,
}

impl ReachedInput {
    /// Whether both are numbers.
    pub(crate) fn is_finite(&self) -> bool {
        self.input.is_finite() && self.area.is_finite()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::SQUARED;

    /// How far from 0 the table reaches either way.
    const END: f64 = 4.0;

    /// A table of a curve over its whole span.
    fn table(curve: impl Fn(f64) -> f64) -> AveragedTable {
        let points = 384;
        let span = TableSpan { lowest: -END, highest: END, points };
        let values: Vec<f64> = (0..span.points).map(|point| curve(span.input(point))).collect();
        AveragedTable::new(span, &values)
    }

    /// A table gives its curve, the curve's slope and the curve's average over a span near or far, by the formulas of
    /// the hyperbolic tangent; outside its span it stays at its end's value.
    #[test]
    fn a_table_gives_its_curve_and_its_average() {
        let table = table(f64::tanh);
        let (near, near_slope) = (2e-6, 2e-3);
        let inputs = [-3.9, -1.234, -0.01, 0.0, 0.777, 2.5];
        for input in inputs {
            let (value, slope) = table.value_and_slope(input);
            assert!((value - input.tanh()).abs() < near, "{input}: {value}");
            assert!((slope - input.cosh().powi(-SQUARED)).abs() < near_slope, "{input}: {slope}");
        }
        let average = |from: f64, to: f64| (to.cosh().ln() - from.cosh().ln()) / (to - from);
        let spans = [(-3.0, 3.5), (0.2, 0.21), (1.0, 1.0001), (-0.5, -3.99)];
        for (from, to) in spans {
            let found = table.average_to(&mut table.reached(from), to);
            assert!((found - average(from, to)).abs() < near, "{from} to {to}: {found}");
        }
        let end = END.tanh();
        let (outside, further, both) = ((6.0, 9.0), -9.0, 20.0);
        for ((from, to), expected) in
            [(outside, end), ((further, further), -end), ((-both, both), 0.0)]
        {
            let found = table.average_to(&mut table.reached(from), to);
            assert!((found - expected).abs() < near, "{from} to {to}: {found}");
        }
    }
}
