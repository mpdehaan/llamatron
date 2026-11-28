# The documents and the website

How `README.md`, `docs/GUIDE.md`, `docs/INSTALLING.md` and every page in `docs/` are written, edited and generated. Read before changing any of
them, the screenshots or the website.

## Who edits them

- The documents describe the program and the product as they are, and are always kept accurate; they never define how
  the program works. Claude learns what the program does from its code, not from the documents, and never takes a
  document as a reason to make a change or not to make one.
- They are the user's own writing. Claude MUST make only minimal corrections there, to remove an inaccuracy, keeping the user's
  words: no rewording, moving or tidying. A path, file name or command a change made wrong MUST always be fixed.
- Claude MAY edit them as it judges best and report what changed.
- Every reply after a change to them gives a synopsis of what changed, grouped by document.
- `CLAUDE.md` and `.claude/` are Claude's, to keep consistent and correct.
- `.claude/tracker/` describes the Rust's pages and widgets by their Rust paths; a widget added, moved or renamed updates
  it in the same change.

## The guide

- `docs/GUIDE.md` is the home page of the documentation and the website: an introduction, the featured demos, and tables linking every
  page in `docs/`, under Intro, Demo Songs, Demos (Synth), Mashup Demos, Objects, Generators, Song Wizard, File Operations, MIDI & Performance,
  Synths and Advanced, in that order. The sidebar is built from them (`GROUPED` in `internal_tools/stage_docs_site.py`), each heading a group
  that opens and closes; a `###` heading makes a group within one.
- The groups today: Intro (`docs/WHY_LLAMATRON.md`; Installing, `docs/INSTALLING.md` with `docs/FLUIDSYNTH.md`,
  `docs/INSTALLING_RECORDING.md` and `docs/BUILDING_THE_BACKEND.md`; `docs/GETTING_STARTED.md`; `docs/CONCEPTS.md`; `docs/CREDITS.md` last), Demo Songs (`docs/DEMOS.md`,
  `docs/demos/TUTORIAL.md`, a page per genre), Demos (Synth) (`docs/demos/SYNTH.md`, the demos on the built-in synths, one page
  for now), Mashup Demos (a page per subgenre), Objects
  (`docs/OBJECT_MODEL.md`, `docs/PATTERNS.md`, `docs/SCENES.md`, `docs/TRACKS.md`, `docs/INSTRUMENTS.md`, `docs/ARRANGE.md`,
  `docs/CLIPS.md`, `docs/SCALES.md`, `docs/DRAWS.md`, `docs/GROOVES.md`), Generators (`docs/GENERATORS.md` and a page each in
  `docs/generators/`, in one list by name), Song Wizard (`docs/WIZARD.md`), File Operations (`docs/EXPORTING.md`,
  `docs/IMPORTING.md`), MIDI & Performance (`docs/MIDI_SETUP.md`, `docs/PLAYING_LIVE.md`, `docs/VISUALIZERS.md`), Synths (`docs/SYNTHS.md`; `docs/synths/` a
  page for each tab of a built-in instrument in the tabs' order, Oscillators, Envelopes, LFOs, Filters, Amp, Effects and Mod Matrix; `docs/synths/engines/` a page for each engine,
  standard and drum, built or planned, under the agreed categories, a `####` heading each), Advanced
  (`docs/USER_SCRIPTS.md`, `docs/RECORDING.md`, `docs/BACKEND.md`, and from `developer_docs/`, `developer_docs/ARCHITECTURE.md`).
- Every page in `docs/` MUST be linked from a row of those tables; a new page adds its row in the same change. `docs/INSTALLING.md` points
  to `docs/INSTALLING.md`. Only `README.md`, `docs/GUIDE.md` and `docs/INSTALLING.md` are guides at the top folder.
- Each thing is described on one page only; others link to it.
- `docs/WHY_LLAMATRON.md` is updated when an idea it describes changes. `developer_docs/ARCHITECTURE.md` is a tour of the code for people
  who won't edit it, kept true.
- `docs/WIZARD.md` shows each wizard panel with a screenshot; a change to a panel updates it.

## How they are written

- Titles and headings are short, formal noun phrases in Title Case, without articles or possessives ("Screen Layout", "Melody",
  "Scene Arrangement"); a verb only where the activity is the subject ("Installing").
- A heading stands on its own in the sidebar or a search: no pronoun or reliance on the page ("Applying the Generator", not
  "Using It").
- "(Optional)" marks only an optionally installed component, on the Installing page.
- Pronouns: name the thing first; a pronoun MAY follow only where it can mean nothing else.
- Commands as a person types them: `llamatron`, `./llamatron.sh`, the scripts; never `.venv/bin/...`. Installing says
  `sh setup.sh`; only the Installing page explains the virtual environment. Setup MUST NOT need `make`.
- Concise, like a reference manual: a sentence or two saying why a feature is useful, then the reference, its settings
  table after. No excess words: no filler, no phrase that restates what the sentence already makes clear, no padding a
  chatbot would write. When Claude explains a feature to the user, it still starts from what a player does that the
  feature stands for, with a small example.
- American spelling everywhere, in every document, the user's own included, and in the code and its comments: color,
  center, behavior (the user's rule); a British spelling is corrected wherever it is found.
- Prose flows in full sentences, without chatbot phrases ("Let's dive in."). Say a thing once and link the rest.
- The markdown wraps its prose and list items at 78 characters, so that it reads easily in a terminal (the user's ask), as
  `.claude/notes/music_theory/` does; tables, headings, code blocks, HTML comments and the parts a tool generates keep their own lines.
- The names the tracker shows, never code names that differ.
- No document mentions a song's seed, which is not offered to a person.
- The documents never address the reader as "you": an instruction is in the imperative ("Press `A` for Arrange"),
  and any other sentence names the thing or the person.
- Where a thing works the same whatever plays the sound, a document makes no distinction between the built-in
  synths, FluidSynth and MIDI; it names one only where the difference matters to what a person does.

## Generated parts

- A file says it is generated only if its generator is in the repository and the commit check fails when the file is out of
  date; a table edited by hand says so and lives under a name such as `tables/`.
- The architecture diagram between `<!-- generated by internal_tools/make_diagrams.py: crates -->` and its end marker in
  `developer_docs/ARCHITECTURE.md`: every crate of the Cargo workspace, an arrow where one uses another as its manifest says,
  and a table of each crate's folder, the first sentence of its own documentation and its modules. Run
  `internal_tools/make_diagrams.py` after adding a crate, a dependency between crates or a module; the commit check fails
  where the diagram is out of date.
- Screenshots in `docs/screenshots/`: SVGs taken by `internal_tools/screenshots.sh` from llamatron itself, with `$VERSION` in
  place of the version and the shot's name as each style's id, so a bump alone changes none.
- `.claude/reference/KEYMAP.md`, written by `internal_tools/key_map.sh` from llamatron's walk of itself.
- The map of screens in `docs/GETTING_STARTED.md` and the demo index and summaries in `docs/DEMOS.md` and `docs/demos/` stay as
  the retired Python last wrote them until their generators are back.

## Screenshots and the website

- The website and screenshots are rebuilt only before a push or when the user asks for a rebuild. A commit changing a document
  or what the tracker draws brings no rebuild and no new screenshots, and Claude MUST NOT retake a screenshot mid-work.
- A push runs `internal_tools/push_all.sh`: `internal_tools/rebuild_docs.sh` (screenshots retaken by
  `internal_tools/screenshots.sh`, only changed shots committed; the website built by `internal_tools/build_docs.sh` into
  `output/web_docs/`, which git ignores), then the push of `main`, then `internal_tools/publish_docs.sh`, which pushes the built
  site as the whole of the `gh-pages` branch that GitHub Pages serves, and refuses while `main` holds unpushed commits. A
  rebuild request runs `internal_tools/rebuild_docs.sh` alone. The built website is never committed to `main` (the user's rule).
- The screenshots are a regression check Claude reads, never a prompt to the user: the rebuild prints each changed shot's
  lines a person sees, before and after (`llamatron-compare shot-changes`). Claude runs `internal_tools/rebuild_docs.sh`
  first, reads every change, and only then runs the push; the push's recap says which change of the work each shot
  came from. A change no work explains is a regression, fixed before the push, and brought to the user as a discussion
  only where Claude cannot tell how to fix it.
- Rewriting history: `.claude/rules/COMMUNICATION.md`, "Building and committing".
