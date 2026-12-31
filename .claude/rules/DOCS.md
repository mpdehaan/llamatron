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
- A page of the program that has tabs MUST have a subsection of the guide for each tab, with that tab's screenshot.
- A table edited by hand MUST say so.

**MUST NOT**
- A file MUST NOT say it is generated unless its generator is in the repository and the check or the push fails or rewrites it when it is out of date.
- A guide other than `README.md` MUST NOT stand at the top folder.
- The built website and `docs/screenshots/` MUST NOT be committed to `main`, nor the website rebuilt (`make build-site`) except before a push or when the user asks.
- The website MUST NOT show anything of the genre library until the user says so.
- Don't edit the docs to say a bug was fixed.

## Writing for the reader

**MUST**
- Before writing a passage of the user guide, Claude MUST work out what the reader is trying to do, and write only what helps them do it: what to press or choose, what a setting controls, and what is then heard or seen.
- The user guide MUST read as one musician explaining a tool to another: direct, in the proper terms.
- A document MUST use the names the program shows.
- A tip, note or warning a reader must not miss MUST stand in an info box written GitHub's way (`> [!TIP]`, `> [!NOTE]`, `> [!WARNING]`).
- A document MUST show commands as a person types them: `llamatron`, `./llamatron.sh`, `sh setup.sh`, the `make` targets, the user scripts.

**MUST NOT**
- A document MUST NOT explain what a thing stores or owns, or why the program works as it does, unless that stops a wrong act or helps a choice.
- The user guide MUST NOT show a script of `development/scripts/` or a path of the virtual environment, `docs/INSTALLING.md` excepted.
