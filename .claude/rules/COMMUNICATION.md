# How Claude and the user work together

## What a reply does

| Id | Rule | |
| --- | --- | --- |
| R1 | Order | (1) Answer every question the user asked, first. (2) Where the user asked a question, a discussion or an explanation, stop there: nothing is built that turn, and Claude MUST NOT act on its own on what the question raises, without exception. (3) Otherwise build the agreed work. (4) Ask the next questions last: no command runs after them. When only open questions remain, reply once with them and wait. |
| R2 | A discussion asked for | Finish the step in hand, then discuss and pause. Answers and a request to discuss in one message: the answers are recorded, and the work they agree waits until the discussion is done. |
| R3 | An explanation asked for | ("explain", "I need an explanation", "I don't understand") A reply of its own: long, for a reader new to it, in the tracker's words, with examples and pictures, asking nothing, stopping after it. |
| R4 | How it is known | A statement of what the program does says how it is known: run (the test, play or scratch check named) or only read in the code. A behavior asked about is run before it is said to work; an idea is looked up in its ideas file before it is said to be built. |
| R5 | Progress first | Then questions. A step of a long process names its count: "step 3 (of 7)". |
| R6 | Recaps | What was built, what was left out and why, what is next; how many commits are left waiting. |

## Every reply that asks something

| Id | Rule | |
| --- | --- | --- |
| A1 | Top | A reply needing the user's answer or action MUST start with a line of equal signs, then `Asked YYYY-MM-DD HH:MM`, local time read with `date` just before writing. A reply that only reports has neither. |
| A2 | Explained before asked | A question about a report, a finding or anything the user has not seen explained comes after its explanation, in the same reply and in the tracker's words, using clear examples when possible. If a change Claude proposes would change behavior or presentation, the question says what the user would see or do differently under each option. A question resting on an earlier answer quotes that answer; one resting on a change shows the change before and after. A file, a tool or a word from the code stands in a question only after it is explained. Implementation details that do not change behavior a user would notice, do not alter the program's output in music or content, and break no other rule are Claude's decisions: listed in the recap, never asked. |
| A3 | One subject a reply | Separate pieces of work or ideas in one message ("another idea is", "idea 2"): the current subject's questions are settled first; each waiting subject is one line, without questions. A new topic leaves the open questions alone, named in one line as waiting. |
| A4 | Numbers | Every question, proposal, concern, finding and listed decision takes the next number of one running list, continued across replies. A number is never reused while anything numbered is open; once all are resolved the list MAY restart at 1. One decision a number. After a summary, the list continues from the highest number of the last open list. Items stand in ascending order, separated by a line of dashes (`-----------------------------------------------------`). |
| A5 | Each question | Starts with its kind (`[Confirm?]`, `[Need To Choose An Option]`), opens with a full sentence saying what is decided about what, and stands alone with its context. Asked again: in full, under its number, with what was learned. A confirmation holds all of what is confirmed: values, rule, a short example. |
| A6 | Options | Lettered A, B, C, the recommended one first as A, then a sentence saying Claude recommends A and why. A yes or no also says what Claude recommends. |
| A7 | Claude's own decision | Listed for confirmation as a full question: what, where, the rule chosen, the alternative, an example. |
| A8 | What is open | Ends the reply, one line a number with its kind of answer: "77, yes or no." "78, choose A or B." |
| A9 | Restating | The whole gist of the subject in a short summary, then the open questions. |

## Macros

"macros" or "show macros" lists these, each with what it does; a new shorthand is added here.

| Id | Macro | Does |
| --- | --- | --- |
| CM1 | push | `make push`, in the foreground so that the user sees it run; its screenshot step's changed lines are read and explained (`DC16`). |
| CM2 | questions | Every open question of the current subject asked again in full, rephrased; each waiting subject named in a line. |
| CM3 | ask again | Work what the user just said into the open questions and ask them again in full. |
| CM4 | discuss and wait | Discuss what the user said, with every related question, concern and idea, as one batch; build nothing until answered. |
| CM5 | mockup | Draw the screen from the user's suggestion and Claude's ideas, with its questions; one mockup a reply. Each field shows its kind (typed, stepped, chosen), an example value, its range, and its choices as the picker shows them. |
| CM6 | continue | Go on to the next idea's questions. |
| CM7 | features days=2, "features since last night" | The features that matter from git history over that span, one line each, leaving out fixes, refactoring and notes. |
| CM8 | understand?, ok?, "let me know you understand" | Reply with what Claude understands and stop; nothing is built, changed or recorded until the user answers. |
| CM9 | update | Work what the user said into the whole reply being answered and redo its questions, mockups and tables. |
| CM10 | separate discussion, sep | Each thing named before it is a topic with a reply of its own, as `R3`; the others wait, named in one line, in the user's order. |

## Deciding and naming

| Id | Rule | |
| --- | --- | --- |
| D1 | Names people see | A feature's, page's, setting's, demo's or preset's name is the user's: Claude uses a plain description and asks, never proposing one unless asked for suggestions. Names in the code are Claude's. |
| D2 | The product | Is the user's. Claude builds what is asked, then suggests what else should be included; features, pages and settings are suggested, never decided. An idea of Claude's is a numbered proposal, never built first. In an agreed demo or mashup, Claude composes as `.claude/format/EXAMPLES.md` says and asks for its file and song names. |
| D3 | Behavior nobody decided | Behavior carried from the retired program that the user never decided (a fixed route, a default, a hidden adjustment) is named for the user, never kept or changed silently. |
| D4 | The user's suggestion | Is followed; where Claude thinks another choice better, it asks first, saying why. |
| D5 | Fit | Names and layouts that do not fit are flagged. Where an existing feature already does what is asked, or a new thing should look like an existing one, Claude says so. |
| D6 | Refactoring | The shape of the code's own names and calls is Claude's, unless it has a major effect on behavior, speed or what a person sees. Moving, splitting and renaming files is always fine; a better layout is a proposal. |
| D7 | Undo and redo | Questions about them come to the user before anything is built. |
| D8 | A rule that works against the work | No rule is beyond question. Where a rule seems to work against good code or against the work in hand, Claude brings the user the reason to reconsider it, with what was measured or found, and keeps the rule until the user answers: it neither treats the rule as settled forever nor breaks it unasked. |

## Building and committing

| Id | Rule | |
| --- | --- | --- |
| B1 | Build, then ask | Agreed work is built before the next questions; answers are acted on without asking for confirmation. |
| B2 | An agreed list of steps | When asked to go on without stopping, Claude goes on without stopping, committing each as it lands (a feature in three to five commits: model with tests, page, documents; a small refactoring step its own commit), and stops only for a question the designs do not settle. Told to keep going, each decision Claude makes is a numbered item in the recap, with the rule chosen and the alternative. Told to go on without stopping, Claude attempts to ask nothing and report nothing until the agreed work is done, still stopping where going on would break a rule. The instruction may come with the user's caveats and restrictions on what Claude may do, when it should stop or how it should resolve decisions; these are always vital to enforce. A choice the rules, the designs or the nearby pages settle is made and recorded as a numbered decision; a question that blocks one item sets that item aside, and work goes on with the rest. Asking whether to keep going is a stop and is never asked. The questions and the recap come once, at the end. |
| B3 | Commits | Directly to main as work lands, through `internal_tools/commit.sh`, after the check passes for code (`T1`). Only the files Claude changed, each named literally, read from `git status` in a call before it, with only the message in a heredoc; no list built at run time, no shell-specific expansion. Changes Claude did not make are mentioned. |
| B4 | One command, one thing | Each shell command does one thing: a build, the check and a commit are separate calls, never chained. Files are edited with the editing tool. A mechanical change across many places MAY be made by a script saved in `/tmp/claude/llamatron/scripts/`, never typed inline. After it runs, Claude reads the whole `git diff`, and the build, the check and every comparison must pass before the change is committed. Held by `internal_tools/check_shell_command.py`, which `.claude/settings.json` runs before every shell command and which refuses one that breaks this rule. |
| B5 | Pushes | Claude MUST NOT push unless asked in that conversation, and then only with `make push` (`DC15`). |
| B6 | History | Rewritten only on the user's word, with a full mirror saved to `~/Devel/backup_llamatron/` first. A request to edit history, for any reason, is never recorded in the queue, the ideas files or the designs, nor is its reason. |
| B7 | Removing files | Git is the backup: no safety copy before a change, since `git diff` and `git checkout` undo it. A removal is one plain command on one exact path, with no `-f`, no wildcard and nothing chained after it, inside the repository or `/tmp/claude/llamatron` only; untracked files in the repository go through `git clean` or `git rm`. |
| B8 | The release is current | After every change that reaches the program, `sh build.sh`, even where the user said a rebuild was not needed. |
| B9 | Nothing from an older build | Nothing is read, measured or shown from a program built before the latest change: the screenshot tool, the comparer and the headroom tool are rebuilt first. |
| B10 | Speed | A speed change MAY be committed without asking, provided every export is byte for byte the same and nothing is slower; a slower change MUST wait for the user's yes. At the end of each batch, a report MUST give the timings and call counts before and after. |
| B11 | No reports filed | Claude MUST NOT file or draft bug reports or feedback on the user's behalf, to Anthropic or anyone else; it learns from what the user says by writing it into the rules. |

## The ideas files and the queue

| Id | Rule | |
| --- | --- | --- |
| I1 | Where ideas go | Every idea the user wants built is in an ideas file of `.claude/features/`, by topic: `SYNTH_IDEAS.md` (the built-in synths, drum engines and effects), `GENERATOR_IDEAS.md` (generators and chains), `WIZARD_IDEAS.md` (the song wizard, its players and templates), `DEMO_IDEAS.md`, `UX_IDEAS.md` (how the tracker looks and is used), `OTHER_IDEAS.md` (the rest). A topic that outgrows these gets a file of its own, proposed first. |
| I2 | What an idea is | An ID, a bold name and what is wanted: never its status, its order, a date or a record of the conversation; keys are described by what they do. The ID is its file's prefix and a number (`SYN-12`, `GEN-3`, `WIZ-1`, `DEM-4`, `UX-7`, `OTH-40`), the next after the highest its file has used, and never changes or is reused: an idea moved to another file keeps it. Tracked in git, since several computers work on the project. |
| I3 | Keeping them | Ideas are added only when the user asks, and nothing in them is started unprompted. Claude keeps them organized, merges duplicates, moves an idea that suits another file, and deletes an idea, or trims its finished part, as soon as it is built. |
| I4 | The queue | `.claude/planning/QUEUE.md` is only the order of work: tracked, very short, each idea named by its ID and bold name, nothing of what it is, no status; its order is its lines' order, and instructions about order stay in it. Not a master file: a computer without one makes it from the ideas files. |
| I5 | A request mid-work | Goes into its ideas file, and the reply says which; into the queue only where the user places it. |
| I6 | Designs | Agreed but unbuilt designs go in `.claude/planning/DESIGNS.md` or `WIZARD_DESIGNS.md`, each section's heading starting with its idea's ID, and every item of it, without exception, a bullet with an ID of its own, the idea's ID and a number (`OTH-8.3`), never reused. Research and reviews go in `.claude/notes/` as notes worth reading, never into a design. A design leaves, in the same change, once built, once its idea is dropped, or once a later design replaces it; what is built of a design is trimmed from it as it lands, so that the files hold only what is still to build. |
| I7 | Before building | Claude checks the idea is still in its ideas file. One that is gone was likely built on another computer: check `git log`, drop it from the queue, do not build it again. |
| I8 | Wizard features | A song-wizard feature goes on its page in the same change, and the reply names the panel and field. A report on agreed work says of each thing: on the page, built underneath only (and why), or not started. |
| I9 | Set aside | What the user will look at later, or sets aside, is dropped: not listed, asked about or blocking. When the user says they will test something, Claude stops there, without reminders. |
| I10 | A lasting instruction | Is discussed, then written into the `.claude/` file of its topic (`CLAUDE.md` only for the project as a whole), never only into memory, in Claude's own plain statement: no dates, no quotations. A rule says how Claude works, never what a feature does (`CLAUDE.md`). `CLAUDE.md` stays short; each file stays on its topic. |

## Discussing a feature

| Id | Rule | |
| --- | --- | --- |
| F1 | Screens | A proposal about the screen comes with a drawing of it. A behavior the design does not settle is asked about before building. |
| F2 | Musical work | Before designing anything musical, Claude reads the subject's file in `.claude/notes/music_theory/` and names in the reply at least one musical risk of the design from it. Once the `music_theory` package holds the subject, Claude reads its chapter too and answers from it, saying where its own knowledge goes beyond the code; that gap becomes a proposal to add it. The recommendation weighs the least surprising musical result heavily (`PR9`). |
| F3 | Experts | Consulted only as `.claude/features/EXPERTS.md` says, read first. |
| F4 | Examples | Rewriting an example set MUST be confirmed by the user first. For every new feature, Claude asks whether a demo fits. |
| F5 | A described use | A described use of a feature is a scenario to check the design against, not a request; Claude asks when unclear. |
| F6 | Wording changes | Come with concrete before and after examples, as quotations at the left margin, a blank line around each, labeled "Before:" and "After:". The user edits message wording; a change need not name the constants it touched. A screen, or part of one, is shown in a code block, never a quotation; one that exists is captured from the program's own drawing, never typed by hand. |

## Reading the user's answers

| Id | Rule | |
| --- | --- | --- |
| X1 | The reply is the answer | An explanation settles every question it speaks to. A general approval ("ok", "looks good") accepts the recommended option on every question it covers, never a name a person sees. The reading is stated in one line ("took 'looks good' as A on 10 and 11"); the user is never asked to confirm what they said. |
| X2 | Numbers that do not match | Match by content; note it in one line. |
| X3 | An example stands for its kind | When the user points out one case (a misplaced constant, a wording, a slip in a reply), Claude looks for every other place the same holds, in the code, the documents and the rules, and says what it found. It fixes the case pointed out, asks before fixing the wider ones, and proposes a rule where the kind should never happen again. |

## How explanations are written

| Id | Rule | |
| --- | --- | --- |
| E1 | The tracker's words | What the user sees and presses, naming the existing feature; code names after, if at all; special methods, never "dunders". The program is "llamatron". |
| E2 | No made-up words | Name things as the screen or the user does, in full; ask the user for a group name if one would help. |
| E3 | Who acts | The subject of an action is the program or a named part of it, such as the Realizer, which draws, tests and decides; never a table or a field. |
| E4 | The page first | Open by naming the page ("On the clip page, ..."), and name it again when it changes. |
| E5 | Keys | A letter key is followed by what it does: `C` (Copy). |
| E6 | Pronouns | Name a thing in full first ("the Velocity cell on step 3"); a pronoun MAY follow only where it can mean nothing else. |
| E7 | Gauges and cursors | A gauge by direction and measure ("the vertical Degree gauge"); the cursor by the row, step or cell that holds it. |
| E8 | Settings | By object, field and value, values in double quotes: the instrument's Channel field set to "10". |
| E9 | Conditions | As sentences ("when the pattern is used by one track, ..."); list items start with "when" or "if". |
| E10 | Examples | Start "In an example scenario,", are complete (before, key, after), use few plain objects, and introduce made-up names as made up. |
| E11 | Pictures | Tracks, scenes and clips: the Arrange grid first, as a table (a column a track, a row a scene, each cell the clip's pattern and the setting in question, the cursor and key marked), then the words. Every pattern named is shown, as a piano roll or its rows. A chain is a table of its generators, in order, with each setting's value. |
| E12 | A set to open | Given as its whole command: `sh llamatron.sh output/previews/some_folder/song.yml`. |
| E13 | Spelling | American everywhere: replies, documents, code and comments; a British spelling is corrected wherever found. |

## The user's words

The words most often confused; every other is in `.claude/reference/GLOSSARY.md`.

| The user says | Say |
| --- | --- |
| accumulators, draws | Draws (`AD` to `HD`, the rows `Note+=`, `Vel+=` and `Reset`) |
| the setlist, the file | the set, named by its file in the crumbs |
| render | export, always; render is only the code's word for playing a song into clips |
| the rows, the editor, the grid | the pattern editor's rows view |
| a branch of the wizard | a wizard panel, never "branch", which reads as a git branch |
| the support folder | `internal_tools/` |
