---
paths:
  - "docs/**"
  - "README.md"
  - "development/developer_docs/**"
  - "Makefile"
  - "development/scripts/build_docs.sh"
---

# The Documents and the Website

How `README.md` and every page of `docs/` and `development/developer_docs/` are written, edited and generated. The user guide is `README.md` and `docs/`.

## What a document is

A document describes the program as it is, accurately; it never defines how the program works. Learn what the program does from its code, and never take a document as a reason to make a change or not to make one. The documents are the user's writing too: Claude *may* edit them as it judges best, keeps the user's voice where a passage is the user's, always fixes a path, file name or command a change made wrong, and keeps `CLAUDE.md` and `.claude/` consistent and correct. Every reply after a change to the documents gives a synopsis of what changed, by document.

## Start from the reader

Before writing a passage of the user guide, work out what the reader is trying to do, and write only what helps them do it: what to press or choose, what a setting controls, and what is then heard or seen. Never explain what a thing holds, keeps, gets or owns unless the reader would otherwise do the wrong thing, nor why the program works as it does unless the reason helps someone choose. Explaining a feature to the user also starts from what a player does that the feature stands for, with a small example.

## Prose

The user guide reads as one musician explaining a tool to another: direct, in the proper terms, never cute, chatty or simplified as for a child. A page gives a sentence or two on why a feature is useful, then the reference, with its settings table after. A sentence is full, holds one idea, and never joins several with colons, semicolons or trailing clauses. A page says a thing once and links the rest, with no filler, no phrase restating what the sentence makes clear, and no chatbot phrases. A document never says "you": an instruction is in the imperative, and any other sentence names the thing or the person. A thing is named in full before a pronoun stands for it, and a pronoun stands only where it can mean nothing else. A name is said to be what it is where it first appears, never left standing alone. What something starts as is said to be so "by default", with that it can be changed and where. "Also" stands in place of a closing "too". Spelling is American. A document uses the names the tracker shows, never code names that differ. A tip, note or warning a reader must not miss stands in an info box written GitHub's way (`> [!TIP]`, `> [!NOTE]`, `> [!WARNING]`), which the website and GitHub both draw as a box, never VitePress's `:::` form (3469 A).

## Never mentioned

A document never mentions a song's seed, which is not offered to a person, nor a difference between the built-in synths, FluidSynth and MIDI where a thing works the same whatever plays the sound; it *may* name one of them only where the difference matters to what a person does. It shows commands as a person types them (`llamatron`, `./llamatron.sh`, `sh setup.sh`, the `make` targets, the user scripts), never a script of `development/scripts/` or a path of the virtual environment, which only the Installing page *may* explain.

## Pages and the guide

`docs/GUIDE.md` is the home page of the documentation and the website: an introduction, the featured demos, and tables that link every page in `docs/` under its group's heading. The sidebar is built from those tables (`GROUPED` in `development/scripts/docs_site/vitepress_config/sidebar.mjs`). Every page is linked from a row of them, added in the same change as the page; only `README.md` *may* be a guide at the top folder. Each thing is described on one page only, and other pages link to it. A page is updated in the same change as what it describes: `docs/WHY_LLAMATRON.md` when an idea it describes changes; `development/developer_docs/ARCHITECTURE.md`, a tour of the code for people who will not edit it; a page that shows a screen, with its screenshot. A page of the program that has tabs has a subsection of the guide for each tab, each with that tab's screenshot, and a chapter of its own where its tabs need more than one page.

## Headings and wrapping

A heading is a short, formal noun phrase in Title Case, without articles or possessives, that stands on its own in the sidebar or a search; it *may* use a verb only where the activity is the subject. "(Optional)" marks only an optionally installed component, on the Installing page. Prose and list items wrap at 78 characters; tables, headings, code blocks, HTML comments and the parts a tool generates keep their own lines.

## Generated files

A file *may* say it is generated only if its generator is in the repository and the check or the push fails or rewrites it when it is out of date. Generated: the crates diagram and table in `development/developer_docs/ARCHITECTURE.md` (`make -f Makefile.dev diagrams`). The screenshots in `docs/screenshots/` are made by `development/scripts/make_screenshots.sh` from `llamatron-helper record-window`'s pictures through its table (`development/scripts/docs_site/screenshots.txt`), ignored on `main` and kept only on the website's branch (2641 A); `.claude/reference/KEYMAP.md` is written by hand from the session's key table (2642 A). A table edited by hand says so and lives under a name such as `tables/`; the map of screens in `docs/GETTING_STARTED.md` and the demo index and summaries in `docs/DEMOS.md` and `docs/demos/` are edited by hand.

## Rebuilds, the push and screenshots

The website is rebuilt only before a push or when the user asks (`make site`); a commit never brings a rebuild, and the built website is never committed to `main`. The push runs on `main` only, in the order `Makefile.dev` holds: the version bump and the build first, so everything after is built once at the new version; the diagram, the tests and every comparison; the website; the push of `main`; and only then the publishing of the site, which refuses while `main` holds unpushed commits. Once the window has its own tools to take them (1678 A), the screenshots are a check, never a prompt to the user: the push prints each changed shot's lines before and after; read every change, and say in the report which change of the work each came from. A change no work explains is a regression: fix it in the next push, and bring it to the user only where the fix is unclear.
