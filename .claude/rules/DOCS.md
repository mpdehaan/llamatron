---
paths:
  - "docs/**"
  - "README.md"
  - "development/developer_docs/**"
  - "development/scripts/retake_screenshots.sh"
  - "Makefile"
  - "development/scripts/build_docs.sh"
---

# The Documents and the Website

How `README.md` and every page of `docs/` and `development/developer_docs/` are written, edited and generated.

| Id | Rule | |
| --- | --- | --- |
| DC1 | Documents describe | A document MUST describe the program and the product as they are, accurately. A document MUST NOT define how the program works. Claude MUST learn what the program does from its code. Claude MUST NOT take a document as a reason to make a change or not to make one. |
| DC2 | Editing | The documents are the user's writing too. Claude MUST always fix a path, a file name or a command that a change made wrong. Claude MAY edit the documents as it judges best, and MUST keep the user's voice where a passage is the user's. Every reply after a change to the documents MUST give a synopsis of what changed, grouped by document. Claude MUST keep `CLAUDE.md` and `.claude/` consistent and correct. |
| DC3 | The guide | `docs/GUIDE.md` MUST be the home page of the documentation and the website. It MUST hold an introduction, the featured demos, and tables that link every page in `docs/` under its groups' headings, in the order the guide gives them. The sidebar MUST be built from those tables (`GROUPED` in `development/scripts/docs_site/vitepress_config/sidebar.mjs`), each heading a group that opens and closes; a `###` heading makes a group within one. |
| DC4 | Every page linked | Every page in `docs/` MUST be linked from a row of the guide's tables. A new page MUST add its row in the same change. Only `README.md` MAY be a guide at the top folder. |
| DC5 | One page a thing | Each thing MUST be described on one page only. Other pages MUST link to that page. |
| DC6 | Pages kept true | Claude MUST update a page in the same change as what it describes. This includes `docs/WHY_LLAMATRON.md` when an idea it describes changes; `development/developer_docs/ARCHITECTURE.md`, a tour of the code for people who will not edit it; and a page that shows a screen, together with its screenshot. |
| DC7 | Headings | A heading MUST be a short, formal noun phrase in Title Case, without articles or possessives ("Screen Layout", "Scene Arrangement"). A heading MAY use a verb only where the activity is the subject ("Installing"). A heading MUST stand on its own in the sidebar or a search ("Applying the Generator", not "Using It"). "(Optional)" MUST mark only an optionally installed component, on the Installing page. |
| DC8 | Commands | A document MUST show commands as a person types them: `llamatron`, `./llamatron.sh`, `sh setup.sh`, the `make` targets, the user scripts. A document MUST NOT show a script of `development/scripts/` or `.venv/bin/...`. Only the Installing page MAY explain the virtual environment. |
| DC9 | Concise | A page MUST read like a good user guide: a sentence or two on why a feature is useful, then the reference, with its settings table after. A page MUST NOT hold filler, a phrase that restates what the sentence makes clear, or chatbot phrases. A page MUST use full sentences, MUST say a thing once and MUST link the rest. When Claude explains a feature to the user, it MUST still start from what a player does that the feature stands for, with a small example. |
| DC10 | Voice | A document MUST NOT say "you". An instruction MUST be in the imperative ("Press `A` for Arrange"), and any other sentence MUST name the thing or the person. A thing MUST be named in full before a pronoun stands for it, and a pronoun MUST stand only where it can mean nothing else. Spelling MUST be American. A document MUST use the names the tracker shows, and MUST NOT use code names that differ. |
| DC11 | Never mentioned | A document MUST NOT mention a song's seed, which is not offered to a person. A document MUST NOT mention a difference between the built-in synths, FluidSynth and MIDI where a thing works the same whatever plays the sound. A document MAY name one of them only where the difference matters to what a person does. |
| DC12 | Wrapping | Prose and list items MUST wrap at 78 characters. Tables, headings, code blocks, HTML comments and the parts a tool generates MUST keep their own lines. |
| DC13 | Generated | A file MAY say it is generated only if its generator is in the repository and the commit check or the push fails or rewrites it when it is out of date. A table edited by hand MUST say so, and MUST live under a name such as `tables/`. These are generated: the crates diagram and table in `development/developer_docs/ARCHITECTURE.md` (`make -f Makefile.dev diagrams`, which the push runs and commits through `make -f Makefile.dev diagram-commit`); the screenshots in `docs/screenshots/` (`make -f Makefile.dev shots`, with `$VERSION` in place of the version and the shot's name as each style's id, so that a bump alone changes none); `.claude/reference/KEYMAP.md` (`make -f Makefile.dev keymap`). These are edited by hand: the map of screens in `docs/GETTING_STARTED.md`, and the demo index and summaries in `docs/DEMOS.md` and `docs/demos/`. |
| DC14 | Rebuilds | The website and the screenshots MUST be rebuilt only before a push or when the user asks (`make docs` alone). A commit MUST NOT bring a rebuild. Claude MUST NOT retake a screenshot mid-work. The built website MUST NOT be committed to `main`. |
| DC15 | A push | `make -f Makefile.dev push` MUST run these in order, on `main` only: the version bump; the build (`sh build.sh`), so that everything after it is built once, at the new version; the architecture diagram, committed where it changed; the release tests; every comparison; the screens' test; `make docs` (`make -f Makefile.dev shots`, with only the changed screenshots committed, then `make site` into the git-ignored `output/web_docs/`); the push of `main`; then `make -f Makefile.dev publish`, which pushes the built site as the whole of the `gh-pages` branch and refuses while `main` holds unpushed commits; and last the removal of the builds a newer build of the same thing replaced (`make -f Makefile.dev prune-builds`). |
| DC16 | Screenshots are a check | Claude MUST read the screenshots as a check, and MUST NOT treat them as a prompt to the user. `make -f Makefile.dev push` takes them through its `docs` step and prints each changed shot's lines that a person sees, before and after (`llamatron-helper show-screenshot-changes`). Claude MUST read every change, and the recap MUST say which change of the work each shot came from. A change that no work explains is a regression. Claude MUST fix it in the next push, and MUST bring it to the user only where Claude cannot tell how to fix it. |
| DC17 | Start from the reader | Before writing a passage of the user guide (`README.md` and `docs/`), Claude MUST work out what the reader is trying to do, and MUST write only what helps them do it. |
| DC18 | Actions and results | A passage of the user guide MUST say what to press or choose, what a setting controls, and what is heard or seen. It MUST NOT explain what a thing holds, keeps, gets or owns unless the reader would otherwise do the wrong thing. |
| DC19 | No design reasons | A passage of the user guide MUST NOT explain why the program works as it does, unless the reason helps someone choose. |
| DC20 | Plain sentences | A sentence of the user guide MUST hold one idea, and MUST NOT join several with colons, semicolons or trailing clauses. |
| DC21 | Names in context | A passage of the user guide MUST say what a name is where it first appears ("the Basic oscillators", "MechaDrum, the drum machine"), and MUST NOT leave a name standing alone. |
| DC22 | Adult and exact | The user guide MUST be written as one musician explaining a tool to another: direct, using the proper terms, and never cute, chatty or simplified as for a child. Claude MUST write "also" in place of a closing "too". |
| DC23 | Defaults | A passage of the user guide that says what something starts as MUST say "by default", and MUST say that it can be changed and where. |
| DC24 | A section for each tab | A page of the program that has tabs MUST have, in its section of the user guide, a subsection for each tab, each with a screenshot of that tab. A page whose tabs need more than one page of the guide MUST have a chapter of its own. |

## Examples of the user guide's prose

What `DC17` to `DC23` ask for.

Not this:

> Each new track comes with an instrument of its own: Basic for a melodic track, MechaDrum's Kick for a drum track. A copied track gets a copy of its instrument, so the two can be changed apart.

This:

> Press `I` to add a track. By default, a new melodic track uses the Synth engine with the Basic oscillators. A new drum track uses the Synth engine with MechaDrum, the drum machine, set to a kick drum. Change the sound on the Instrument side of the track page. Copying a track also copies its instrument settings.

Not this:

> An instrument is where a track's notes go when the song plays in real time: a MIDI device and channel, FluidSynth, or a built-in instrument, a sound llamatron makes itself.

This:

> The instrument settings on a track control what sounds are played when notes are received. The Engine setting chooses between the built-in synths, General MIDI sounds played by FluidSynth, and a MIDI device.
