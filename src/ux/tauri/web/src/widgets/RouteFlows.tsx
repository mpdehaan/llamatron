// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The Mod Matrix's routes as what flows from each source to what it moves: a band for each, as thick as its Amount, a
// mark at each of its ends, a minus Amount hollow and dashed; at the left the sources and each band's Amount, at the
// right what the bands move, where there is room for words.
import type { FlowEnd, RouteFlow, RouteFlows as Flows } from '../generated/descriptions';
import { HALF, pictureSide } from './pictureSide';

/** The path of one edge of a band to an end of the drawing, bending halfway from one height to the other. */
function edge(from: number, to: number, { side, end }: { side: number; end: number }): string {
  const middle = side * HALF;
  return `C${middle} ${from} ${middle} ${to} ${end} ${to}`;
}

function Band({ flow, side }: { flow: RouteFlow; side: number }) {
  const { from, to, thickness, is_minus: isMinus } = flow;
  const half = thickness * HALF;
  const top = `M0 ${from - half}${edge(from - half, to - half, { side, end: side })}`;
  const foot = `V${to + half}${edge(to + half, from + half, { side, end: 0 })}Z`;
  const ends = `M0 ${from - half}V${from + half}M${side} ${to - half}V${to + half}`;
  return (
    <>
      <path class={isMinus ? 'flow-band minus' : 'flow-band'} d={`${top}${foot}`} />
      <path class="flow-ends" d={ends} />
    </>
  );
}

/** Texts one under another, each with its middle at a height of the drawing. */
function Texts({ side, shown, at }: { side: number; shown: [string, number][]; at: 'before' | 'after' }) {
  return (
    <div class={`flow-names ${at}`}>
      {shown.map(([text, middle]) => (
        <span style={{ '--middle': middle / side }}>{text}</span>
      ))}
    </div>
  );
}

/** How much of the names shows: their last parts where the routes are few enough, as on a tile, or all of them. */
type FlowsShown = { flows: Flows; names: 'short' | 'whole' };

export function RouteFlows({ flows, names }: FlowsShown) {
  const side = pictureSide();
  const isWhole = names === 'whole';
  const isNamed = isWhole || flows.is_named_on_tile;
  const texts = (ends: FlowEnd[]) =>
    ends.map(({ name, short_name: short, middle }): [string, number] => [isWhole ? name : short, middle]);
  const amounts = flows.flows.map(({ amount, from }): [string, number] => [amount, from]);
  return (
    <div class="route-flows">
      {isNamed && <Texts side={side} shown={texts(flows.sources)} at="before" />}
      {isNamed && <Texts side={side} shown={amounts} at="before" />}
      <svg viewBox={`0 0 ${side} ${side}`} preserveAspectRatio="none" aria-hidden="true">
        {flows.flows.map((flow) => (
          <Band flow={flow} side={side} />
        ))}
      </svg>
      {isNamed && <Texts side={side} shown={texts(flows.destinations)} at="after" />}
    </div>
  );
}
