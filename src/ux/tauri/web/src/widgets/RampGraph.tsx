// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The graph of a ramp in and a ramp out beside their settings: its lines and the light shading under its line, drawn to
// the size of its room, and over them its squares and its texts, each at its place in it.
import type { RampPicture, RampPictureRun, RampPictureSquare, RampPictureText } from '../generated/descriptions';
import { tokenOf } from './tokens';

/** The style sheet's token of the parts that the graph's width and its height are counted in, written from the Rust. */
const SIDE_TOKEN = '--part-picture-side';
/** A whole, in the percent that a style places by. */
const WHOLE = 100;
/** The share of the graph's height that the top of a beat's short line is at. */
const BEAT_TOP_SHARE = 0.97;

/** A place on the graph as a style takes it. */
function placed(share: number, side: number): string {
  return `${(share / side) * WHOLE}%`;
}

/** The points of the line's runs as a shape's attribute writes them. */
function pointsOf(run: RampPictureRun): string {
  return run.points.map(([across, down]) => `${across},${down}`).join(' ');
}

/** The area under the line, down to the graph's foot. */
function underLine(runs: RampPictureRun[], side: number): string {
  return `0,${side} ${runs.map(pointsOf).join(' ')} ${side},${side}`;
}

/** The lines of the graph, in the parts its place numbers count. */
function Lines({ picture, side }: { picture: RampPicture; side: number }) {
  const { levels, bars, beats, runs } = picture;
  return (
    <svg viewBox={`0 0 ${side} ${side}`} preserveAspectRatio="none" aria-hidden="true">
      {runs.length > 0 && <polygon class="ramp-shade" points={underLine(runs, side)} />}
      {levels.map(({ down, is_full: isFull }) => (
        <line class={isFull ? 'full-level' : 'level'} x1={0} x2={side} y1={down} y2={down} />
      ))}
      {bars.map(({ across }) => (
        <line class="bar-line" x1={across} x2={across} y1={0} y2={side} />
      ))}
      {beats.map((across) => (
        <line class="beat-mark" x1={across} x2={across} y1={side * BEAT_TOP_SHARE} y2={side} />
      ))}
      {runs.map((run) => (
        <polyline class={run.is_dashed ? 'ramp-line dashed' : 'ramp-line'} points={pointsOf(run)} />
      ))}
    </svg>
  );
}

function Square({ square, side }: { square: RampPictureSquare; side: number }) {
  const place = { left: placed(square.across, side), top: placed(square.down, side) };
  return <span class={square.is_hollow ? 'ramp-square hollow' : 'ramp-square'} style={place} />;
}

function RampText({ shown, side }: { shown: RampPictureText; side: number }) {
  const place = { left: placed(shown.across, side), top: placed(shown.down, side) };
  return (
    <span class={shown.is_leftward ? 'ramp-text leftward' : 'ramp-text'} style={place}>
      {shown.text}
    </span>
  );
}

/** The graph beside a column's ramps. */
export function RampGraph({ picture }: { picture: RampPicture }) {
  const side = tokenOf(SIDE_TOKEN);
  return (
    <div class="ramp-graph">
      <div class="ramp-plot">
        <Lines picture={picture} side={side} />
        {picture.levels.map(({ down, text, is_full: isFull }) => (
          <span class={isFull ? 'level-mark full' : 'level-mark'} style={{ top: placed(down, side) }}>
            {text}
          </span>
        ))}
        {picture.bars.map(({ across, text }) => (
          <span class="bar-mark" style={{ left: placed(across, side) }}>
            {text}
          </span>
        ))}
        {picture.squares.map((square) => (
          <Square square={square} side={side} />
        ))}
        {picture.texts.map((shown) => (
          <RampText shown={shown} side={side} />
        ))}
      </div>
    </div>
  );
}
