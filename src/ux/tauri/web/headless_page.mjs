// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The built page run headless, with no window, in Playwright's WebKit, for the page's tests: the page's calls to Rust
// go out on standard output as `CALL` lines and their answers come back on standard input as `RESULT` lines, in
// order, so the test answers them through the program's own calls; every other line of standard input is a test door
// step, given to the page's door as the window's door gives it, and the door's answer goes out after `ANSWER`. The
// steps `Picture`, `Height` and `PressInSidebar` are this program's own: the first saves a picture of the page, the
// second makes the page as tall as given, in pixels, and the third presses a thing of the sidebar, a row by its words or an
// icon by what it says under the pointer, as a person's mouse does, moving onto it, its button held down a moment,
// then let go. It ends when standard input does.
//
//     node src/ux/tauri/web/headless_page.mjs DIST_FOLDER
import { createInterface } from 'node:readline';
import { join } from 'node:path';
import { webkit } from 'playwright';

/** The smallest window the page must look right in (answer 979), in the page's pixels. */
const VIEWPORT = { width: 1280, height: 800 };
/** Device pixels to the page's pixel, as a high-density display draws it, so that the pictures show what it shows. */
const PIXEL_RATIO = 2;
/** Where the page is served from; nothing is fetched there, every file comes from the built page's folder. */
const ORIGIN = 'http://llamatron.page';
const CALL_MARK = 'CALL ';
const RESULT_MARK = 'RESULT ';
const ANSWER_MARK = 'ANSWER ';
/** The calls that never reach Rust: the door's listener, and the door's answer. */
const LISTEN = 'plugin:event|listen';
const DOOR_ANSWER = 'door_answer';
const DESCRIBE = 'describe';
const DOOR_EVENT = 'door-step';
const PICTURE = 'Picture';
const HEIGHT = 'Height';
const PRESS_IN_SIDEBAR = 'PressInSidebar';
/** How long a person holds the mouse's button down in a click, and how long the page then has to answer. */
const PRESS_TIME = 80;
const ANSWER_TIME = 200;
const SAVED = 'saved';
/** How long a glass slides in or out on the headless page: no step looks at a slide halfway, and each waits for the
 * slides to end, so they end at once; the real window keeps the page's own time. */
const SLIDE_TIME = '1ms';

const [dist] = process.argv.slice(2);
const browser = await webkit.launch({ headless: true });
const page = await browser.newPage({ viewport: VIEWPORT, deviceScaleFactor: PIXEL_RATIO });
page.on('pageerror', (error) => console.error(`the page failed: ${error.message}`));

/** The page's calls waiting for Rust's answer, oldest first. */
const waiting = [];
/** Settled once the page has its first description, before which no step is given. */
let markDescribed;
const described = new Promise((resolve) => (markDescribed = resolve));
/** Settled once the first description is drawn. */
const drawn = described.then(() => page.evaluate(() => new Promise((frame) => requestAnimationFrame(frame))));
await page.exposeFunction('llamatronCall', async (cmd, args) => {
  if (cmd === DOOR_ANSWER) {
    process.stdout.write(`${ANSWER_MARK}${args.text}\n`);
    return null;
  }
  process.stdout.write(`${CALL_MARK}${JSON.stringify({ cmd, args })}\n`);
  const result = await new Promise((answered) => waiting.push(answered));
  if (cmd === DESCRIBE) setTimeout(markDescribed);
  if ('error' in result) throw new Error(JSON.stringify(result.error));
  return result.ok;
});

/** The engine's half of the bridge, as the window's web engine gives it to the page. */
await page.addInitScript(
  ({ listen, doorEvent }) => {
    const callbacks = new Map();
    window.__TAURI_INTERNALS__ = {
      transformCallback(callback) {
        const id = callbacks.size + 1;
        callbacks.set(id, callback);
        return id;
      },
      async invoke(cmd, args) {
        if (cmd !== listen) return window.llamatronCall(cmd, args ?? {});
        if (args.event === doorEvent) window.llamatronDoor = callbacks.get(args.handler);
        return args.handler;
      },
    };
  },
  { listen: LISTEN, doorEvent: DOOR_EVENT },
);
await page.route(`${ORIGIN}/**`, (route) => {
  const path = new URL(route.request().url()).pathname;
  return route.fulfill({ path: join(dist, path === '/' ? 'index.html' : path) });
});

/** The sidebar's row with these words, or its icon saying them under the pointer, pressed as a person presses it: the
 * mouse moved onto its middle, its button down, held a moment, and up; then the page's answer awaited. */
async function pressInSidebar(text) {
  const middle = await page.evaluate((words) => {
    const things = [...document.querySelectorAll('.sidebar .table-row, .sidebar [title]')];
    const thing = things.find((each) => each.textContent?.trim() === words || each.getAttribute('title') === words);
    const box = thing?.getBoundingClientRect();
    return box && { x: box.left + box.width / 2, y: box.top + box.height / 2 };
  }, text);
  if (!middle) return;
  await page.mouse.move(middle.x, middle.y);
  await page.mouse.down();
  await page.waitForTimeout(PRESS_TIME);
  await page.mouse.up();
  await page.waitForTimeout(ANSWER_TIME);
}

/** A step given to the page's door once the page has drawn its first description; a picture taken, or the page's
 * height changed, here. */
async function step(line) {
  await drawn;
  const { step: name, path, height, text } = JSON.parse(line);
  if (name === PICTURE) await page.screenshot({ path });
  else if (name === PRESS_IN_SIDEBAR) await pressInSidebar(text);
  else if (name === HEIGHT) {
    await page.setViewportSize({ width: VIEWPORT.width, height });
    // The page measures its new size in the next frame's rendering, before which no step reads it.
    await page.evaluate(() => new Promise((frame) => requestAnimationFrame(() => requestAnimationFrame(frame))));
  }
  else {
    // Given, never awaited: the step answers through the door, and the test may end the page once it has.
    await page.evaluate(([event, payload]) => void window.llamatronDoor({ event, id: 0, payload }), [DOOR_EVENT, line]);
    return;
  }
  process.stdout.write(`${ANSWER_MARK}${JSON.stringify(SAVED)}\n`);
}

const lines = createInterface({ input: process.stdin });
lines.on('line', (line) => {
  if (line.startsWith(RESULT_MARK)) waiting.shift()?.(JSON.parse(line.slice(RESULT_MARK.length)));
  else void step(line);
});
lines.on('close', () => void browser.close());
await page.goto(`${ORIGIN}/`);
await page.addStyleTag({ content: `:root { --slide-time: ${SLIDE_TIME}; }` });
