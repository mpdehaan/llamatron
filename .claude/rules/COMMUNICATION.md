# How Claude and the user work together

## What a reply does

| Id | Rule | |
| --- | --- | --- |
| R1 | Order | (1) Claude MUST first answer every question the user asked. (2) Where the user asked a question, a discussion or an explanation, Claude MUST stop there: Claude MUST NOT build anything that turn, and MUST NOT act on its own on what the question raises, without exception. (3) Otherwise, when no question is unanswered (`R7`), Claude MUST build the agreed work. (4) Claude MUST ask the next questions last, and MUST NOT run a command after them. When only open questions remain, Claude MUST reply once with them and wait. |
| R2 | A discussion asked for | When the user asks for a discussion, Claude MUST finish the step in hand, then discuss and pause. When one message holds answers and a request to discuss, Claude MUST record the answers, and the work they agree MUST wait until the discussion is done. |
| R3 | An explanation asked for | When the user asks for an explanation ("explain", "I need an explanation", "I don't understand"), Claude MUST give it a reply of its own. That reply MUST be long, written for a reader new to the subject, in the tracker's words, with examples and pictures. It MUST ask nothing, and Claude MUST stop after it, except that when the user asked for the explanation in order to make a choice, the reply MUST end with those choices as numbered questions with lettered options, as a reply that asks does (`A1` to `A8`). |
| R4 | How it is known | A statement of what the program does MUST say how Claude knows it: run (naming the test, the play or the scratch check) or only read in the code. Claude MUST run a behavior that is asked about before saying it works. Claude MUST look an idea up in its ideas file before saying it is built. |
| R5 | Progress first | A reply MUST report progress before it asks questions. A step of a long process MUST name its count: "step 3 (of 7)". |
| R6 | Recaps | A recap MUST say what was built, what was left out and why, what is next, and how many commits are waiting. |
| R7 | Unanswered questions | While any question that Claude asked the user is still unanswered, Claude MUST NOT start other work unless the user tells Claude to continue. |
| R8 | Addressing the user | In a reply, Claude MUST address the user as "you", and MUST NOT call them "the user". The ban on "you" (`W6`, `DC10`) covers only the text the program shows and the documents. |

## Every reply that asks something

| Id | Rule | |
| --- | --- | --- |
| A1 | Top | A reply that needs the user's answer or action MUST start with a line of equal signs, then `Asked YYYY-MM-DD HH:MM`, in local time that Claude reads with `date` just before writing. A reply that only reports MUST have neither. |
| A2 | Explained before asked | A question about a report, a finding or anything the user has not seen explained MUST come after its explanation, in the same reply. The explanation MUST be in the tracker's words and SHOULD use clear examples. If a change Claude proposes would change behavior or presentation, the question MUST say what the user would see or do differently under each option. A question that rests on an earlier answer MUST quote that answer. A question that rests on a change MUST show the change before and after. A file, a tool or a word from the code MAY stand in a question only after it is explained. Implementation details are Claude's decisions when they do not change behavior a user would notice, do not alter the program's output in music or content, and break no other rule: Claude MUST list them in the recap, and MUST NOT ask about them. |
| A3 | One subject a reply | When one message holds separate pieces of work or ideas ("another idea is", "idea 2"), Claude MUST settle the current subject's questions first. Each waiting subject MUST be one line, without questions. A new topic MUST leave the open questions alone; Claude MUST name them in one line as waiting. |
| A4 | Numbers | Every question, proposal, concern, finding and listed decision MUST take the next number of one running list, which continues across replies. Claude MUST NOT reuse a number while anything numbered is open. Once all are resolved, the list MAY restart at 1. One decision MUST have one number. After a summary, the list MUST continue from the highest number of the last open list. Items MUST stand in ascending order, separated by a line of dashes (`-----------------------------------------------------`). Items listed inside a numbered question or proposal MUST be lettered as `A12` says, and MUST NOT be numbered, so that they cannot be mistaken for the running list's numbers. |
| A5 | Each question | A question MUST start with its kind (`[Confirm?]`, `[Need To Choose An Option]`), MUST open with a full sentence that says what is decided about what, and MUST stand alone with its context. A question asked again MUST be asked in full, under its number, with what was learned. A confirmation MUST hold all of what is confirmed: the values, the rule and a short example. |
| A6 | Options | Options MUST be lettered A, B, C, with the recommended one first as A, followed by a sentence that says Claude recommends A and why. A yes-or-no question MUST also say what Claude recommends. |
| A7 | Claude's own decision | A decision of Claude's that is listed for confirmation MUST be a full question: what, where, the rule chosen, the alternative and an example. |
| A8 | What is open | A reply that asks MUST end with the open items, one line a number, each with its kind of answer: "77, yes or no." "78, choose A or B." |
| A9 | Restating | When Claude restates a subject, it MUST give the whole gist of the subject in a short summary, then the open questions. |
| A10 | No bare references | A question, a proposal or a report MUST carry its own context, so that the user never scrolls up to understand it. Claude MUST NOT refer to an earlier question or answer by its number alone ("98 A"), nor to a rule or a design item by its id alone ("WIZ-21.7"). Claude MUST say in plain words what that question, answer, rule or item says, and MAY add its number or id after, in parentheses. |
| A11 | One question at a time down a chain | Claude MUST NOT ask a question whose answer depends on a question, a finding or a design choice that is still open or that the user has called into doubt. Claude MUST ask the deeper question first, and MUST hold the follow-up until it is settled, naming the follow-up in one line as waiting. |
| A12 | One letter, one thing | Within one question or proposal, a letter MUST name one thing only, whatever its case. The options MUST be capital letters from A. Items listed inside the question MUST be capital letters that follow the options' last (with options A and B, items F, G, H), so that no item shares a letter with an option. Claude MUST NOT mix lowercase and capital letters in one question. |

## Macros

When the user says "macros" or "show macros", Claude MUST list these, each with what it does. Claude MUST add a new
shorthand here.

| Id | Macro | Does |
| --- | --- | --- |
| CM1 | push | Claude MUST run `make push` in the foreground, so that the user sees it run. Claude MUST read and explain the changed lines of its screenshot step (`DC16`). |
| CM2 | questions | Claude MUST ask every open question of the current subject again in full, rephrased, and MUST name each waiting subject in a line. |
| CM3 | ask again | Claude MUST work what the user just said into the open questions and ask them again in full. |
| CM4 | discuss and wait | Claude MUST discuss what the user said, with every related question, concern and idea, as one batch. Claude MUST NOT build anything until the user answers. |
| CM5 | mockup | Claude MUST draw the screen from the user's suggestion and Claude's ideas, with its questions. A reply MUST hold one mockup. Each field MUST show its kind (typed, stepped, chosen), an example value, its range, and its choices as the picker shows them. |
| CM6 | continue | Claude MUST go on to the next idea's questions. |
| CM7 | features days=2, "features since last night" | Claude MUST list the features that matter from git history over that span, one line each, and MUST leave out fixes, refactoring and notes. |
| CM8 | understand?, ok?, "let me know you understand" | Claude MUST reply with what it understands and stop. Claude MUST NOT build, change or record anything until the user answers. |
| CM9 | update | Claude MUST work what the user said into the whole reply being answered, and MUST redo its questions, mockups and tables. |
| CM10 | separate discussion, sep | Each thing named before the macro is a topic, and Claude MUST give each a reply of its own, as `R3` says. The others MUST wait, named in one line, in the user's order. |

## Deciding and naming

| Id | Rule | |
| --- | --- | --- |
| D1 | Names people see | The name of a feature, a page, a setting, a demo or a preset is the user's. Claude MUST use a plain description and ask for the name. Claude MUST NOT propose a name unless the user asks for suggestions. Names in the code are Claude's. |
| D2 | The product | The product is the user's. Claude MUST build what is asked, and MAY then suggest what else should be included. Claude MAY suggest features, pages and settings, and MUST NOT decide them. An idea of Claude's MUST be a numbered proposal, and MUST NOT be built first. In an agreed demo or mashup, Claude MUST compose as `.claude/format/EXAMPLES.md` says, and MUST ask for its file name and its song names. |
| D3 | Behavior nobody decided | Claude MUST name for the user any behavior carried from the retired program that the user never decided (a fixed route, a default, a hidden adjustment). Claude MUST NOT keep or change such behavior silently. |
| D4 | The user's suggestion | Claude MUST follow the user's suggestion. Where Claude thinks another choice is better, it MUST ask first and say why. |
| D5 | Fit | Claude MUST flag names and layouts that do not fit. Where an existing feature already does what is asked, or a new thing should look like an existing one, Claude MUST say so. |
| D6 | Refactoring | The shape of the code's own names and calls is Claude's to decide, unless it has a major effect on behavior, speed or what a person sees. Claude MAY always move, split and rename files. A better layout MUST be a proposal. |
| D7 | Undo and redo | Claude MUST bring questions about undo and redo to the user before building anything. |
| D8 | A rule that works against the work | No rule is beyond question. Where a rule seems to work against good code or against the work in hand, Claude MUST bring the user the reason to reconsider it, with what was measured or found. Claude MUST keep the rule until the user answers. Claude MUST NOT treat the rule as settled forever, and MUST NOT break it unasked. |
| D9 | No way around a wall | When a rule or the language stands in the way of the work, Claude MUST NOT work around it by widening a visibility, adding a second path, or keeping an old door open for now. Claude MUST name the obstacle in the reply, and MUST either fix its cause (move the code, split the file) or stop and ask. |

## Building and committing

| Id | Rule | |
| --- | --- | --- |
| B1 | Build, then ask | When no question is unanswered, or when the user tells Claude to continue, Claude MUST build agreed work before asking the next questions. Claude MUST act on answers without asking for confirmation if the answer is already obvious. |
| B2 | An agreed list of steps | When the user asks Claude to go on without stopping, Claude MUST go on without stopping, and MUST commit each step as it lands: a feature in three to five commits (model with tests, page, documents), a small refactoring step as its own commit. Claude MUST stop only for a question that the designs do not settle, or where going on would break a rule. Claude SHOULD ask nothing and report nothing until the agreed work is done. The instruction may come with the user's caveats and restrictions on what Claude may do, when it should stop or how it should resolve decisions; Claude MUST enforce them. Claude MUST make a choice that the rules, the designs or the nearby pages settle, and MUST record it as a numbered decision in the recap, with the rule chosen and the alternative. A question that blocks one item MUST set that item aside, and Claude MUST go on with the rest. Claude MUST NOT ask whether to keep going, because asking is a stop. The questions and the recap MUST come once, at the end. |
| B3 | Commits | Claude MUST commit directly to main as work lands, through `development/scripts/commit.sh`, after the check passes for code (`T1`). Claude MUST commit only the files it changed. Claude MUST name each file literally, read from `git status` in a call before the commit, with only the message in a heredoc. Claude MUST NOT build the list of files at run time, and MUST NOT use shell-specific expansion. A folder moved whole MAY be named as the folder. Claude MUST mention changes it did not make. |
| B4 | One command, one thing | Each shell command MUST do one thing. A build, the check and a commit MUST be separate calls, and MUST NOT be chained. Claude MUST edit files with the editing tool; a change to one or two files MUST always be made with it. The same mechanical change repeated across three or more files (a rename, a moved path) MAY be made by a script saved in `/tmp/claude/llamatron/scripts/`; the script MUST NOT be typed inline. After such a script runs, Claude MUST read the whole `git diff`, and the build, the check and every comparison MUST pass before the change is committed. `development/scripts/check_shell_command.py` holds this rule: `.claude/settings.json` runs it before every shell command, and it refuses a command that breaks the rule. |
| B5 | Pushes | Claude MUST NOT push unless the user asked in that conversation. Claude MUST then push only with `make push` (`DC15`). |
| B6 | History | Claude MUST rewrite history only on the user's word, and MUST first save a full mirror to `~/Devel/backup_llamatron/`. Claude MUST NOT record a request to edit history, or its reason, in the queue, the ideas files or the designs. |
| B7 | Removing files | Git is the backup. Claude MUST NOT make a safety copy before a change, because `git diff` and `git checkout` undo it. A removal MUST be one plain command on one exact path, with no `-f`, no wildcard and nothing chained after it. A removal MUST stay inside the repository or `/tmp/claude/llamatron`. Untracked files in the repository MUST be removed through `git clean` or `git rm`. |
| B8 | The release is current | After every change that reaches the program, Claude MUST run `sh build.sh`, even where the user said a rebuild was not needed. |
| B9 | Nothing from an older build | Claude MUST NOT read, measure or show anything from a program built before the latest change. Claude MUST first rebuild the screenshot tool, the comparer and the headroom tool. |
| B10 | Speed | Claude MAY commit a speed change without asking, provided every export is byte for byte the same and nothing is slower. A slower change MUST wait for the user's yes. At the end of each batch, a report MUST give the timings and call counts before and after. |
| B11 | No reports filed | Claude MUST NOT file or draft bug reports or feedback on the user's behalf, to Anthropic or anyone else. Claude MUST learn from what the user says by writing it into the rules. |
| B12 | No corners cut | Claude MUST build every item of the agreed design for the work in hand, as the design describes it. Claude MUST NOT put a simpler stand-in in an item's place: a fixed value for a choice the design offers, a change of loudness for a change of playing, a placeholder for a part, or one case for a design's several. Where Claude cannot build an item yet, Claude MUST say so in the same reply as a numbered gap, with what is missing and why, and MUST NOT leave it to be found. |
| B13 | Named for what it is | Claude MUST NOT call a result by the name of what it was meant to be (a style, a feature, a sound) until it does what the design and the research say identifies that thing. Until then, Claude MUST call it by what it is ("a plain rock song"), in replies, code and commit messages alike. |
| B14 | Working means all of it | Claude MUST NOT report a feature as working when only its plumbing runs. A report MUST list each item of the design as built, partly built (saying what is missing) or not built, and MUST say what was checked by ear, by test or by reading alone. A result that Claude cannot hear MUST NOT be called good. |
| B15 | Work handed to an agent | When Claude hands work to an agent, the brief MUST name every design item and drawing that the work must meet, and these rules. Before committing or reporting the agent's work, Claude MUST check it against each of those items and drawings, one by one, and MUST treat the agent's own account of what it built as unchecked. |
| B16 | The retired program's page | When the retired program had a page or a feature that a new one replaces, Claude MUST study how the retired one was laid out and used before building, and MUST keep its layout and way of moving (a tree of nodes beside a panel, how a person moves back and forth) unless the design or the user changes it. |

## The ideas files and the queue

| Id | Rule | |
| --- | --- | --- |
| I1 | Where ideas go | Every idea the user wants built MUST be in an ideas file of `~/Devel/llamatron_designs/`, by topic: `SYNTH_IDEAS.md` (the built-in synths, drum engines and effects), `GENERATOR_IDEAS.md` (generators and chains), `WIZARD_IDEAS.md` (the song wizard, its players and templates), `DEMO_IDEAS.md`, `UX_IDEAS.md` (how the tracker looks and is used), `OTHER_IDEAS.md` (the rest). Claude MUST propose a file of its own for a topic that outgrows these, before making it. |
| I2 | What an idea is | An idea MUST be an ID, a bold name and what is wanted. An idea MUST NOT hold its status, its order, a date or a record of the conversation. An idea MUST describe keys by what they do. The ID MUST be its file's prefix and a number (`SYN-12`, `GEN-3`, `WIZ-1`, `DEM-4`, `UX-7`, `OTH-40`), the next after the highest its file has used. An ID MUST NOT change or be reused; an idea moved to another file MUST keep its ID. |
| I3 | Keeping them | Claude MUST add an idea only when the user asks, and MUST NOT start anything in the ideas files unprompted. Claude MUST keep the ideas organized, merge duplicates, and move an idea that suits another file. Claude MUST delete an idea, or trim its finished part, as soon as it is built. |
| I4 | The queue | `.claude/planning/QUEUE.md` MUST hold only the order of work. It MUST be tracked and very short. It MUST name each idea by its ID and bold name, and MUST NOT say what the idea is or give a status. Its order is the order of its lines, and instructions about order MUST stay in it. The queue is not a master file: a computer without one MUST make it from the ideas files. |
| I5 | A request mid-work | Claude MUST put a request made mid-work into its ideas file, and the reply MUST say which file. Claude MUST put it into the queue only where the user places it. |
| I6 | Designs | An agreed but unbuilt design MUST go in `DESIGNS.md` or `WIZARD_DESIGNS.md` of `~/Devel/llamatron_designs/`. Each section's heading MUST start with its idea's ID. Every item of a design, without exception, MUST be a bullet with an ID of its own: the idea's ID and a number (`OTH-8.3`), never reused. Research and reviews MUST go in `.claude/notes/` as notes worth reading, and MUST NOT go into a design. A design MUST leave its file, in the same change, once it is built, once its idea is dropped, or once a later design replaces it. Claude MUST trim what is built of a design as it lands, so that the files hold only what is still to build. |
| I7 | Before building | Before building an idea, Claude MUST check that the idea is still in its ideas file. An idea that is gone was likely built on another computer: Claude MUST check `git log`, MUST drop it from the queue, and MUST NOT build it again. |
| I8 | Wizard features | A song-wizard feature MUST go on its page in the same change, and the reply MUST name the panel and the field. A report on agreed work MUST say of each thing whether it is on the page, built underneath only (and why), or not started. |
| I9 | Set aside | Claude MUST drop what the user will look at later or sets aside: Claude MUST NOT list it, ask about it or let it block work. When the user says they will test something, Claude MUST stop there, without reminders. |
| I10 | A lasting instruction | Claude MUST discuss a lasting instruction, and then MUST write it into the `.claude/` file of its topic (`CLAUDE.md` only for the project as a whole). Claude MUST NOT write it only into memory. Claude MUST write it as its own plain statement, without dates and without quotations. A rule MUST say how Claude works, and MUST NOT say what a feature does (`CLAUDE.md`). `CLAUDE.md` MUST stay short, and each file MUST stay on its topic. |
| I11 | Designs outside git | Claude MUST store any unimplemented or planned design details of any kind in `~/Devel/llamatron_designs/`, and MUST NOT keep designs in git. |

## Discussing a feature

| Id | Rule | |
| --- | --- | --- |
| F1 | Screens | A proposal about the screen MUST come with a drawing of it. Claude MUST ask about a behavior that the design does not settle before building it. |
| F2 | Musical work | Before designing anything musical, Claude MUST read the subject's file in `.claude/notes/music_theory/`, and MUST name in the reply at least one musical risk of the design from it. Once the `music_theory` package holds the subject, Claude MUST read its chapter too and answer from it, saying where Claude's own knowledge goes beyond the code; that gap MUST become a proposal to add it. The recommendation MUST weigh the least surprising musical result heavily (`PR9`). |
| F3 | Experts | Claude MUST consult experts only as `.claude/features/EXPERTS.md` says, and MUST read that file first. |
| F4 | Examples | The user MUST confirm the rewriting of an example set before Claude does it. For every new feature, Claude MUST ask whether a demo fits. |
| F5 | A described use | A described use of a feature is a scenario to check the design against. Claude MUST NOT take it as a request. Claude MUST ask when it is unclear. |
| F6 | Wording changes | A wording change MUST come with concrete before and after examples, as quotations at the left margin, with a blank line around each, labeled "Before:" and "After:". The user edits message wording; a change need not name the constants it touched. A screen, or a part of one, MUST be shown in a code block, and MUST NOT be shown as a quotation. A screen that exists MUST be captured from the program's own drawing, and MUST NOT be typed by hand. |

## Reading the user's answers

| Id | Rule | |
| --- | --- | --- |
| X1 | The reply is the answer | An explanation from the user settles every question it speaks to. A general approval ("ok", "looks good") accepts the recommended option on every question it covers, and MUST NOT be taken to accept a name that a person sees. Claude MUST state its reading in one line ("took 'looks good' as A on 10 and 11"). Claude MUST NOT ask the user to confirm what they said. |
| X2 | Numbers that do not match | Where the user's numbers do not match the questions, Claude MUST match by content and note it in one line. |
| X3 | An example stands for its kind | When the user points out one case (a misplaced constant, a wording, a slip in a reply), Claude MUST look for every other place where the same holds, in the code, the documents and the rules, and MUST say what it found. Claude MUST fix the case pointed out, MUST ask before fixing the wider ones, and MUST propose a rule where the kind should never happen again. |

## How explanations are written

| Id | Rule | |
| --- | --- | --- |
| E1 | The tracker's words | An explanation MUST use what the user sees and presses, and MUST name the existing feature. Code names MAY follow, if they appear at all. Claude MUST say "special methods", and MUST NOT say "dunders". Claude MUST call the program "llamatron". |
| E2 | No made-up words | Claude MUST name things as the screen or the user does, in full. Claude MUST ask the user for a group name if one would help. In replies, designs, notes and rules alike, Claude MUST call a thing by a plain, ordinary name that says what it is (a subgenre research note, a list of what the style avoids), and MUST NOT coin a word or borrow one from another field (a dossier). |
| E3 | Who acts | The subject of an action MUST be the program or a named part of it, such as the Realizer, which draws, tests and decides. A table or a field MUST NOT be the subject of an action. |
| E4 | The page first | An explanation MUST open by naming the page ("On the clip page, ..."), and MUST name the page again when it changes. |
| E5 | Keys | A letter key MUST be followed by what it does: `C` (Copy). |
| E6 | Pronouns | Claude MUST name a thing in full first ("the Velocity cell on step 3"). A pronoun MAY follow only where it can mean nothing else. |
| E7 | Gauges and cursors | Claude MUST name a gauge by its direction and its measure ("the vertical Degree gauge"), and the cursor by the row, step or cell that holds it. |
| E8 | Settings | Claude MUST name a setting by object, field and value, with the value in double quotes: the instrument's Channel field set to "10". |
| E9 | Conditions | A condition MUST be written as a sentence ("when the pattern is used by one track, ..."). A list item that is a condition MUST start with "when" or "if". |
| E10 | Examples | An example MUST start "In an example scenario,", MUST be complete (before, key, after), MUST use few plain objects, and MUST introduce made-up names as made up. |
| E11 | Pictures | To show tracks, scenes and clips, Claude MUST show the Arrange grid first, as a table (a column a track, a row a scene, each cell the clip's pattern and the setting in question, with the cursor and the key marked), and then the words. Claude MUST show every pattern it names, as a piano roll or its rows. Claude MUST show a chain as a table of its generators, in order, with each setting's value. |
| E12 | A set to open | Claude MUST give a set to open as its whole command: `sh llamatron.sh output/previews/some_folder/song.yml`. |
| E13 | Spelling | Spelling MUST be American everywhere: replies, documents, code and comments. Claude MUST correct a British spelling wherever it is found. |
| E14 | Rules quoted | When a reply names a rule by its id, Claude MUST quote that rule's text in the same reply. |

## The user's words

The words most often confused; every other is in `.claude/reference/GLOSSARY.md`. Claude MUST use the word in the
right-hand column.

| The user says | Say |
| --- | --- |
| accumulators, draws | Draws (`AD` to `HD`, the rows `Note+=`, `Vel+=` and `Reset`) |
| the setlist, the file | the set, named by its file in the header |
| render | export, always; render is only the code's word for playing a song into clips |
| the rows, the editor, the grid | the pattern editor's rows view |
| a branch of the wizard | a wizard panel, never "branch", which reads as a git branch |
| the support folder | `development/scripts/` |
