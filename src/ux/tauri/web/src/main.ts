// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page: the window's description, asked for once and then after every input, drawn as it is given. The tests'
// door is in the tests' build of the page alone (`npm run build-for-tests`), left out of the program's.
import './generated/measures.css';
import '../styles/tokens.css';
import '../styles/glass.css';
import '../styles/shell.css';
import '../styles/frame.css';
import '../styles/files.css';
import '../styles/patterns.css';
import '../styles/widgets.css';
import '../styles/boot.css';
import { app } from '../../tauri.conf.json';
import { apply, drawAgain, forgetPictures } from './apply';
import { connect } from './bridge';
import { listenForInputs } from './input';
import { watchLights } from './lights';
import { listenForBoot } from './shell/Boot';
import { fitCharactersToOneCell, loadCellFont } from './widgets/oneCellCharacters';

/** The mode of the tests' build of the page. */
const TESTS_BUILD = 'test';
/** The window's least size, in the page's pixels, declared once in the window program's configuration, and the
 * properties the style sheet reads it by. */
const [MAIN_WINDOW] = app.windows;
const LEAST_WIDTH = '--window-least-width';
const LEAST_HEIGHT = '--window-least-height';

/** The page never drawn smaller than the window's least size. */
function showLeastSize(): void {
  if (!MAIN_WINDOW) {
    return;
  }
  const root = document.documentElement.style;
  root.setProperty(LEAST_WIDTH, `${MAIN_WINDOW.minWidth}px`);
  root.setProperty(LEAST_HEIGHT, `${MAIN_WINDOW.minHeight}px`);
}

showLeastSize();
listenForBoot();
listenForInputs();
if (import.meta.env.MODE === TESTS_BUILD) {
  void import('./tests/door').then((door) => {
    door.openDoor();
  });
}
fitCharactersToOneCell();
loadCellFont(drawAgain);
void connect((description) => {
  apply(description);
  watchLights();
}, forgetPictures);
