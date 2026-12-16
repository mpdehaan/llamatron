// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page: the window's description, asked for once and then after every input, drawn as it is given. The tests'
// door is in the tests' build of the page alone (`npm run build-for-tests`), left out of the program's.
import '../styles/tokens.css';
import './generated/measures.css';
import '../styles/glass.css';
import '../styles/shell.css';
import '../styles/widgets.css';
import '../styles/boot.css';
import { apply, drawAgain } from './apply';
import { connect } from './bridge';
import { listenForInputs } from './input';
import { watchLights } from './lights';
import { listenForBoot } from './shell/Boot';
import { fitCharactersToOneCell, loadGlassFont } from './widgets/one_cell_characters';

/** The mode of the tests' build of the page. */
const TESTS_BUILD = 'test';

listenForBoot();
listenForInputs();
if (import.meta.env.MODE === TESTS_BUILD) {
  void import('./end_to_end/door').then((door) => {
    door.openDoor();
  });
}
fitCharactersToOneCell();
loadGlassFont(drawAgain);
void connect((description) => {
  apply(description);
  watchLights();
});
