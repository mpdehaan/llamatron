// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the top, from its left: the sidebar's six mode keys, directly above the sidebar and within its width;
// Back to Arrange, greyed on Arrange; the set's file name, red while the set has changes not saved, in a box of its own width cut at its right with "…", the whole
// name under the pointer, so that nothing after it moves; right after it the set's buttons (Open, Save, its
// File/Global page, Export); the song's button, split in two at a width of its own: its main part the song's name, red
// while the song has changes not saved, cut at its right with "…", the whole name under the pointer, opening the song's settings, and its ▾ dropping down the
// set's songs; the Song wizard, these middle controls in yellow; the stripe, in the color of the page shown, holding
// the status (what the last input told, a refusal lit, cut at its right with "…", the whole under the pointer), taking the room between them and the buttons that play, which
// fill from the bar's right (Preview pattern, where a pattern can be previewed, Play or Listen, Stop and Silence), then
// Keys and the box's small power key (Boot.tsx); and last, farthest right, the clock on a pane of glass, which the
// lights' loop moves. Each button is its icon alone, its words under the pointer
// (the style sheet's). A button that is not shown moves nothing at its right. While
// the keys are on the bar, the button under their cursor is ringed in the cursor's color. Where the window is too
// narrow for them all, the controls after the mode keys show as a run of whole groups, never cut.
import type { ComponentChildren } from 'preact';
import type {
  Command,
  PageGroup,
  StatusMessage,
  UiBarButton,
  UiSidebarDescription,
  UiSongButton,
  UiTopBarDescription,
} from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';
import { itemWithCursor, useFittedRow } from '../widgets/scrolling';
import { SidebarModes } from './Sidebar';

/** The stripe's color on Arrange's own grid, under every page, which belongs to no group of pages. */
const HOME = 'Home';

/** A thing's classes: its own, red while what it names has changes not saved, ringed while under the keys' cursor. */
function marked(own: string, isUnsaved: boolean, isCursor: boolean): string {
  return [own, isUnsaved && 'unsaved', isCursor && 'cursor'].filter(Boolean).join(' ');
}

/** One part of the song's button: its action, what it says under the pointer, and what it shows. */
function SongPart({
  part,
  own,
  cursor,
  children,
}: {
  part: UiBarButton | null;
  own: string;
  cursor: Command | null;
  children: ComponentChildren;
}) {
  if (!part) {
    return null;
  }
  return (
    <span class={marked(own, false, part.action === cursor)} data-action={part.action} title={part.hint}>
      {children}
    </span>
  );
}

function Song({ song, cursor }: { song: UiSongButton; cursor: Command | null }) {
  return (
    <span class="song-button">
      <SongPart part={song.settings} own="song-name" cursor={cursor}>
        <CutText text={song.name} />
      </SongPart>
      <SongPart part={song.songs} own="song-list" cursor={cursor}>
        <span class="picker-mark" />
      </SongPart>
    </span>
  );
}

/** A text cut at its right with "…" where it is too long for its place, its whole text under the pointer, as the text
 * UI cut a name or the status. */
function CutText({ text }: { text: string | undefined }) {
  return (
    <span class="cut-text" title={text}>
      {text}
    </span>
  );
}

/** The status on the stripe, in the glass's type: what the last input told, a refusal lit with its mark. */
function Status({ status }: { status: StatusMessage | null }) {
  const isRefusal = status?.is_refusal ?? false;
  return (
    <span class={isRefusal ? 'status refusal' : 'status'}>
      {isRefusal && <Icon icon={ICONS.refusal} />}
      <CutText text={status?.text} />
    </span>
  );
}

type Bar = {
  bar: UiTopBarDescription | null;
  color: PageGroup | null;
  sidebar: UiSidebarDescription | null;
  status: StatusMessage | null;
};

/** The bar's controls after the sidebar's mode keys, as a row of whole groups that fits the bar: a group that does not
 * fit is hidden whole, never cut, the group under the keys' cursor kept shown, and a chevron at each end with groups
 * past it, a click on it showing the next group that way, as a row of tabs does. */
function Controls({
  bar,
  color,
  status,
}: {
  bar: UiTopBarDescription;
  color: PageGroup | null;
  status: StatusMessage | null;
}) {
  const area = useFittedRow<HTMLDivElement>(itemWithCursor);
  return (
    <>
      <span class="chevron before" data-scroll-run="-1">
        <Icon icon={ICONS.before} />
      </span>
      <div class="bar-controls" ref={area}>
        <ButtonBar buttons={bar.arrange_buttons} cursor={bar.cursor} />
        <span class={marked('set-name', bar.is_set_unsaved, false)}>
          <CutText text={bar.set_name} />
        </span>
        <ButtonBar buttons={bar.set_buttons} cursor={bar.cursor} />
        <Song song={bar.song} cursor={bar.cursor} />
        <ButtonBar buttons={bar.wizard_buttons} cursor={bar.cursor} />
        <span class="stripe" data-page-color={color ?? HOME}>
          <Status status={status} />
        </span>
        <ButtonBar buttons={bar.buttons} cursor={bar.cursor} />
        <span class="clock">{bar.clock_text}</span>
      </div>
      <span class="chevron after" data-scroll-run="1">
        <Icon icon={ICONS.after} />
      </span>
    </>
  );
}

export function TopBar({ bar, color, sidebar, status }: Bar) {
  return (
    <header class="top-bar">
      <SidebarModes sidebar={sidebar} />
      {bar && <Controls bar={bar} color={color} status={status} />}
    </header>
  );
}
