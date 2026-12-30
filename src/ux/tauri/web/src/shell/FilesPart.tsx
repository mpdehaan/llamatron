// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What a dialog about files shows between its title and its buttons: the folder's path over the box of its rows, the
// line at the foot of that box, and the box a name is typed in beside its label; or, where the dialog is a question,
// the line it says, the file's name in it underlined, and its box where it asks for a name.
import type { UiFileLine, UiPageDescription, UiShownFolder, UiTextBox } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { Look } from '../looks/Look';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { AREA_END } from '../widgets/scrolling';
import { DialogBox, FileNameBox } from './DialogBox';

/** The folder's whole path; one too long for its line is cut at its start, so that the folder shown is always seen. */
function FolderPath({ path }: { path: string }) {
  return (
    <div class="folder-path" title={path}>
      <Icon icon={ICON_DRAWINGS.FolderOpen} />
      <span class="path-end">
        <bdi dir="ltr">{path}</bdi>
      </span>
    </div>
  );
}

type FolderShown = { folder: UiShownFolder; look: UiPageDescription; box: UiTextBox | null; isUnderQuestion: boolean };

/** The folder a dialog asks a file from. The box of its name has the caret where the keys are in it and no question is
 * asked over the dialog. */
export function FolderPart({ folder, look, box, isUnderQuestion }: FolderShown) {
  return (
    <>
      <FolderPath path={folder.path} />
      <div class="folder-list">
        <ScrollFrame frame={{ class: 'folder-rows' }} cursor={look.cursor} end={AREA_END.Anywhere}>
          <Look page={look} />
          {folder.empty !== null && <div class="folder-empty">{folder.empty}</div>}
        </ScrollFrame>
        <div class="folder-foot">{folder.foot}</div>
      </div>
      {box && (
        <div class="name-line">
          <span class="name-label">{folder.name_label}</span>
          <FileNameBox box={box} hasKeys={folder.has_name_keys && !isUnderQuestion} />
        </div>
      )}
    </>
  );
}

/** What a question about a file says, and the box it asks a name in. */
export function QuestionPart({ line, box }: { line: UiFileLine | null; box: UiTextBox | null }) {
  return (
    <div class="question">
      {line && (
        <div>
          {line.before}
          <span class="file-name">{line.name}</span>
          {line.after}
        </div>
      )}
      {box && <DialogBox box={box} />}
    </div>
  );
}
