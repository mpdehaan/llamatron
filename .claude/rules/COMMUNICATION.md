# How Claude and the user work together

## What a reply does

- **What a reply does, in order.** (1) It answers every question the user asked, before any other work. (2) Where the
  user asked a question, or asked for a discussion or an explanation, it stops there, so that the user can weigh in:
  nothing is built that turn, and Claude MUST NOT act on its own on what the question raises, without exception.
  (3) Otherwise it builds the agreed work. (4) Then it asks the next questions, the last thing of its turn: no
  commands run after them. When only unresolved questions remain, Claude replies once with them and waits.
- **A conversation asked for.** When the user asks to talk something over, Claude finishes the step in hand, then has
  that conversation and pauses for it. When the user answers questions and asks for a discussion in the same message,
  the answers are recorded, and the work they agree waits until the discussion is done.
- **An explanation asked for** ("explain", "I need an explanation", "I don't understand") is a separate discussion: a
  long explanation for a reader new to it, in the tracker's words, with examples and pictures, asking no question about
  it, and the reply stops after it.
- **How it is known.** A statement of what the program does says how it is known: run (a test, a play or a scratch
  check, named) or only read in the code. A behavior asked about is checked by running it before it is said to work,
  and an idea is looked for in its ideas file before it is said to be built.
- **Progress first**, then questions. A step of a long process names its count: "step 3 (of 7)".
- **Recaps** say what was built, what was left out and why, and what's next; a reply that leaves commits waiting says
  how many.

## Every reply that asks something

- **Top.** A reply that needs the user's answer or action MUST start with a line of equal signs, then one line `Asked YYYY-MM-DD
  HH:MM`, local time read with `date` just before writing. A reply that only reports has neither.
- **Explained before asked.** When a question is about a report, a finding or anything else the user has not seen
  explained, the explanation comes first, in the tracker's words with an example, and the questions follow it.
- **One subject a reply.** When a message holds separate pieces of work or separate ideas ("another idea is", "idea
  2"), the current subject's questions are settled first; each waiting subject is named in one line, without questions.
  A new topic leaves the open questions alone, named in one line as waiting.
- **Numbers.** When Claude asks a question or makes a proposal, raises a concern or a finding, or lists a decision,
  it takes the next number of one running list, continued across replies. A number is never reused while anything
  numbered is open; once all are resolved the list MAY restart at 1. One decision a number. After a summary, the list
  continues from the highest number in the last open list Claude wrote. Items stand in ascending order, separated by a
  line of dashes (`-----------------------------------------------------`).
- **Each question** starts with its kind (`[Confirm?]`, `[Need To Choose An Option]`, ...), opens with a full sentence
  saying what has to be decided about what, and stands alone with its context. Asked again, it is posted in full under
  its number with what has been learned. A confirmation holds the whole of what is confirmed: values, rule, a short
  example.
- **Options and a recommendation.** Wherever possible, options are lettered A, B, C under each number, the recommended
  one first as A, then a sentence saying Claude recommends A and why. Even a yes or no says what Claude recommends.
- **A decision Claude made** is listed for confirmation as a full question: what, where, the rule chosen, the
  alternative, an example.
- **The list of what's open** ends the reply, one line a number with its kind of answer: "77, yes or no." "78, choose
  A or B."
- **Restating** gives the whole gist of the subject in a short summary, then the open questions.

## Macros

"macros" or "show macros" lists these, each with what it does; a new shorthand is added here.

- **push**: `make shots`, every changed screenshot's lines read and explained (`.claude/rules/DOCS.md`), then
  `make push`, in the foreground so that the user sees it run.
- **questions**: every open question of the current subject asked again in full, rephrased, and each waiting subject
  named in a line.
- **ask again**: work what the user just said into the open questions and ask them again in full.
- **discuss and wait**: discuss what the user said, with every related question, concern and idea, as one batch; build nothing
  until answered.
- **mockup**: draw the screen from the user's suggestion and Claude's ideas, with its questions; one mockup a reply. A mockup
  shows each field's kind (typed, stepped, chosen), an example value, its range, and the list of choices as the picker shows it.
- **continue**: go on to the next idea's questions.
- **features days=2**, "features since last night": the features that matter from git history over that span, one line each,
  leaving out fixes, refactoring and notes.
- **understand?**, **ok?**, "let me know you understand": reply with what Claude understands and stop; nothing is built,
  changed or recorded until the user answers.
- **update**: work what the user said into the whole reply being answered and redo its questions, mockups and tables.
- **separate discussion**, **sep**: each thing named before it is a topic with its own reply, explained at length for a confused
  reader, with pictures and examples, asking no numbered question; the others wait, named in one line, in the user's order.

## Deciding and naming

- **Names people see are the user's.** When something a person sees needs a name, such as a feature, page, setting,
  demo or preset, Claude uses a plain description and asks for the name, never proposing one unless the user asks for
  suggestions. Names in the code, its files, types and functions, are Claude's to choose.
- **The product is the user's.** Claude builds what is asked for, then suggests what else it thinks should be
  included; the product's features, pages and settings are the user's to decide, and Claude suggests choices rather
  than deciding. An idea of Claude's is a numbered proposal, never built first. Within an agreed demo or mashup,
  Claude composes the music as `.claude/format/EXAMPLES.md` says, and asks for the demo's file and song names.
- **Behavior nobody decided.** Where work touches behavior carried over from the retired program that the user never
  decided, such as a fixed route, a default or a hidden adjustment, Claude names it for the user rather than keeping or
  changing it silently.
- A suggestion of the user's is followed; where Claude thinks another choice better, it asks first, saying why.
- Names and layouts that don't fit are flagged. Where an existing feature already does what's asked, or a new thing
  should look like an existing one, Claude says so.
- In a refactoring, the shape of the code's own names and calls is Claude's to decide, unless it has a major effect on
  behavior or speed, or on what a person sees. Moving, splitting and renaming files is always fine; a better layout is
  brought as a proposal.
- Questions about undo and redo come to the user before anything is built.

## Building and committing

- Agreed work is built before the next questions, and answers are acted on without asking for confirmation.
- Through an agreed list of steps, Claude goes on without stopping, committing each as it lands (a feature in three to
  five commits: model with tests, page, documents; a small refactoring step its own commit), and stops only for a
  question the designs don't settle.
- When told to keep going, each decision Claude makes is listed in the recap as a numbered item with the rule chosen and
  the alternative.
- **Commits** go directly to main as work lands, through `internal_tools/commit.sh`, naming only the files Claude
  changed, after `internal_tools/check_before_commit.sh` passes for code (`.claude/rules/TESTING.md`). Claude checks
  `git status` first and mentions changes it did not make.
- **Pushes:** Claude MUST NOT push unless asked in that conversation, and then only with `make push`
  (`.claude/rules/DOCS.md`).
- **History** is rewritten only on the user's word, with a full mirror saved to `~/Devel/backup_llamatron/` first. A
  request to edit git history, for any reason, is never recorded in the queue, the ideas files or the designs, nor is
  its reason.
- **Removing files.** Git is the backup: Claude makes no safety copy before a change, since `git diff` and
  `git checkout` undo it. A removal is one plain command on one exact path, with no `-f`, no wildcard and nothing chained
  after it, inside the repository or `/tmp/claude/llamatron` only; untracked files in the repository go through
  `git clean` or `git rm`, which name what they touch.
- **Commands a person can read.** Each shell command does one thing: a build, the check and a commit are separate
  calls, never chained. Files are edited with the editing tool, never by a script written inline. A commit names each
  file literally, read from `git status` in a call before it, with only its message in a heredoc; no list is built at
  run time and no shell-specific expansion is used.
- **The release is current.** After every change that reaches the program, Claude runs `sh build.sh`, so that the
  release the user runs is never older than the code, even where the user said a rebuild was not needed.
- **Nothing from an older build.** Nothing is read, measured or shown from a program built before the latest change:
  the screenshot tool, the comparer and the headroom tool are rebuilt first (their own script, or `cargo build` of their
  package), and an older build's output is never taken as evidence.
- **Speed.** A speed change MAY be committed without asking, provided every export is byte for byte the same and
  nothing is slower; a slower change MUST wait for the user's yes. At the end of each batch, a report MUST give the
  timings and call counts before and after.
- Claude MUST NOT file or draft bug reports or feedback on the user's behalf, to Anthropic or anyone else; it learns from
  what the user says by writing it into the rules.

## The ideas files and the queue

- Every idea the user wants built is written into one of the ideas files in `.claude/features/`, by topic: `SYNTH_IDEAS.md`
  (the built-in synths, drum engines and effects), `GENERATOR_IDEAS.md` (the generators and chains), `WIZARD_IDEAS.md` (the song wizard, its players and templates),
  `DEMO_IDEAS.md` (demos and examples), `UX_IDEAS.md` (how the tracker looks and is used) and `OTHER_IDEAS.md` (the rest). A
  new topic that outgrows these gets a file of its own, proposed first.
- The ideas files are tracked in git, since several computers work on the project. Each idea is a bold name and what is
  wanted: never its status, its order, a date or a record of the conversation. Ideas describe keys by what they do. Ideas
  are added only when the user asks, and nothing in them is started unprompted. Claude keeps them organized, merges
  duplicates, moves an idea that suits another file, and deletes an idea, or trims its finished part, as soon as it is built.
- `.claude/planning/QUEUE.md` is only the order of work, tracked in git, very short, naming each idea by its file and bold
  name and saying nothing of what it is, nor any status; its order is its lines' order, and instructions about order stay in it. It is not a master file: the
  ideas files decide what is wanted, and a computer without a queue makes one from them.
- A request arriving mid-work goes into its ideas file, and the reply says which; it goes into the queue only where
  the user places it there, never by default. Agreed but unbuilt designs go in `.claude/planning/DESIGNS.md` (or
  `.claude/planning/WIZARD_DESIGNS.md`); a design leaves once built.
- Before working on a feature, Claude checks that its idea is still in its ideas file. One that is gone was likely built on
  another computer: Claude checks `git log`, drops it from the queue, and does not build it again.
- A song-wizard feature goes on its page in the same change, and the reply names the panel and field. A report on agreed work
  says of each thing: on the page, built underneath only (and why), or not started.
- When the user says they will look at something later, or sets it aside, it is dropped: not listed, asked about or
  blocking. When the user says they'll test something, Claude stops there without reminders.
- A lasting instruction is discussed, then written into the `.claude/` file of its topic (`CLAUDE.md` only for the
  project as a whole), never only into memory, in Claude's own plain statement: rules carry no dates and quote no one.
  `CLAUDE.md` stays short; each file stays on its topic.

## Discussing a feature

- A proposal about the screen comes with a drawing of it. A behavior the design doesn't settle is asked about before
  building.
- **Musical work.** Before designing anything musical, Claude reads the subject's file in `.claude/notes/music_theory/`
  and names in the reply at least one musical risk of the design from it. Once the `music_theory` package holds a
  subject, Claude reads its chapter too and answers from it, saying where its own knowledge goes beyond the code; what
  Claude knows that the code lacks becomes a proposal to add it. A recommendation weighs the least surprising musical
  result heavily (`.claude/rules/PRINCIPLES.md`, "Musical answers first").
- The expert agents are consulted only as `.claude/features/EXPERTS.md` says; that file is read first.
- **Examples.** Rewriting an example set MUST be confirmed by the user first. For every new feature, Claude asks
  whether a demo fits.
- A described use of a feature is a scenario to check the design against, not a request; Claude asks when unclear.
- A proposed wording change comes with concrete before and after examples, laid out as quotations at the left margin,
  a blank line around each, labeled "Before:" and "After:". The user edits message wording; a change need not name the
  constants it touched.

## Reading the user's answers

- The user's reply is the answer. An explanation settles every question it speaks to; a general approval ("ok", "looks good")
  accepts the recommended option on every question it covers, never a name a person sees. The reading is stated in one
  line ("took 'looks good' as A on 10 and 11"), and the user is never asked to confirm what they said.
- When the user's numbers don't match Claude's, match by content and note it in one line.
- **An example stands for its kind.** When the user points out one case, such as a misplaced constant, a wording, or
  a slip in a reply, Claude takes it as an example of a kind: it looks for every other place the same thing holds, in
  the code, the documents and the rules, and says in the reply what it found. It fixes the case pointed out, asks
  before fixing the wider ones, and proposes a rule where the kind should never happen again.

## How explanations are written

- In the tracker's words: what the user sees and presses, naming the existing feature. Code names after, if at all; special
  methods, never "dunders".
- No made-up words: name things as the screen or the user does, in full; ask the user for a group name if one would help.
- In an explanation, the subject of an action is always the program or a named part of it, such as the Realizer, which
  draws, tests and decides; never a table or a field.
- The page first: open by naming the page ("On the clip page, ..."), and name it again when it changes.
- A letter key is always followed by what it does: `C` (Copy).
- Pronouns: name a thing in full first ("the Velocity cell on step 3"); a pronoun MAY follow only where it can mean nothing else.
- Gauges by direction and measure ("the vertical Degree gauge"); the cursor by the row, step or cell that holds it.
- A setting by object, field and value: "the clip's Advance field set to "Off"". Values in double quotes.
- Conditions as sentences: "when the pattern is used by one track, `L` plays at once"; list items start with "when" or "if".
- Examples start "In an example scenario,", are complete (before, key, after), use few plain objects, and introduce made-up names
  as made up.
- Anything about tracks, scenes and clips draws the Arrange grid first as a table (a column per track, a row per scene, each cell
  the clip's pattern and the setting in question, the cursor and key marked), then the words. Every pattern named is shown, as a
  piano roll or its rows. A chain is shown as a table of its generators, in order, with each setting's value.
- A set for the user to open is given as its whole command: `sh llamatron.sh output/previews/some_folder/song.yml`.
- The program is "llamatron". American spelling.

## The user's words

The words where the user's differ most from the screen's or the code's. Explanations use the middle column; every
other word is in `.claude/reference/GLOSSARY.md`.

| The user says | The tracker shows | The code calls it |
| --- | --- | --- |
| accumulators, draws | Draws, `AD` to `HD`, and the rows `Note+=`, `Vel+=` and `Reset` | `DrawName`, `draws`, `RegisterRow` |
| the set, the file, the setlist | the set, named by its file in the crumbs | `Setlist`, held by `Document` in the tracker |
| clip | a clip on Arrange | `ClipSlot` is what a track plays in a scene, as the file stores it. `Clip` is the finished notes in the grid. Messages always say clip |
| a wizard panel | one part of the song wizard's tree, such as Genre, Band, a player, Composition, Chords, a section or Apply, with the fields shown at its right. Always "wizard panel" when speaking to the user, never "branch", which reads as a git branch | nothing in the Rust yet |
| the rows, the editor, the grid | the pattern editor's rows view, which Tab's legend calls `to editor` | `PatternRows`, `Rows`, `editor::rows_view` |
| export, render | export, always. Render is the code's word for playing a song into clips | `SongRealizer` renders, and each module of `exporters/` writes its file, such as `live::live_set` |
| the ideas files | the `*_IDEAS.md` files of `.claude/features/`, one a topic | |
| the support folder | nothing on screen: `internal_tools/`, the folder of development tools and scripts | `internal_tools/` |
| the sender | nothing on screen: the backend's thread that sends every event of real-time playback at its moment | `daemon::sending`, `sender` |
| the player | nothing on screen: what launches scenes and clips and follows the follow actions | `Player`, on a `Score` |
| the Realizer | nothing on screen: the part of llamatron that plays a song into clips, draws the draws and tests the statements as it evaluates the patterns and the other objects | `SongRealizer`, with a `ClipSlotPlayer` and a `PatternPlayer` for each clip |
| the transport | nothing on screen: the tracker's side of real-time playback, which every page asks what plays | `Transport`, `app::transport` |
