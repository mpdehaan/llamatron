// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What a part of an instrument shows, by its kind: on its tile, and large beside its settings.
import { type PartDrawing, PartDrawingKinds } from '../generated/descriptions';
import { CurvePicture, LargePicture } from './CurvePicture';
import { OutputPicture } from './OutputPicture';
import { PartFigure } from './PartFigure';
import { RouteFlows } from './RouteFlows';

/** A part's drawing on its tile, a picture's curves as high as the part's level, in percent of its loudest. */
export function TileDrawing({ drawing, level }: { drawing: PartDrawing; level: number }) {
  switch (drawing.kind) {
    case PartDrawingKinds.Pictures:
      return (
        <>
          {drawing.drawn.map((picture) => (
            <CurvePicture picture={picture} level={level} />
          ))}
        </>
      );
    case PartDrawingKinds.Figure:
      return <PartFigure figure={drawing.drawn} />;
    case PartDrawingKinds.Flows:
      return <RouteFlows flows={drawing.drawn} names="short" />;
    case PartDrawingKinds.Output:
      return <OutputPicture output={drawing.drawn} />;
  }
}

/** Whether a part has anything to show large: a figure says no more there than on its tile. */
export function hasLarge(drawing: PartDrawing): boolean {
  switch (drawing.kind) {
    case PartDrawingKinds.Pictures:
      return drawing.drawn.length > 0;
    case PartDrawingKinds.Figure:
      return false;
    case PartDrawingKinds.Flows:
      return drawing.drawn.flows.length > 0;
    case PartDrawingKinds.Output:
      return true;
  }
}

/** A part's drawing large: each picture under its name, the others alone. */
function Large({ drawing }: { drawing: PartDrawing }) {
  switch (drawing.kind) {
    case PartDrawingKinds.Pictures:
      return (
        <>
          {drawing.drawn.map((picture) => (
            <LargePicture picture={picture} />
          ))}
        </>
      );
    case PartDrawingKinds.Figure:
      return null;
    case PartDrawingKinds.Flows:
      return (
        <div class="large-picture">
          <RouteFlows flows={drawing.drawn} names="whole" />
        </div>
      );
    case PartDrawingKinds.Output:
      return (
        <div class="large-picture">
          <OutputPicture output={drawing.drawn} />
        </div>
      );
  }
}

/** The room beside a part's settings with the part's drawing large in it. */
export function LargeDrawing({ drawing }: { drawing: PartDrawing }) {
  return (
    <div class="large-pictures">
      <Large drawing={drawing} />
    </div>
  );
}
