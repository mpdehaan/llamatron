// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The built page run headless, with no window, in Playwright's WebKit, for the page's tests: the page's calls to Rust
// go out on standard output as `CALL` lines and their answers come back on standard input as `RESULT` lines, in
// order, so the test answers them through the program's own calls; every other line of standard input is a test door
// step, given to the page's door as the window's door gives it, and the door's answer goes out after `ANSWER`. The
// steps `Picture` and `Size` are this program's own: the first saves a picture of the page, the second makes the page
// as tall as given, in pixels. No step presses with Playwright's mouse: headless WebKit places its presses far from
// where they are aimed, so every press goes through the door. It ends when standard input does. The page opens at the
// width and height given, in the page's pixels.
//
//     node src/ux/tauri/web/headless_page.mjs DIST_FOLDER WIDTH HEIGHT
import { createInterface } from 'node:readline';
import { join } from 'node:path';
import { webkit } from 'playwright';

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
const SIZE = 'Size';
const SAVED = 'saved';
/** The answer to a call that nothing answers. */
const NOTHING = JSON.stringify({ ok: null });
/** How long a glass slides in or out on the headless page: no step looks at a slide halfway, so they take no time; the
 * real window has the page's own time. */
const SLIDE_TIME = '0ms';

const [dist, width, height] = process.argv.slice(2);
const browser = await webkit.launch({ headless: true });
const viewport = { width: Number(width), height: Number(height) };
const page = await browser.newPage({ viewport, deviceScaleFactor: PIXEL_RATIO });
page.on('pageerror', (error) => console.error(`the page failed: ${error.message}`));

/** The page's calls waiting for Rust's answer, oldest first. */
const waiting = [];
/** Settled once the page has its first description, before which no step is given. */
let markDescribed;
const described = new Promise((resolve) => (markDescribed = resolve));
/** Settled once the first description is drawn in the page's own types, all of them loaded: the page draws the whole
 * window again when a type loads, which no step may meet. */
const drawn = described.then(() =>
  page.evaluate(async () => {
    await Promise.all([...document.fonts].map((type) => type.load()));
    await new Promise((frame) => requestAnimationFrame(frame));
  }),
);
/** Settled once the page has registered its door, which it loads apart from the rest of the page and may register
 * after the first description is drawn; no door step is given before. */
let markDoorOpen;
const doorOpen = new Promise((resolve) => (markDoorOpen = resolve));
await page.exposeFunction('llamatronDoorOpened', () => markDoorOpen());
/** Rust's answer to a call goes to the page as the text it came as, since Playwright would copy each value of a
 * description one by one. */
await page.exposeFunction('llamatronCall', async (cmd, args) => {
  if (cmd === DOOR_ANSWER) {
    process.stdout.write(`${ANSWER_MARK}${args.text}\n`);
    return NOTHING;
  }
  process.stdout.write(`${CALL_MARK}${JSON.stringify({ cmd, args })}\n`);
  const result = await new Promise((answered) => waiting.push(answered));
  if (cmd === DESCRIBE) setTimeout(markDescribed);
  return result;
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
        if (cmd !== listen) {
          const result = JSON.parse(await window.llamatronCall(cmd, args ?? {}));
          if ('error' in result) throw new Error(JSON.stringify(result.error));
          return result.ok;
        }
        if (args.event === doorEvent) {
          window.llamatronDoor = callbacks.get(args.handler);
          void window.llamatronDoorOpened();
        }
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

/** A step given to the page's door once the page has drawn its first description and registered its door; a picture
 * taken, or the page's size changed, here, once the first description is drawn. */
async function step(line) {
  await drawn;
  const { step: name, path, width, height } = JSON.parse(line);
  if (name === PICTURE) await page.screenshot({ path });
  else if (name === SIZE) {
    await page.setViewportSize({ width, height });
    // The page measures its new size in the next frame's rendering, before which no step reads it.
    await page.evaluate(() => new Promise((frame) => requestAnimationFrame(() => requestAnimationFrame(frame))));
  } else {
    await doorOpen;
    // Given, never awaited: the step answers through the door, and the test may end the page once it has.
    await page.evaluate(([event, payload]) => void window.llamatronDoor({ event, id: 0, payload }), [DOOR_EVENT, line]);
    return;
  }
  process.stdout.write(`${ANSWER_MARK}${JSON.stringify(SAVED)}\n`);
}

const lines = createInterface({ input: process.stdin });
lines.on('line', (line) => {
  if (line.startsWith(RESULT_MARK)) waiting.shift()?.(line.slice(RESULT_MARK.length));
  else void step(line);
});
lines.on('close', () => void browser.close());
await page.goto(`${ORIGIN}/`);
await page.addStyleTag({ content: `:root { --slide-time: ${SLIDE_TIME}; }` });
