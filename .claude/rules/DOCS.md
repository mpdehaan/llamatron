---
paths:
  - "docs/**"
  - "README.md"
  - "development/developer_docs/**"
  - "Makefile"
  - "development/scripts/build_docs.sh"
---

# The documents and the website

For `README.md` and every page of `docs/` and `development/developer_docs/`. The user guide is `README.md` and `docs/`. `development/scripts/check_repository.sh` checks that every path a document names exists and that every page of `docs/` is linked from a row of the tables in `docs/GUIDE.md`.

## What a document is

**MUST**
- A document MUST describe the program as it is, learned from its code, and is never a reason to make a change or not to.
- Claude MUST give, in the reply after changing documents, a synopsis of what changed, by document.
- Claude MUST leave the user's voice in a passage that is the user's.
- Each thing MUST be described on one page, other pages linking to it.
- Each page of the guide about a page or a window of the program MUST show a screenshot of it, and a second one only where it shows something the first does not.
- A screenshot MUST show a demo song of `examples/`, as a person would have it open: `examples/by_genre/video_game/incoming_message.yml`, or `examples/by_genre/video_game/duck_blur.yml` where the page is about a built-in synth or a kit. Another song is used only where neither can show the thing, and the table of screenshots says why on that line.
- A change to how a page or a window looks MUST be followed by new screenshots (`make -f Makefile.dev build-screenshots`) before the website is next built.
- A table edited by hand MUST say so.

**MUST NOT**
- A file MUST NOT say it is generated unless its generator is in the repository and the check or the push fails or rewrites it when it is out of date.
- A guide other than `README.md` MUST NOT stand at the top folder.
- The built website and `docs/screenshots/` MUST NOT be committed to `main`, nor the website rebuilt (`make build-site`) except before a push or when the user asks.
- The website MUST NOT show anything of the genre library until the user says so.

## When a change to the program changes the user guide

**MUST**
- A change to the program MUST change the user guide in two cases only: a sentence of the guide is now wrong, or the change adds something that a person cannot use without being told (a page, a window, a generator, a part of a synth, a kind of export, or a setting whose name does not say what it does).
- A change that makes a sentence of the guide wrong MUST correct or delete that sentence in the same commit, and SHOULD delete it where a person would find the thing out by looking.

**MUST NOT**
- A change to how something looks, where it is on the page, which key or click does it, or what the program says MUST NOT add a sentence to the user guide.
- Don't edit the docs to say a bug was fixed.

## Writing for the reader

**MUST**
- The reader of the user guide is a musician who has the program open. Each page MUST say what its thing is for, how to get a result with it, and what a person would not find out by looking at the window or trying it.
- The user guide MUST read as one musician explaining a tool to another, in whole, ordinary sentences. Before keeping a sentence, Claude MUST read it as a person who has never seen the window, and rewrite it where that person would have to read it twice.
- The user guide SHOULD avoid "you" and "your", and MUST NOT be too casual or informal. The steps of a procedure are plain instructions, such as "Set Engine to MIDI".
- A page MUST start with what its thing is for and an example of its use, before any table of settings.
- A document MUST use the names the program shows.
- A tip, note or warning a reader must not miss MUST stand in an info box written GitHub's way (`> [!TIP]`, `> [!NOTE]`, `> [!WARNING]`).
- A document MUST show commands as a person types them: `llamatron`, `./llamatron.sh`, `sh setup.sh`, the `make` targets, the user scripts.

**MUST NOT**
- The user guide MUST NOT say what a person sees or finds by trying: where a thing is drawn, its color or shape, what the pointer or a hover shows, what closes a window, what a message says, how the cursor moves from one place to the next, or what the program does at a window size.
- The user guide MUST NOT list the keys of a page: the legend and Help show them. It MAY name the few keys that a task on that page needs.
- A table of settings MUST NOT give a default or a limit that the field itself shows, nor repeat in each row a key that works on every field.
- A document MUST NOT explain what a thing stores or owns, or why the program works as it does, unless that stops a wrong act or helps a choice.
- The user guide MUST NOT show a script of `development/scripts/` or a path of the virtual environment, `docs/INSTALLING.md` excepted.
