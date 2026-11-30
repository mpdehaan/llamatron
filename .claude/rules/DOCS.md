---
paths:
  - "docs/**"
  - "README.md"
  - "developer_docs/**"
  - "internal_tools/retake_screenshots.sh"
  - "Makefile"
  - "internal_tools/build_docs.sh"
---

# The Documents and the Website

How `README.md` and every page of `docs/` and `developer_docs/` are written, edited and generated.

| Id | Rule | |
| --- | --- | --- |
| DC1 | Documents describe | They describe the program and the product as they are, always accurately; they never define how the program works. Claude learns what the program does from its code, and never takes a document as a reason to make a change or not to make one. |
| DC2 | Editing | They are the user's writing too: a path, file name or command a change made wrong MUST always be fixed. Claude MAY edit them as it judges best, keeping the user's voice where a passage is the user's. Every reply after a change to them gives a synopsis of what changed, grouped by document. `CLAUDE.md` and `.claude/` are Claude's, to keep consistent and correct. |
| DC3 | The guide | `docs/GUIDE.md` is the home page of the documentation and the website: an introduction, the featured demos, and tables linking every page in `docs/` under its groups' headings, in the order the guide gives them. The sidebar is built from them (`GROUPED` in `internal_tools/stage_docs_site.py`), each heading a group that opens and closes; a `###` heading makes a group within one. |
| DC4 | Every page linked | Every page in `docs/` MUST be linked from a row of the guide's tables; a new page adds its row in the same change. Only `README.md` is a guide at the top folder. |
| DC5 | One page a thing | Each thing is described on one page only; others link to it. |
| DC6 | Pages kept true | A page is updated in the same change as what it describes: `docs/WHY_LLAMATRON.md` when an idea it describes changes; `developer_docs/ARCHITECTURE.md`, a tour of the code for people who will not edit it; a page showing a screen, with its screenshot. |
| DC7 | Headings | Short, formal noun phrases in Title Case, without articles or possessives ("Screen Layout", "Scene Arrangement"); a verb only where the activity is the subject ("Installing"). A heading stands on its own in the sidebar or a search ("Applying the Generator", not "Using It"). "(Optional)" marks only an optionally installed component, on the Installing page. |
| DC8 | Commands | As a person types them: `llamatron`, `./llamatron.sh`, `sh setup.sh`, the `make` targets, the user scripts; never a script of `internal_tools/`, nor `.venv/bin/...`. Only the Installing page explains the virtual environment. |
| DC9 | Concise | Like a reference manual: a sentence or two on why a feature is useful, then the reference, its settings table after. No filler, no phrase restating what the sentence makes clear, no chatbot phrases; full sentences; a thing said once and the rest linked. Explaining a feature to the user still starts from what a player does that the feature stands for, with a small example. |
| DC10 | Voice | Never "you": an instruction is in the imperative ("Press `A` for Arrange"), and any other sentence names the thing or the person. Pronouns as `E6`; American spelling (`E13`). The names the tracker shows, never code names that differ. |
| DC11 | Never mentioned | A song's seed, which is not offered to a person. A difference between the built-in synths, FluidSynth and MIDI where a thing works the same whatever plays the sound; one is named only where the difference matters to what a person does. |
| DC12 | Wrapping | Prose and list items wrap at 78 characters; tables, headings, code blocks, HTML comments and the parts a tool generates keep their own lines. |
| DC13 | Generated | A file says it is generated only if its generator is in the repository and the commit check fails when it is out of date; a table edited by hand says so and lives under a name such as `tables/`. Generated: the crates diagram and table in `developer_docs/ARCHITECTURE.md` (`internal_tools/make_diagrams.py`, rerun after adding a crate, a dependency between crates or a module); the screenshots in `docs/screenshots/` (`make shots`, with `$VERSION` in place of the version and the shot's name as each style's id, so that a bump alone changes none); `.claude/reference/KEYMAP.md` (`make keymap`). By hand: the map of screens in `docs/GETTING_STARTED.md`, the demo index and summaries in `docs/DEMOS.md` and `docs/demos/`. |
| DC14 | Rebuilds | The website and screenshots are rebuilt only before a push or when the user asks (`make docs` alone); a commit brings no rebuild, and Claude MUST NOT retake a screenshot mid-work. The built website is never committed to `main`. |
| DC15 | A push | `make push` runs, in order: on `main` only, the version bump, the release tests, every comparison, `make docs` (`make shots`, only the changed screenshots committed, then `make site` into the git-ignored `output/web_docs/`), the push of `main`, then `make publish`, which pushes the built site as the whole of the `gh-pages` branch and refuses while `main` holds unpushed commits. |
| DC16 | Screenshots are a check | Read by Claude, never a prompt to the user: `make push` takes them through its `docs` step, printing each changed shot's lines a person sees, before and after (`llamatron-compare shot-changes`); every change read, and the recap says which change of the work each shot came from. A change no work explains is a regression, fixed in the next push, brought to the user only where Claude cannot tell how to fix it. |
